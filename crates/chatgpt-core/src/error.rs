use crate::i18n::Language;
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct StructuredError {
    pub code: String,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hint: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hresult: Option<String>,
}

#[derive(Debug, Error)]
pub enum AppError {
    #[error("OS build {actual} is below minimum {required}")]
    UnsupportedOsBuild { actual: u32, required: u32 },

    #[error("Architecture mismatch: package={package}, host={host}")]
    ArchitectureMismatch { package: String, host: String },

    #[error("Package not found in {dir}")]
    PackageNotFound { dir: String },

    #[error("Package file is invalid or too small ({size} bytes): {path}")]
    InvalidPackageFile { path: String, size: u64 },

    #[error("Manifest validation failed: {reason}")]
    ManifestInvalid { reason: String },

    #[error("Publisher pinning failed: expected {expected}, actual {actual}")]
    PublisherMismatch { expected: String, actual: String },

    #[error("Authenticode signature invalid ({status}): {reason}")]
    SignatureInvalid { status: String, reason: String },

    #[error("License XML invalid: {reason}")]
    LicenseInvalid { reason: String },

    #[error("Invalid drive {drive}: {reason}")]
    InvalidDrive { drive: String, reason: String },

    #[error("Insufficient disk space on {drive}: free {free_bytes} bytes, required {required_bytes} bytes")]
    InsufficientDiskSpace {
        drive: String,
        free_bytes: u64,
        required_bytes: u64,
    },

    #[error("Downgrade from {installed} to {target} requires confirmation")]
    DowngradeRequiresConfirmation { installed: String, target: String },

    #[error("Administrator privilege required: {reason}")]
    ElevationRequired { reason: String },

    #[error("Elevation cancelled or failed: {reason}")]
    ElevationFailed { reason: String },

    #[error("Worker SID mismatch: expected {expected}, actual {actual}")]
    SidMismatch { expected: String, actual: String },

    #[error("Worker communication failed: {reason}")]
    WorkerProtocolError { reason: String },

    #[error("Download failed during {stage}: {reason}")]
    DownloadFailed { stage: String, reason: String },

    #[error("Download cancelled")]
    DownloadCancelled,

    #[error("Appx deployment error {hresult}: {raw}")]
    AppxDeploymentError { hresult: String, raw: String },

    #[error("Service {service} still exists or could not be verified absent (code {code}): {detail}")]
    ServiceStillPresent {
        service: String,
        code: u32,
        detail: String,
    },

    #[error("Package {package} still remains after uninstall")]
    PackageStillPresent { package: String },

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("{0}")]
    Other(String),
}

impl AppError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::UnsupportedOsBuild { .. } => "ENV_UNSUPPORTED_OS",
            Self::ArchitectureMismatch { .. } => "PKG_ARCH_MISMATCH",
            Self::PackageNotFound { .. } => "PKG_NOT_FOUND",
            Self::InvalidPackageFile { .. } => "PKG_INVALID_SIZE",
            Self::ManifestInvalid { .. } => "PKG_MANIFEST_INVALID",
            Self::PublisherMismatch { .. } => "TRUST_PUBLISHER_MISMATCH",
            Self::SignatureInvalid { .. } => "TRUST_SIGNATURE_INVALID",
            Self::LicenseInvalid { .. } => "LICENSE_INVALID",
            Self::InvalidDrive { .. } => "DISK_INVALID_DRIVE",
            Self::InsufficientDiskSpace { .. } => "DISK_INSUFFICIENT_SPACE",
            Self::DowngradeRequiresConfirmation { .. } => "DEPLOY_DOWNGRADE_CONFIRM",
            Self::ElevationRequired { .. } => "UAC_ELEVATION_REQUIRED",
            Self::ElevationFailed { .. } => "UAC_ELEVATION_FAILED",
            Self::SidMismatch { .. } => "UAC_SID_MISMATCH",
            Self::WorkerProtocolError { .. } => "UAC_WORKER_PROTOCOL",
            Self::DownloadFailed { .. } => "DOWNLOAD_FAILED",
            Self::DownloadCancelled => "DOWNLOAD_CANCELLED",
            Self::AppxDeploymentError { .. } => "APPX_DEPLOYMENT_ERROR",
            Self::ServiceStillPresent { .. } => "UNINSTALL_SERVICE_REMAINS",
            Self::PackageStillPresent { .. } => "UNINSTALL_PACKAGE_REMAINS",
            Self::Io(_) => "IO_ERROR",
            Self::Other(_) => "INTERNAL_ERROR",
        }
    }

    pub fn to_structured(&self, lang: Language) -> StructuredError {
        let (hint, hresult) = match self {
            Self::AppxDeploymentError { hresult, .. } => {
                (explain_appx_hresult(hresult, lang), Some(hresult.clone()))
            }
            Self::PublisherMismatch { .. } | Self::SignatureInvalid { .. } => (
                Some(match lang {
                    Language::ZhCn => {
                        "安全策略已阻止非官方 OpenAI 签名包。请从官方渠道重新下载，强制模式也不会跳过签名验证。"
                            .to_string()
                    }
                    Language::EnUs => {
                        "Security policy blocked an unofficial or unsigned package. Re-download from official CDN; force mode never bypasses publisher verification."
                            .to_string()
                    }
                }),
                None,
            ),
            Self::ElevationRequired { .. } => (
                Some(match lang {
                    Language::ZhCn => {
                        "该包包含 windows.service 后台沙箱服务，必须通过管理员 UAC 提权执行。".to_string()
                    }
                    Language::EnUs => {
                        "This package registers a windows.service background service and requires Administrator UAC elevation."
                            .to_string()
                    }
                }),
                Some("0x80073D28".to_string()),
            ),
            Self::InsufficientDiskSpace { .. } => (
                Some(match lang {
                    Language::ZhCn => {
                        "请至少预留 3 GiB 未压缩可用空间，或在目标中选择其他拥有充足空间的 NTFS 本地磁盘。"
                            .to_string()
                    }
                    Language::EnUs => {
                        "Ensure at least 3 GiB of free space is available or choose another fixed NTFS volume."
                            .to_string()
                    }
                }),
                None,
            ),
            _ => (None, None),
        };

        StructuredError {
            code: self.code().to_string(),
            message: self.to_string(),
            hint,
            hresult,
        }
    }
}

