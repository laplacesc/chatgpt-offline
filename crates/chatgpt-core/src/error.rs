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

impl std::fmt::Display for StructuredError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[{}] {}", self.code, self.message)
    }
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

    #[error("In-place downgrade is unsupported on this host: {reason}")]
    DowngradeUnsupported { reason: String },

    #[error("System reboot required before installing: {reason}")]
    PendingRebootRequired { reason: String },

    #[error("Administrator privilege required: {reason}")]
    ElevationRequired { reason: String },

    #[error("Download failed during {stage}: {reason}")]
    DownloadFailed { stage: String, reason: String },

    #[error("Download cancelled")]
    DownloadCancelled,

    #[error("Appx deployment error {hresult}: {raw}")]
    AppxDeploymentError { hresult: String, raw: String },

    #[error("Deployment reported success but {package} is not installed afterwards")]
    DeploymentUnverified { package: String },

    #[error("Service {service} still exists or could not be verified absent (code {code}): {detail}")]
    ServiceStillPresent {
        service: String,
        code: u32,
        detail: String,
    },

    #[error("Uninstall blocked: {reason}")]
    UninstallBlocked { reason: String },

    #[error("Package {package} still remains after uninstall")]
    PackageStillPresent { package: String },

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("{0}")]
    Other(String),

    /// An already structured error, e.g. produced inside the elevated worker; passed through unchanged.
    #[error("{0}")]
    Structured(StructuredError),
}

impl From<StructuredError> for AppError {
    fn from(value: StructuredError) -> Self {
        Self::Structured(value)
    }
}

impl AppError {
    pub fn code(&self) -> &str {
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
            Self::DowngradeUnsupported { .. } => "DEPLOY_DOWNGRADE_UNSUPPORTED",
            Self::PendingRebootRequired { .. } => "DEPLOY_REBOOT_REQUIRED",
            Self::ElevationRequired { .. } => "UAC_ELEVATION_REQUIRED",
            Self::DownloadFailed { .. } => "DOWNLOAD_FAILED",
            Self::DownloadCancelled => "DOWNLOAD_CANCELLED",
            Self::AppxDeploymentError { .. } => "APPX_DEPLOYMENT_ERROR",
            Self::DeploymentUnverified { .. } => "DEPLOY_UNVERIFIED",
            Self::ServiceStillPresent { .. } => "UNINSTALL_SERVICE_REMAINS",
            Self::UninstallBlocked { .. } => "UNINSTALL_BLOCKED",
            Self::PackageStillPresent { .. } => "UNINSTALL_PACKAGE_REMAINS",
            Self::Io(_) => "IO_ERROR",
            Self::Other(_) => "INTERNAL_ERROR",
            Self::Structured(s) => &s.code,
        }
    }

    /// HRESULT carried by the error: explicit for deployment errors, otherwise extracted from the message.
    pub fn hresult(&self) -> Option<String> {
        match self {
            Self::AppxDeploymentError { hresult, .. } => Some(hresult.clone()),
            Self::Structured(s) => s.hresult.clone(),
            _ => extract_hresult(&self.to_string()),
        }
    }

    pub fn to_structured(&self, lang: Language) -> StructuredError {
        if let Self::Structured(s) = self {
            return s.clone();
        }
        let hresult = self.hresult();
        let hint = hresult
            .as_deref()
            .and_then(|hr| explain_appx_hresult(hr, lang))
            .or_else(|| self.default_hint(lang));
        StructuredError {
            code: self.code().to_string(),
            message: self.to_string(),
            hint: hint.map(str::to_string),
            hresult,
        }
    }

    fn default_hint(&self, lang: Language) -> Option<&'static str> {
        let zh = lang == Language::ZhCn;
        let hint = match self {
            Self::PublisherMismatch { .. } | Self::SignatureInvalid { .. } => {
                if zh {
                    "安全策略已阻止非官方 OpenAI 签名包。请从官方渠道重新下载，强制模式也不会跳过签名验证。"
                } else {
                    "Security policy blocked an unofficial or unsigned package. Re-download from official CDN; force mode never bypasses publisher verification."
                }
            }
            Self::ElevationRequired { .. } => {
                if zh {
                    "请以管理员身份运行，或在 UAC 提示中选择“是”后重试。"
                } else {
                    "Run as Administrator or accept the UAC prompt, then retry."
                }
            }
            Self::InsufficientDiskSpace { .. } => {
                if zh {
                    "请至少预留 3 GiB 未压缩可用空间，或在目标中选择其他拥有充足空间的 NTFS 本地磁盘。"
                } else {
                    "Ensure at least 3 GiB of free space is available or choose another fixed NTFS volume."
                }
            }
            Self::PendingRebootRequired { .. } => {
                if zh {
                    "检测到 Windows 待重启状态或 CodexSandboxService 处于待删除状态 (1072)，请重启电脑后重新安装。"
                } else {
                    "A pending Windows reboot or CodexSandboxService marked for deletion (1072) was detected. Restart Windows and run the install again."
                }
            }
            Self::DowngradeRequiresConfirmation { .. } => {
                if zh {
                    "目标版本低于已安装版本，请确认就地降级（--allow-downgrade）后重试。"
                } else {
                    "The package is older than the installed version; confirm in-place downgrade (--allow-downgrade) and retry."
                }
            }
            Self::DowngradeUnsupported { .. } => {
                if zh {
                    "当前系统不支持就地降级，请先卸载已安装版本后再安装旧版本。"
                } else {
                    "This host cannot downgrade in place; uninstall the installed version first, then install the older one."
                }
            }
            Self::DeploymentUnverified { .. } => {
                if zh {
                    "部署未报错但系统中找不到 ChatGPT 包，请重启电脑后重试，并查看 log 目录下的安装日志。"
                } else {
                    "Deployment reported success but the ChatGPT package is missing; reboot and retry, then check the install log in the log directory."
                }
            }
            Self::UninstallBlocked { .. } => {
                if zh {
                    "ChatGPT 进程仍在运行：请先关闭这些进程，或勾选强制（CLI 使用 --force）以自动结束它们。"
                } else {
                    "ChatGPT processes are still running: close them first, or enable force (--force in the CLI) to end them automatically."
                }
            }
            Self::ServiceStillPresent { .. } => {
                if zh {
                    "请关闭占用服务句柄的程序（如服务管理器），或重启电脑以完成 CodexSandboxService 清除。"
                } else {
                    "Close programs holding service handles (such as Services MMC) or reboot Windows to finish removing CodexSandboxService."
                }
            }
            _ => return None,
        };
        Some(hint)
    }
}

/// Finds the first `0x` followed by 8 hex digits anywhere in `text`.
/// Works on bytes so localized (multi-byte) error text can never cause a slicing panic.
pub fn extract_hresult(text: &str) -> Option<String> {
    text.as_bytes().windows(10).find_map(|w| {
        let digits = &w[2..];
        (w[0] == b'0' && (w[1] | 0x20) == b'x' && digits.iter().all(u8::is_ascii_hexdigit)).then(|| {
            let hex: String = digits.iter().map(|b| b.to_ascii_uppercase() as char).collect();
            format!("0x{hex}")
        })
    })
}

pub fn explain_appx_hresult(code: &str, lang: Language) -> Option<&'static str> {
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
    Some(msg)
}
