use chatgpt_core::downloader::{
    download_official_artifacts, AuthenticodeVerifier, DownloadEndpoints, DownloadProgressEvent,
    DownloadRequest, DownloadResult,
};
use chatgpt_core::error::StructuredError;
use chatgpt_core::i18n::{Language, ThemeMode};
use chatgpt_core::msix::{
    compare_msix_versions, discover_local_package, read_msix_manifest, verify_package_contract,
    MsixManifestInfo, SignatureInfo,
};
use chatgpt_core::platform::{
    collect_uninstall_inventory, execute_install, execute_uninstall, is_official_installed_package,
    DeploymentStepEvent, HostStatus, InstallRequest, InstallResult, PlatformAdapter,
    UninstallInventory, UninstallRequest, UninstallResult,
};
use chatgpt_core::portable::{PortableConfig, PortablePaths};
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;
use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;
use tauri::{Emitter, State};
use tokio_util::sync::CancellationToken;

pub struct AppState {
    pub paths: PortablePaths,
    pub config: Mutex<PortableConfig>,
    pub active_download_cancel: Mutex<Option<CancellationToken>>,
}

#[derive(Debug, Clone, Serialize)]
pub struct InspectedPackage {
    pub path: String,
    pub file_name: String,
    pub size_bytes: u64,
    pub manifest: MsixManifestInfo,
    pub signature: SignatureInfo,
    pub trusted: bool,
    pub trust_error: Option<StructuredError>,
    pub version_relation: String,
    pub existing_version: Option<String>,
    pub existing_drive: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct BootstrapState {
    pub host: HostStatus,
    pub config: PortableConfig,
    pub local_package: Option<InspectedPackage>,
    pub platform_supported: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct LogEntrySummary {
    pub file_name: String,
    pub path: String,
    pub size_bytes: u64,
    pub modified_epoch_secs: u64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DownloadRequestPayload {
    pub arch: String,
    pub out_dir: Option<String>,
    pub force: bool,
}

fn current_adapter() -> impl PlatformAdapter + chatgpt_core::downloader::AuthenticodeVerifier {
    #[cfg(windows)]
    {
        chatgpt_win::native::WindowsPlatform
    }
    #[cfg(not(windows))]
    {
        chatgpt_win::fallback::NonWindowsStub
    }
}

fn inspect_package_impl(
    path: &PathBuf,
    host: Option<&HostStatus>,
    lang: Language,
) -> Result<InspectedPackage, StructuredError> {
    let adapter = current_adapter();
    let meta = fs::metadata(path).map_err(|e| {
        chatgpt_core::error::AppError::Io(e).to_structured(lang)
    })?;
    let manifest = read_msix_manifest(path).map_err(|e| e.to_structured(lang))?;
    let signature = adapter.verify_file(path).unwrap_or_else(|e| SignatureInfo {
        valid: false,
        status: "Unverified".to_string(),
        signer_subject: None,
        reason: Some(e.to_string()),
    });

    let host_arch = host
        .map(|h| h.arch.as_str())
        .unwrap_or(&manifest.processor_architecture);
    let trust_res = verify_package_contract(&manifest, &signature, host_arch, false);
    let (trusted, trust_error) = match trust_res {
        Ok(()) => (true, None),
        Err(e) => (false, Some(e.to_structured(lang))),
    };

    let existing = host.and_then(|h| {
        h.installed_packages
            .iter()
            .find(|p| is_official_installed_package(p))
    });
    let (version_relation, existing_version, existing_drive) = match existing {
        Some(cur) => {
            let rel = match compare_msix_versions(&manifest.version, &cur.version) {
                Ordering::Greater => "upgrade",
                Ordering::Equal => "same",
                Ordering::Less => "downgrade",
            };
            let drv = cur
                .install_location
                .as_deref()
                .and_then(|p| p.get(0..2).map(|s| format!("{s}\\")));
            (rel.to_string(), Some(cur.version.clone()), drv)
        }
        None => ("fresh".to_string(), None, None),
    };

    Ok(InspectedPackage {
        path: path.display().to_string(),
        file_name: path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default(),
        size_bytes: meta.len(),
        manifest,
        signature,
        trusted,
        trust_error,
        version_relation,
        existing_version,
        existing_drive,
    })
}

#[tauri::command]
pub async fn get_app_bootstrap(state: State<'_, AppState>) -> Result<BootstrapState, StructuredError> {
    let config = state.config.lock().unwrap().clone();
    let lang = config.language;
    let paths = state.paths.clone();
    let adapter = current_adapter();

    let (host, platform_supported) = match adapter.host_status(&paths) {
        Ok(h) => (h, true),
        Err(_) => (
            HostStatus {
                os_build: 0,
                os_caption: std::env::consts::OS.to_string(),
                arch: std::env::consts::ARCH.to_string(),
                is_elevated: false,
                current_user_sid: "N/A".to_string(),
                sideloading_enabled: false,
                installed_packages: Vec::new(),
                provisioned_present: false,
                service_status: chatgpt_core::platform::ServiceStatus {
                    exists: false,
                    state: "Unavailable".to_string(),
                    query_code: 0,
                },
                drives: Vec::new(),
                portable_paths: paths.clone(),
            },
            false,
        ),
    };

    let local_pkg_path = discover_local_package(&paths.pkg_dir, &host.arch)
        .or_else(|_| discover_local_package(&paths.exe_dir, &host.arch))
        .ok();
    let local_package = local_pkg_path
        .as_ref()
        .and_then(|p| inspect_package_impl(p, Some(&host), lang).ok());

    Ok(BootstrapState {
        host,
        config,
        local_package,
        platform_supported,
    })
}

#[tauri::command]
pub async fn inspect_package(
    state: State<'_, AppState>,
    path: String,
) -> Result<InspectedPackage, StructuredError> {
    let lang = state.config.lock().unwrap().language;
    let adapter = current_adapter();
    let host = adapter.host_status(&state.paths).ok();
    inspect_package_impl(&PathBuf::from(path), host.as_ref(), lang)
}

#[tauri::command]
pub async fn update_config(
    state: State<'_, AppState>,
    language: Language,
    theme: ThemeMode,
    default_drive: Option<String>,
    last_download_arch: Option<String>,
) -> Result<PortableConfig, StructuredError> {
    let mut cfg = state.config.lock().unwrap();
    cfg.language = language;
    cfg.theme = theme;
    cfg.default_drive = default_drive;
    cfg.last_download_arch = last_download_arch;
    if !state.paths.read_only_mode {
        let _ = cfg.save(&state.paths.config_path);
    }
    Ok(cfg.clone())
}

#[tauri::command]
pub async fn start_install(
    window: tauri::Window,
    state: State<'_, AppState>,
    req: InstallRequest,
) -> Result<InstallResult, StructuredError> {
    let lang = state.config.lock().unwrap().language;
    let paths = state.paths.clone();

    tokio::task::spawn_blocking(move || {
        let adapter = current_adapter();
        let emit_ev = |ev: DeploymentStepEvent| {
            let _ = window.emit("deploy://progress", ev);
        };

        #[cfg(windows)]
        {
            let need_elevation = read_msix_manifest(&req.package_path)
                .map(|m| m.requires_service_privilege)
                .unwrap_or(false);
            let is_elevated = adapter
                .host_status(&paths)
                .map(|s| s.is_elevated)
                .unwrap_or(false);
            if need_elevation && !is_elevated {
                return chatgpt_win::elevation::win::run_elevated_worker_command(
                    &chatgpt_win::protocol::WorkerCommand::Install { request: req },
                    emit_ev,
                )
                .map_err(|e| e.to_structured(lang));
            }
        }

        execute_install(&adapter, &paths, &req, emit_ev).map_err(|e| e.to_structured(lang))
    })
    .await
    .map_err(|e| chatgpt_core::error::AppError::Other(e.to_string()).to_structured(lang))?
}

#[tauri::command]
pub async fn start_download(
    window: tauri::Window,
    state: State<'_, AppState>,
    req: DownloadRequestPayload,
) -> Result<DownloadResult, StructuredError> {
    let lang = state.config.lock().unwrap().language;
    let cancel = CancellationToken::new();
    {
        let mut guard = state.active_download_cancel.lock().unwrap();
        if let Some(prev) = guard.take() {
            prev.cancel();
        }
        *guard = Some(cancel.clone());
    }

    let out_dir = req
        .out_dir
        .map(PathBuf::from)
        .unwrap_or_else(|| state.paths.pkg_dir.clone());
    let endpoints = DownloadEndpoints::default();
    let temp_root = std::env::temp_dir();
    let adapter = current_adapter();

    let res = download_official_artifacts(
        &DownloadRequest {
            arch: req.arch,
            out_dir,
            force: req.force,
        },
        &endpoints,
        &temp_root,
        &adapter,
        cancel,
        |ev: DownloadProgressEvent| {
            let _ = window.emit("download://progress", ev);
        },
    )
    .await;

    *state.active_download_cancel.lock().unwrap() = None;
    res.map_err(|e| e.to_structured(lang))
}

#[tauri::command]
pub async fn cancel_download(state: State<'_, AppState>) -> Result<(), StructuredError> {
    if let Some(token) = state.active_download_cancel.lock().unwrap().take() {
        token.cancel();
    }
    Ok(())
}

#[tauri::command]
pub async fn get_uninstall_inventory(
    state: State<'_, AppState>,
) -> Result<UninstallInventory, StructuredError> {
    let lang = state.config.lock().unwrap().language;
    let adapter = current_adapter();
    collect_uninstall_inventory(&adapter, &state.paths).map_err(|e| e.to_structured(lang))
}

#[tauri::command]
pub async fn start_uninstall(
    window: tauri::Window,
    state: State<'_, AppState>,
    req: UninstallRequest,
) -> Result<UninstallResult, StructuredError> {
    let lang = state.config.lock().unwrap().language;
    let paths = state.paths.clone();

    tokio::task::spawn_blocking(move || {
        let adapter = current_adapter();
        let emit_ev = |ev: DeploymentStepEvent| {
            let _ = window.emit("deploy://progress", ev);
        };

        #[cfg(windows)]
        {
            let is_elevated = adapter
                .host_status(&paths)
                .map(|s| s.is_elevated)
                .unwrap_or(false);
            if !is_elevated {
                return chatgpt_win::elevation::win::run_elevated_worker_command(
                    &chatgpt_win::protocol::WorkerCommand::Uninstall { request: req, lang },
                    emit_ev,
                )
                .map_err(|e| e.to_structured(lang));
            }
        }

        execute_uninstall(&adapter, &paths, &req, lang, emit_ev)
            .map_err(|e| e.to_structured(lang))
    })
    .await
    .map_err(|e| chatgpt_core::error::AppError::Other(e.to_string()).to_structured(lang))?
}

#[tauri::command]
pub async fn list_logs(state: State<'_, AppState>) -> Result<Vec<LogEntrySummary>, StructuredError> {
    let lang = state.config.lock().unwrap().language;
    let dir = &state.paths.log_dir;
    if !dir.is_dir() {
        return Ok(Vec::new());
    }
    let mut out = Vec::new();
    let entries = fs::read_dir(dir).map_err(|e| chatgpt_core::error::AppError::Io(e).to_structured(lang))?;
    for entry in entries.flatten() {
        let p = entry.path();
        if p.extension().and_then(|s| s.to_str()) == Some("log") {
            if let Ok(meta) = entry.metadata() {
                let modified = meta
                    .modified()
                    .ok()
                    .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                    .map(|d| d.as_secs())
                    .unwrap_or(0);
                out.push(LogEntrySummary {
                    file_name: entry.file_name().to_string_lossy().to_string(),
                    path: p.display().to_string(),
                    size_bytes: meta.len(),
                    modified_epoch_secs: modified,
                });
            }
        }
    }
    out.sort_by(|a, b| b.modified_epoch_secs.cmp(&a.modified_epoch_secs));
    Ok(out)
}

#[tauri::command]
pub async fn read_log(state: State<'_, AppState>, path: String) -> Result<String, StructuredError> {
    let lang = state.config.lock().unwrap().language;
    let p = PathBuf::from(path);
    fs::read_to_string(&p).map_err(|e| chatgpt_core::error::AppError::Io(e).to_structured(lang))
}
