use crate::constants::{
    APP_PACKAGE_NAME, APP_PUBLISHER, LICENSE_URL, MIN_MSIX_SIZE_BYTES, MSIX_ARM64_URL, MSIX_X64_URL,
};
use crate::error::AppError;
use crate::msix::{
    normalize_arch, read_msix_manifest, validate_license_xml, verify_package_contract,
    SignatureInfo,
};
use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use tokio_util::sync::CancellationToken;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DownloadRequest {
    pub arch: String,
    pub out_dir: PathBuf,
    pub force: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DownloadEndpoints {
    pub msix_x64_url: String,
    pub msix_arm64_url: String,
    pub license_url: String,
    pub min_msix_size_bytes: u64,
}

impl Default for DownloadEndpoints {
    fn default() -> Self {
        Self {
            msix_x64_url: MSIX_X64_URL.to_string(),
            msix_arm64_url: MSIX_ARM64_URL.to_string(),
            license_url: LICENSE_URL.to_string(),
            min_msix_size_bytes: MIN_MSIX_SIZE_BYTES,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DownloadProgressEvent {
    pub artifact: String,
    pub downloaded_bytes: u64,
    pub total_bytes: Option<u64>,
    pub speed_bytes_per_sec: u64,
    pub stage: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DownloadResult {
    pub msix_path: PathBuf,
    pub license_path: PathBuf,
    pub arch: String,
    pub version: String,
    pub size_bytes: u64,
    pub reused: bool,
}

pub trait AuthenticodeVerifier: Send + Sync {
    fn verify_file(&self, path: &Path) -> Result<SignatureInfo, AppError>;
}

pub fn select_msix_url<'a>(endpoints: &'a DownloadEndpoints, arch: &str) -> Result<(&'static str, &'a str), AppError> {
    match normalize_arch(arch).as_str() {
        "x64" => Ok(("x64", &endpoints.msix_x64_url)),
        "arm64" => Ok(("arm64", &endpoints.msix_arm64_url)),
        other => Err(AppError::ArchitectureMismatch {
            package: other.to_string(),
            host: "x64|arm64".to_string(),
        }),
    }
}

pub fn validate_existing_pair(
    msix_path: &Path,
    license_path: &Path,
    expected_arch: &str,
    min_size_bytes: u64,
    verifier: &dyn AuthenticodeVerifier,
) -> Result<(String, u64), AppError> {
    if !msix_path.is_file() {
        return Err(AppError::PackageNotFound {
            dir: msix_path.parent().unwrap_or(Path::new(".")).display().to_string(),
        });
    }
    let meta = fs::metadata(msix_path)?;
    if meta.len() < min_size_bytes {
        return Err(AppError::InvalidPackageFile {
            path: msix_path.display().to_string(),
            size: meta.len(),
        });
    }
    let manifest = read_msix_manifest(msix_path)?;
    let sig = verifier.verify_file(msix_path)?;
    verify_package_contract(&manifest, &sig, expected_arch)?;
    validate_license_xml(license_path)?;
    Ok((manifest.version, meta.len()))
}

pub async fn download_official_artifacts<F>(
    req: &DownloadRequest,
    endpoints: &DownloadEndpoints,
    temp_root: &Path,
    verifier: &dyn AuthenticodeVerifier,
    cancel: CancellationToken,
    mut on_progress: F,
) -> Result<DownloadResult, AppError>
where
    F: FnMut(DownloadProgressEvent),
{
    let (norm_arch, msix_url) = select_msix_url(endpoints, &req.arch)?;
    let target_msix = req.out_dir.join(format!("ChatGPT-{norm_arch}.msix"));
    let target_license = req.out_dir.join("ChatGPT-License.xml");

    if !req.force {
        if let Ok((version, size_bytes)) = validate_existing_pair(
            &target_msix,
            &target_license,
            norm_arch,
            endpoints.min_msix_size_bytes,
            verifier,
        ) {
            return Ok(DownloadResult {
                msix_path: target_msix,
                license_path: target_license,
                arch: norm_arch.to_string(),
                version,
                size_bytes,
                reused: true,
            });
        }
    }

    fs::create_dir_all(&req.out_dir)?;
    let stage_dir = temp_root.join(format!("chatgpt-dl-{}", Uuid::new_v4()));
    fs::create_dir_all(&stage_dir)?;
    let _cleanup = TempDirGuard(stage_dir.clone());

    let client = reqwest::Client::builder()
        .user_agent("ChatGPT-Offline/1.0")
        .connect_timeout(CONNECT_TIMEOUT)
        .build()
        .map_err(|e| AppError::DownloadFailed {
            stage: "init".to_string(),
            reason: e.to_string(),
        })?;

    let stage_msix = stage_dir.join(format!("ChatGPT-{norm_arch}.msix"));
    let stage_license = stage_dir.join("ChatGPT-License.xml");

    // 1. Best-effort HEAD precheck for MSIX size
    let expected_msix_len = head_content_length(&client, msix_url, &cancel).await?;
    if let Some(len) = expected_msix_len {
        if len < endpoints.min_msix_size_bytes {
            return Err(AppError::DownloadFailed {
                stage: "size".to_string(),
                reason: format!(
                    "Remote Content-Length {len} is below minimum {}",
                    endpoints.min_msix_size_bytes
                ),
            });
        }
    }

    // 2. Stream MSIX into isolated staging path (no cross-run resume)
    let downloaded_msix_len = stream_to_file(
        &client,
        msix_url,
        &stage_msix,
        expected_msix_len,
        &format!("ChatGPT-{norm_arch}.msix"),
        &cancel,
        &mut on_progress,
    )
    .await?;

    if downloaded_msix_len < endpoints.min_msix_size_bytes {
        return Err(AppError::DownloadFailed {
            stage: "size".to_string(),
            reason: format!(
                "Downloaded MSIX size {downloaded_msix_len} is below minimum {}",
                endpoints.min_msix_size_bytes
            ),
        });
    }
    if let Some(expected) = expected_msix_len {
        if downloaded_msix_len != expected {
            return Err(AppError::DownloadFailed {
                stage: "size".to_string(),
                reason: format!(
                    "MSIX size mismatch: expected {expected} bytes, got {downloaded_msix_len}"
                ),
            });
        }
    }

    // 3. Validate staged MSIX manifest & signature before touching out_dir
    on_progress(DownloadProgressEvent {
        artifact: format!("ChatGPT-{norm_arch}.msix"),
        downloaded_bytes: downloaded_msix_len,
        total_bytes: Some(downloaded_msix_len),
        speed_bytes_per_sec: 0,
        stage: "verify".to_string(),
    });
    let manifest = read_msix_manifest(&stage_msix).map_err(|e| AppError::DownloadFailed {
        stage: "signature".to_string(),
        reason: e.to_string(),
    })?;
    if manifest.name != APP_PACKAGE_NAME || !manifest.publisher.eq_ignore_ascii_case(APP_PUBLISHER) {
        return Err(AppError::DownloadFailed {
            stage: "signature".to_string(),
            reason: format!(
                "Manifest identity/publisher mismatch: {} / {}",
                manifest.name, manifest.publisher
            ),
        });
    }
    let sig = verifier.verify_file(&stage_msix).map_err(|e| AppError::DownloadFailed {
        stage: "signature".to_string(),
        reason: e.to_string(),
    })?;
    verify_package_contract(&manifest, &sig, norm_arch).map_err(|e| AppError::DownloadFailed {
        stage: "signature".to_string(),
        reason: e.to_string(),
    })?;

    // 4. Stream and validate license XML
    let expected_lic_len = head_content_length(&client, &endpoints.license_url, &cancel).await?;
    let downloaded_lic_len = stream_to_file(
        &client,
        &endpoints.license_url,
        &stage_license,
        expected_lic_len,
        "ChatGPT-License.xml",
        &cancel,
        &mut on_progress,
    )
    .await?;
    if let Some(expected) = expected_lic_len {
        if downloaded_lic_len != expected {
            return Err(AppError::DownloadFailed {
                stage: "size".to_string(),
                reason: format!(
                    "License size mismatch: expected {expected} bytes, got {downloaded_lic_len}"
                ),
            });
        }
    }
    validate_license_xml(&stage_license).map_err(|e| AppError::DownloadFailed {
        stage: "license".to_string(),
        reason: e.to_string(),
    })?;

    // 5. Atomic swap into destination only after both artifacts pass full validation
    atomic_replace(&stage_msix, &target_msix)?;
    atomic_replace(&stage_license, &target_license)?;

    Ok(DownloadResult {
        msix_path: target_msix,
        license_path: target_license,
        arch: norm_arch.to_string(),
        version: manifest.version,
        size_bytes: downloaded_msix_len,
        reused: false,
    })
}

const CONNECT_TIMEOUT: Duration = Duration::from_secs(20);

/// Best-effort size probe: a failed or non-2xx HEAD yields an unknown size instead of
/// failing the download, since some CDNs reject HEAD while serving GET normally.
async fn head_content_length(
    client: &reqwest::Client,
    url: &str,
    cancel: &CancellationToken,
) -> Result<Option<u64>, AppError> {
    let resp = tokio::select! {
        _ = cancel.cancelled() => return Err(AppError::DownloadCancelled),
        res = client.head(url).send() => res,
    };
    let Ok(resp) = resp else {
        return Ok(None);
    };
    if !resp.status().is_success() {
        return Ok(None);
    }
    let len = resp
        .headers()
        .get(reqwest::header::CONTENT_LENGTH)
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.trim().parse::<u64>().ok());
    Ok(len)
}

async fn stream_to_file<F>(
    client: &reqwest::Client,
    url: &str,
    dest: &Path,
    expected_len: Option<u64>,
    artifact_name: &str,
    cancel: &CancellationToken,
    on_progress: &mut F,
) -> Result<u64, AppError>
where
    F: FnMut(DownloadProgressEvent),
{
    let resp = tokio::select! {
        _ = cancel.cancelled() => return Err(AppError::DownloadCancelled),
        res = client.get(url).send() => res.map_err(|e| AppError::DownloadFailed {
            stage: "transfer".to_string(),
            reason: e.to_string(),
        })?,
    };
    if !resp.status().is_success() {
        return Err(AppError::DownloadFailed {
            stage: "transfer".to_string(),
            reason: format!("GET {url} returned HTTP {}", resp.status()),
        });
    }
    let header_len = resp
        .headers()
        .get(reqwest::header::CONTENT_LENGTH)
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.trim().parse::<u64>().ok());
    let total = expected_len.or(header_len).or_else(|| resp.content_length());
    let mut file = fs::File::create(dest)?;
    let mut stream = resp.bytes_stream();
    let mut downloaded: u64 = 0;
    let started = Instant::now();
    let mut last_emit = Instant::now();

    loop {
        let next = tokio::select! {
            _ = cancel.cancelled() => return Err(AppError::DownloadCancelled),
            chunk = stream.next() => chunk,
        };
        let Some(chunk_res) = next else {
            break;
        };
        let chunk = chunk_res.map_err(|e| AppError::DownloadFailed {
            stage: "transfer".to_string(),
            reason: e.to_string(),
        })?;
        file.write_all(&chunk)?;
        downloaded += chunk.len() as u64;
        if last_emit.elapsed().as_millis() >= 120 {
            let secs = started.elapsed().as_secs_f64().max(0.001);
            on_progress(DownloadProgressEvent {
                artifact: artifact_name.to_string(),
                downloaded_bytes: downloaded,
                total_bytes: total,
                speed_bytes_per_sec: (downloaded as f64 / secs) as u64,
                stage: "transfer".to_string(),
            });
            last_emit = Instant::now();
        }
    }
    file.flush()?;
    let secs = started.elapsed().as_secs_f64().max(0.001);
    on_progress(DownloadProgressEvent {
        artifact: artifact_name.to_string(),
        downloaded_bytes: downloaded,
        total_bytes: total.or(Some(downloaded)),
        speed_bytes_per_sec: (downloaded as f64 / secs) as u64,
        stage: "transfer".to_string(),
    });
    Ok(downloaded)
}

fn atomic_replace(src: &Path, dst: &Path) -> Result<(), AppError> {
    let tmp_dst = dst.with_extension(format!("swap-{}", Uuid::new_v4()));
    if fs::rename(src, &tmp_dst).is_err() {
        fs::copy(src, &tmp_dst)?;
        let _ = fs::remove_file(src);
    }
    if dst.exists() {
        let backup = dst.with_extension(format!("bak-{}", Uuid::new_v4()));
        fs::rename(dst, &backup)?;
        if let Err(err) = fs::rename(&tmp_dst, dst) {
            let _ = fs::rename(&backup, dst);
            let _ = fs::remove_file(&tmp_dst);
            return Err(AppError::Io(err));
        }
        let _ = fs::remove_file(&backup);
    } else if let Err(err) = fs::rename(&tmp_dst, dst) {
        let _ = fs::remove_file(&tmp_dst);
        return Err(AppError::Io(err));
    }
    Ok(())
}

struct TempDirGuard(PathBuf);

impl Drop for TempDirGuard {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