pub fn extract_hresult(raw: &str) -> Option<String> {
    let upper = raw.to_ascii_uppercase();
    if let Some(pos) = upper.find("0X") {
        let rest = &upper[pos..];
        let hex: String = rest
            .chars()
            .take(10)
            .take_while(|c| c.is_ascii_alphanumeric())
            .collect();
        if hex.len() == 10 && hex.starts_with("0X") && hex[2..].chars().all(|c| c.is_ascii_hexdigit()) {
            return Some(format!("0x{}", &hex[2..]));
        }
    }
    None
}

pub fn explain_appx_hresult(code: &str, lang: Language) -> Option<String> {
    let norm = code.trim().to_ascii_uppercase();
    let norm = norm.strip_prefix("0X").unwrap_or(&norm);
    let msg = match (norm, lang) {
        ("80073CF3", Language::ZhCn) => "依赖或框架包缺失，或目标系统组件不满足应用清单要求。",
        ("80073CF3", Language::EnUs) => "Package failed dependency/framework updates or system prerequisites.",
        ("80073CF9", Language::ZhCn) => "安装被系统策略禁止，或临时目录权限受限，请尝试以管理员身份重试并检查旁加载策略。",
        ("80073CF9", Language::EnUs) => "Install rejected by system policy or temp permissions; check sideloading policy and run elevated.",
        ("80073D02", Language::ZhCn) => "应用或相关进程仍在运行占用文件，请先关闭 ChatGPT / Codex 进程后重试。",
        ("80073D02", Language::EnUs) => "Package resources are in use by running ChatGPT / Codex processes; close them and retry.",
        ("80073D06", Language::ZhCn) => "已存在更高版本。如需降级安装旧版，请确认使用就地降级（ForceUpdateFromAnyVersion）。",
        ("80073D06", Language::EnUs) => "A higher version is already installed. Confirm in-place downgrade (ForceUpdateFromAnyVersion) to proceed.",
        ("80073D19", Language::ZhCn) => "需先完成系统重启或清理挂起的应用移除状态后再继续部署。",
        ("80073D19", Language::EnUs) => "A pending package removal or reboot is blocking deployment; reboot or complete pending removal.",
        ("80073D28", Language::ZhCn) => "包内声明了 windows.service 沙箱服务扩展，必须使用管理员权限运行安装。",
        ("80073D28", Language::EnUs) => "Package declares windows.service extension; Administrator privileges are required.",
        ("80070005", Language::ZhCn) => "访问被拒绝（0x80070005），请确认 UAC 提权已允许且目标盘符/目录未被安全软件锁定。",
        ("80070005", Language::EnUs) => "Access denied (0x80070005); verify UAC elevation and check endpoint security locks.",
        ("800B0109", Language::ZhCn) => "受信任根证书链未安装或已失效，请检查系统根证书。",
        ("800B0109", Language::EnUs) => "Untrusted root certificate chain; verify Windows root certificates.",
        _ => return None,
    };
    Some(msg.to_string())
}
