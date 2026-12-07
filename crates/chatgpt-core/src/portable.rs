use crate::error::AppError;
use crate::i18n::{Language, ThemeMode};
use chrono::Local;
use serde::{Deserialize, Serialize};
use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PortableConfig {
    #[serde(default)]
    pub language: Language,
    #[serde(default)]
    pub theme: ThemeMode,
    #[serde(default)]
    pub default_drive: Option<String>,
    #[serde(default)]
    pub last_download_arch: Option<String>,
}

impl Default for PortableConfig {
    fn default() -> Self {
        Self {
            language: Language::ZhCn,
            theme: ThemeMode::System,
            default_drive: None,
            last_download_arch: None,
        }
    }
}

impl PortableConfig {
    pub fn load(path: &Path) -> Self {
        match fs::read_to_string(path) {
            Ok(raw) => serde_json::from_str(&raw).unwrap_or_default(),
            Err(_) => Self::default(),
        }
    }

    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let body = serde_json::to_string_pretty(self)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        let tmp = path.with_extension(format!("tmp-{}", Uuid::new_v4()));
        fs::write(&tmp, body)?;
        // `fs::rename` replaces an existing file atomically, so a crash never leaves no config.
        if let Err(err) = fs::rename(&tmp, path) {
            let _ = fs::remove_file(&tmp);
            return Err(err);
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PortablePaths {
    pub exe_dir: PathBuf,
    pub pkg_dir: PathBuf,
    pub log_dir: PathBuf,
    pub config_path: PathBuf,
    pub webview2_udf_dir: PathBuf,
    pub read_only_mode: bool,
}

impl PortablePaths {
    pub fn resolve_current() -> Self {
        let exe_dir = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(Path::to_path_buf))
            .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));
        Self::resolve_from(&exe_dir, &std::env::temp_dir())
    }

    pub fn resolve_from(exe_dir: &Path, temp_base: &Path) -> Self {
        let writable = is_dir_writable(exe_dir);
        let fallback_root = temp_base.join("ChatGPT-Offline");
        let pkg_dir = exe_dir.join("pkg");
        let (log_dir, config_path, read_only_mode) = if writable {
            (
                exe_dir.join("log"),
                exe_dir.join("config.json"),
                false,
            )
        } else {
            (
                fallback_root.join("log"),
                fallback_root.join("config.json"),
                true,
            )
        };
        let webview2_udf_dir = fallback_root.join("webview2");

        Self {
            exe_dir: exe_dir.to_path_buf(),
            pkg_dir,
            log_dir,
            config_path,
            webview2_udf_dir,
            read_only_mode,
        }
    }
}

pub fn is_dir_writable(dir: &Path) -> bool {
    let probe = dir.join(format!(".chatgpt-offline-probe-{}", Uuid::new_v4()));
    match OpenOptions::new().create_new(true).write(true).open(&probe) {
        Ok(mut f) => {
            let ok = f.write_all(b"1").is_ok();
            drop(f);
            let _ = fs::remove_file(&probe);
            ok
        }
        Err(_) => false,
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogEntrySummary {
    pub file_name: String,
    pub path: String,
    pub size_bytes: u64,
    pub modified_epoch_secs: u64,
}

#[derive(Debug)]
pub struct RunLogger {
    path: PathBuf,
    file: File,
}

impl RunLogger {
    pub fn new_for_dir(log_dir: &Path, action: &str) -> Option<Self> {
        if fs::create_dir_all(log_dir).is_err() {
            return None;
        }
        let stamp = Local::now().format("%Y%m%d-%H%M%S");
        let short_id = &Uuid::new_v4().simple().to_string()[..6];
        let path = log_dir.join(format!("{action}-{stamp}-{short_id}.log"));
        let file = OpenOptions::new().create_new(true).write(true).open(&path).ok()?;
        let mut logger = Self { path, file };
        logger.log("INFO", &format!("=== {action} started ==="));
        Some(logger)
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn log(&mut self, level: &str, msg: &str) {
        let ts = Local::now().format("%Y-%m-%d %H:%M:%S%.3f");
        let line = format!("[{ts}] [{level}] {msg}\n");
        let _ = self.file.write_all(line.as_bytes());
        let _ = self.file.flush();
    }
}

pub fn list_logs(log_dir: &Path) -> Vec<LogEntrySummary> {
    let Ok(entries) = fs::read_dir(log_dir) else {
        return Vec::new();
    };
    let mut items: Vec<LogEntrySummary> = entries
        .flatten()
        .filter_map(|entry| {
            let path = entry.path();
            if path.extension().and_then(|s| s.to_str()) != Some("log") {
                return None;
            }
            let meta = entry.metadata().ok().filter(|m| m.is_file())?;
            let modified_epoch_secs = meta
                .modified()
                .ok()
                .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                .map(|d| d.as_secs())
                .unwrap_or(0);
            Some(LogEntrySummary {
                file_name: entry.file_name().to_string_lossy().into_owned(),
                path: path.display().to_string(),
                size_bytes: meta.len(),
                modified_epoch_secs,
            })
        })
        .collect();
    items.sort_by(|a, b| {
        b.modified_epoch_secs
            .cmp(&a.modified_epoch_secs)
            .then_with(|| b.file_name.cmp(&a.file_name))
    });
    items
}

/// Reads a log by bare file name, confined to `log_dir`. Names containing a path
/// separator, a drive colon or `..` are rejected so the caller can never read outside the log directory.
pub fn read_log_file(log_dir: &Path, name: &str) -> Result<String, AppError> {
    if name.is_empty() || name.contains(['/', '\\', ':']) || name.contains("..") {
        return Err(AppError::Other(format!("Invalid log file name: {name}")));
    }
    Ok(fs::read_to_string(log_dir.join(name))?)
}
