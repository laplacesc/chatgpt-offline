use crate::constants::{
    APP_FAMILY_NAME, APP_PACKAGE_NAME, APP_PUBLISHER, APP_SANDBOX_EXE_HINT, APP_SERVICE_NAME,
    MIN_MSIX_SIZE_BYTES, MIN_OS_BUILD, REQUIRED_FREE_BYTES,
};
use crate::downloader::AuthenticodeVerifier;
use crate::error::AppError;
use crate::i18n::{msg, Language, MsgKey};
use crate::msix::{
    compare_msix_versions, read_msix_manifest, validate_license_xml, verify_package_contract,
};
use crate::portable::{PortablePaths, RunLogger};
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DriveInfo {
    pub letter: String,
    pub root: String,
    pub volume_name: String,
    pub file_system: String,
    pub is_fixed: bool,
    pub free_bytes: u64,
    pub total_bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct InstalledPackage {
    pub name: String,
    pub family_name: String,
    pub full_name: String,
    pub version: String,
    pub publisher: String,
    pub install_location: Option<String>,
    /// `false` when Windows reports the package in a non-Ok servicing state.
    #[serde(default = "default_true")]
    pub status_ok: bool,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ServiceStatus {
    pub exists: bool,
    pub state: String,
    /// Raw Win32 / SCM query return code (`0` = queried ok, `1060` = ERROR_SERVICE_DOES_NOT_EXIST, `1072` = marked for delete, `5` = access denied).
    pub query_code: u32,
    /// The service key still exists under `HKLM\SYSTEM\CurrentControlSet\Services` although SCM no longer knows the service.
    #[serde(default)]
    pub orphan_registry_present: bool,
}

/// Blocking Windows Servicing reboot state. Routine `PendingFileRenameOperations` entries are deliberately not considered.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct ServicingStatus {
    pub pending_reboot: bool,
    pub reasons: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessRecord {
    pub pid: u32,
    pub exe_name: String,
    pub exe_path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HostStatus {
    pub os_build: u32,
    pub os_caption: String,
    pub arch: String,
    pub is_elevated: bool,
    pub current_user_sid: String,
    pub sideloading_enabled: bool,
    pub installed_packages: Vec<InstalledPackage>,
    pub provisioned_present: bool,
    pub service_status: ServiceStatus,
    #[serde(default)]
    pub servicing_status: ServicingStatus,
    pub drives: Vec<DriveInfo>,
    pub portable_paths: PortablePaths,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeploymentStepEvent {
    pub step: u8,
    pub total_steps: u8,
    pub phase: String,
    pub message: String,
    pub progress_pct: Option<u8>,
    pub level: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstallRequest {
    pub package_path: PathBuf,
    pub install_drive: Option<String>,
    pub force: bool,
    pub skip_provision: bool,
    pub allow_downgrade: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstallResult {
    pub action: String,
    pub installed_version: String,
    pub target_drive: Option<String>,
    pub install_location: Option<String>,
    pub provisioned: bool,
    pub warning: Option<String>,
    pub log_path: Option<PathBuf>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UninstallRequest {
    pub force: bool,
    pub remove_user_data: bool,
    pub remove_cli_config: bool,
    pub clean_firewall: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UninstallInventory {
    pub installed_packages: Vec<InstalledPackage>,
    pub provisioned_present: bool,
    pub service_status: ServiceStatus,
    pub running_owned_pids: Vec<u32>,
    pub user_data_dir: Option<String>,
    pub user_data_exists: bool,
    pub cli_config_dir: Option<String>,
    pub cli_config_exists: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UninstallResult {
    pub removed_packages: Vec<String>,
    pub removed_provisioned: bool,
    pub service_absent_verified: bool,
    pub service_query_code: u32,
    pub terminated_pids: Vec<u32>,
    pub removed_user_data: bool,
    pub removed_cli_config: bool,
    pub firewall_notice: String,
    pub log_path: Option<PathBuf>,
}

pub trait PlatformAdapter: AuthenticodeVerifier {
    fn host_status(&self, paths: &PortablePaths) -> Result<HostStatus, AppError>;
    fn drive_info(&self, drive_root: &str) -> Result<DriveInfo, AppError>;
    fn enable_sideloading(&self) -> Result<(), AppError>;
    fn find_installed_packages(&self) -> Result<Vec<InstalledPackage>, AppError>;
    fn find_provisioned_packages(&self) -> Result<Vec<String>, AppError>;
    fn add_package(
        &self,
        msix_path: &Path,
        target_drive_root: Option<&str>,
        force_update_from_any_version: bool,
        on_progress: &mut dyn FnMut(u8),
    ) -> Result<(), AppError>;
    fn move_package_to_drive(
        &self,
        full_name: &str,
        drive_root: &str,
        on_progress: &mut dyn FnMut(u8),
    ) -> Result<(), AppError>;
    fn add_provisioned_package(
        &self,
        msix_path: &Path,
        license_path: Option<&Path>,
    ) -> Result<(), AppError>;
    fn remove_provisioned_package(&self, pkg_name: &str) -> Result<(), AppError>;
    fn remove_package(&self, full_name: &str) -> Result<(), AppError>;
    fn query_service(&self, service_name: &str) -> Result<ServiceStatus, AppError>;
    fn stop_service(&self, service_name: &str) -> Result<(), AppError>;
    fn stop_and_delete_service(&self, service_name: &str) -> Result<ServiceStatus, AppError>;
    fn list_processes(&self) -> Result<Vec<ProcessRecord>, AppError>;
    fn terminate_process(&self, pid: u32) -> Result<(), AppError>;
    fn clean_execution_aliases(&self, family_name: &str) -> Result<(), AppError>;
    fn remove_dir_if_exists(&self, path: &Path) -> Result<bool, AppError>;
    fn user_data_dir(&self) -> Option<PathBuf>;
    fn cli_config_dir(&self) -> Option<PathBuf>;
}

pub fn normalize_drive_root(raw: &str) -> Result<String, AppError> {
    let trimmed = raw.trim();
    let bytes = trimmed.as_bytes();
    if bytes.is_empty() {
        return Err(AppError::InvalidDrive {
            drive: raw.to_string(),
            reason: "Drive cannot be empty".to_string(),
        });
    }
    let ch = bytes[0] as char;
    if !ch.is_ascii_alphabetic() {
        return Err(AppError::InvalidDrive {
            drive: raw.to_string(),
            reason: "Drive must start with an ASCII drive letter".to_string(),
        });
    }
    let valid_rest = match trimmed.len() {
        1 => true,
        2 => bytes[1] == b':',
        3 => bytes[1] == b':' && (bytes[2] == b'\\' || bytes[2] == b'/'),
        _ => false,
    };
    if !valid_rest {
        return Err(AppError::InvalidDrive {
            drive: raw.to_string(),
            reason: "Expected format like D, D:, or D:\\".to_string(),
        });
    }
    Ok(format!("{}:\\", ch.to_ascii_uppercase()))
}

pub fn extract_drive_root_from_path(path: &str) -> Option<String> {
    let bytes = path.as_bytes();
    if bytes.len() >= 2 && (bytes[0] as char).is_ascii_alphabetic() && bytes[1] == b':' {
        Some(format!("{}:\\", (bytes[0] as char).to_ascii_uppercase()))
    } else {
        None
    }
}

pub fn is_official_installed_package(pkg: &InstalledPackage) -> bool {
    pkg.name == APP_PACKAGE_NAME
        && pkg.family_name == APP_FAMILY_NAME
        && pkg.publisher.eq_ignore_ascii_case(APP_PUBLISHER)
}

pub fn is_app_owned_process_path(
    exe_path: Option<&str>,
    exe_name: &str,
    verified_roots: &[String],
) -> bool {
    let Some(raw_path) = exe_path else {
        return false;
    };
    let norm_path = raw_path.replace('/', "\\").to_ascii_lowercase();
    for root in verified_roots {
        let norm_root = root
            .trim_end_matches(['\\', '/'])
            .replace('/', "\\")
            .to_ascii_lowercase();
        if norm_root.is_empty() {
            continue;
        }
        if norm_path == norm_root || norm_path.starts_with(&format!("{norm_root}\\")) {
            return true;
        }
    }
    if exe_name
        .to_ascii_lowercase()
        .contains(&APP_SANDBOX_EXE_HINT.to_ascii_lowercase())
    {
        return norm_path.contains(&format!("\\windowsapps\\{}", APP_FAMILY_NAME.to_ascii_lowercase()));
    }
    false
}

pub fn check_free_space(drive: &DriveInfo) -> Result<(), AppError> {
    if !drive.is_fixed {
        return Err(AppError::InvalidDrive {
            drive: drive.root.clone(),
            reason: "Target drive must be a fixed local drive".to_string(),
        });
    }
    if !drive.file_system.eq_ignore_ascii_case("NTFS") {
        return Err(AppError::InvalidDrive {
            drive: drive.root.clone(),
            reason: format!("Target drive filesystem {} is not NTFS", drive.file_system),
        });
    }
    if drive.free_bytes < REQUIRED_FREE_BYTES {
        return Err(AppError::InsufficientDiskSpace {
            drive: drive.root.clone(),
            free_bytes: drive.free_bytes,
            required_bytes: REQUIRED_FREE_BYTES,
        });
    }
    Ok(())
}

/// Stops before deployment when Windows needs a reboot first: the sandbox service is
/// marked for deletion (SCM 1072), only its registry key remains, or Windows Servicing
/// holds a blocking reboot lock.
fn check_pending_reboot(status: &HostStatus) -> Result<(), AppError> {
    let svc = &status.service_status;
    let reason = if svc.query_code == 1072 {
        format!("{APP_SERVICE_NAME} is marked for deletion (SCM 1072)")
    } else if svc.orphan_registry_present && !svc.exists {
        format!("Orphan registry entry for {APP_SERVICE_NAME} remains after service removal")
    } else if status.servicing_status.pending_reboot {
        format!(
            "Windows Servicing reboot pending ({})",
            status.servicing_status.reasons.join(", ")
        )
    } else {
        return Ok(());
    };
    Err(AppError::PendingRebootRequired { reason })
}

/// Writes the sideloading policy only when it is off and the process can write HKLM.
fn ensure_sideloading(adapter: &dyn PlatformAdapter, status: &HostStatus) -> Result<(), AppError> {
    if status.is_elevated && !status.sideloading_enabled {
        adapter.enable_sideloading()?;
    }
    Ok(())
}

const POST_DEPLOY_QUERY_ATTEMPTS: u32 = 3;
const POST_DEPLOY_QUERY_DELAY: Duration = Duration::from_millis(500);

/// Re-queries installed packages after a deployment operation; registration can lag briefly.
fn verify_installed_after_deploy(adapter: &dyn PlatformAdapter) -> Result<InstalledPackage, AppError> {
    for attempt in 1..=POST_DEPLOY_QUERY_ATTEMPTS {
        if let Some(pkg) = adapter
            .find_installed_packages()?
            .into_iter()
            .find(is_official_installed_package)
        {
            return Ok(pkg);
        }
        if attempt < POST_DEPLOY_QUERY_ATTEMPTS {
            std::thread::sleep(POST_DEPLOY_QUERY_DELAY);
        }
    }
    Err(AppError::DeploymentUnverified {
        package: APP_PACKAGE_NAME.to_string(),
    })
}

fn push_warning(warning: &mut Option<String>, new: String) {
    *warning = Some(match warning.take() {
        Some(prev) => format!("{prev} | {new}"),
        None => new,
    });
}

/// Provisions machine-wide with the sibling `ChatGPT-License.xml`; this is the only path that imports
/// the offline license, without which activation needs online licensing (0x80072EE2 when unreachable).
/// Failures are non-fatal and recorded in `warning`. Returns whether provisioning succeeded.
fn provision_with_license<F: FnMut(DeploymentStepEvent)>(
    adapter: &dyn PlatformAdapter,
    package_path: &Path,
    logger: &mut Option<RunLogger>,
    on_event: &mut F,
    warning: &mut Option<String>,
) -> bool {
    let mut emit = |message: String, level: &str| {
        if let Some(l) = logger.as_mut() {
            l.log(level, &format!("[6/6 provision] {message}"));
        }
        on_event(DeploymentStepEvent {
            step: 6,
            total_steps: 6,
            phase: "provision".to_string(),
            message,
            progress_pct: Some(98),
            level: level.to_string(),
        });
    };
    let lic = match package_path
        .parent()
        .map(|p| p.join("ChatGPT-License.xml"))
        .filter(|p| p.is_file())
    {
        Some(lic) => lic,
        None => {
            emit("No valid ChatGPT-License.xml beside package; skipping machine-wide provisioning.".to_string(), "INFO");
            return false;
        }
    };
    if let Err(err) = validate_license_xml(&lic) {
        push_warning(warning, format!("License XML invalid ({err}); skipped provisioning"));
        emit(format!("License XML invalid ({err}); skipped provisioning."), "WARN");
        return false;
    }
    match adapter.add_provisioned_package(package_path, Some(&lic)) {
        Ok(()) => {
            emit("Machine-wide provisioning completed.".to_string(), "INFO");
            true
        }
        Err(err) => {
            push_warning(warning, format!("Provisioning failed (non-fatal): {err}"));
            emit(format!("Provisioning failed non-fatally: {err}"), "WARN");
            false
        }
    }
}

pub fn execute_install<F>(
    adapter: &dyn PlatformAdapter,
    paths: &PortablePaths,
    req: &InstallRequest,
    on_event: F,
) -> Result<InstallResult, AppError>
where
    F: FnMut(DeploymentStepEvent),
{
    execute_install_with_min_size(adapter, paths, req, MIN_MSIX_SIZE_BYTES, on_event)
}

pub fn execute_install_with_min_size<F>(
    adapter: &dyn PlatformAdapter,
    paths: &PortablePaths,
    req: &InstallRequest,
    min_msix_size_bytes: u64,
    mut on_event: F,
) -> Result<InstallResult, AppError>
where
    F: FnMut(DeploymentStepEvent),
{
    let mut logger = RunLogger::new_for_dir(&paths.log_dir, "install");
    let log_path = logger.as_ref().map(|l| l.path().to_path_buf());

    fn emit_step<F: FnMut(DeploymentStepEvent)>(
        logger: &mut Option<RunLogger>,
        on_event: &mut F,
        step: u8,
        phase: &str,
        message: String,
        pct: Option<u8>,
        level: &str,
    ) {
        if let Some(l) = logger.as_mut() {
            l.log(level, &format!("[{step}/6 {phase}] {message}"));
        }
        on_event(DeploymentStepEvent {
            step,
            total_steps: 6,
            phase: phase.to_string(),
            message,
            progress_pct: pct,
            level: level.to_string(),
        });
    }

    // Step 1: Environment & Disk Check
    emit_step(&mut logger, &mut on_event, 1, "preflight", "Checking host environment and disk space...".to_string(), Some(5), "INFO");
    let status = adapter.host_status(paths)?;
    if status.os_build < MIN_OS_BUILD {
        return Err(AppError::UnsupportedOsBuild {
            actual: status.os_build,
            required: MIN_OS_BUILD,
        });
    }
    check_pending_reboot(&status)?;

    let target_drive_root = match &req.install_drive {
        Some(d) => Some(normalize_drive_root(d)?),
        None => None,
    };

    let check_drive_root = target_drive_root
        .clone()
        .unwrap_or_else(|| "C:\\".to_string());
    let drive = adapter.drive_info(&check_drive_root)?;
    check_free_space(&drive)?;

    // Step 2: Package Integrity & Publisher Pinning (never bypassed by force)
    emit_step(&mut logger, &mut on_event, 2, "verify", format!("Validating MSIX manifest and Authenticode signature: {}", req.package_path.display()), Some(18), "INFO");
    let size = fs::metadata(&req.package_path)
        .map_err(|_| AppError::PackageNotFound {
            dir: req.package_path.display().to_string(),
        })?
        .len();
    if size < min_msix_size_bytes {
        return Err(AppError::InvalidPackageFile {
            path: req.package_path.display().to_string(),
            size,
        });
    }
    let manifest = read_msix_manifest(&req.package_path)?;
    let sig = adapter.verify_file(&req.package_path)?;
    verify_package_contract(&manifest, &sig, &status.arch)?;

    if manifest.requires_service_privilege && !status.is_elevated {
        return Err(AppError::ElevationRequired {
            reason: "Manifest contains windows.service extension (0x80073D28)".to_string(),
        });
    }

    // Step 3: Compare Existing Installation & Enforce Downgrade/Migration Policy
    emit_step(&mut logger, &mut on_event, 3, "plan", "Checking existing installation state...".to_string(), Some(30), "INFO");
    let existing = status
        .installed_packages
        .iter()
        .find(|p| is_official_installed_package(p))
        .cloned();

    let mut is_downgrade = false;
    let mut action = "fresh_install".to_string();

    if let Some(cur) = &existing {
        match compare_msix_versions(&manifest.version, &cur.version) {
            Ordering::Greater => {
                action = "upgrade".to_string();
            }
            Ordering::Equal => {
                if let Some(want_root) = &target_drive_root {
                    let cur_root = cur
                        .install_location
                        .as_deref()
                        .and_then(extract_drive_root_from_path);
                    if cur_root.as_deref() == Some(want_root.as_str()) && !req.force {
                        action = "already_installed".to_string();
                        emit_step(&mut logger, &mut on_event, 6, "done", format!("ChatGPT {} is already installed on {}", cur.version, want_root), Some(100), "INFO");
                        return Ok(InstallResult {
                            action,
                            installed_version: cur.version.clone(),
                            target_drive: Some(want_root.clone()),
                            install_location: cur.install_location.clone(),
                            provisioned: status.provisioned_present,
                            warning: None,
                            log_path,
                        });
                    }
                    if cur_root.as_deref() != Some(want_root.as_str()) {
                        action = "migrate_drive".to_string();
                        emit_step(&mut logger, &mut on_event, 4, "sideload", "Ensuring sideloading policy before drive migration...".to_string(), Some(45), "INFO");
                        ensure_sideloading(adapter, &status)?;
                        emit_step(&mut logger, &mut on_event, 5, "deploy", format!("Migrating {} to {}", cur.full_name, want_root), Some(60), "INFO");
                        adapter.move_package_to_drive(&cur.full_name, want_root, &mut |pct| {
                            on_event(DeploymentStepEvent {
                                step: 5,
                                total_steps: 6,
                                phase: "deploy".to_string(),
                                message: format!("Migrating package volume... {pct}%"),
                                progress_pct: Some(50 + (pct / 2)),
                                level: "INFO".to_string(),
                            });
                        })?;
                        let final_loc = verify_installed_after_deploy(adapter)?.install_location;
                        let mut warning: Option<String> = None;
                        let provisioned = if req.skip_provision {
                            emit_step(&mut logger, &mut on_event, 6, "provision", "Machine-wide provisioning skipped by user option.".to_string(), Some(95), "INFO");
                            status.provisioned_present
                        } else {
                            provision_with_license(adapter, &req.package_path, &mut logger, &mut on_event, &mut warning)
                                || status.provisioned_present
                        };
                        emit_step(&mut logger, &mut on_event, 6, "done", format!("Migrated ChatGPT {} to {}", cur.version, want_root), Some(100), "INFO");
                        return Ok(InstallResult {
                            action,
                            installed_version: cur.version.clone(),
                            target_drive: Some(want_root.clone()),
                            install_location: final_loc,
                            provisioned,
                            warning,
                            log_path,
                        });
                    }
                    action = "reinstall".to_string();
                } else if !req.force {
                    action = "already_installed".to_string();
                    emit_step(&mut logger, &mut on_event, 6, "done", format!("ChatGPT {} is already installed", cur.version), Some(100), "INFO");
                    return Ok(InstallResult {
                        action,
                        installed_version: cur.version.clone(),
                        target_drive: cur
                            .install_location
                            .as_deref()
                            .and_then(extract_drive_root_from_path),
                        install_location: cur.install_location.clone(),
                        provisioned: status.provisioned_present,
                        warning: None,
                        log_path,
                    });
                } else {
                    action = "reinstall".to_string();
                }
            }
            Ordering::Less => {
                is_downgrade = true;
                action = "downgrade".to_string();
                if !req.force && !req.allow_downgrade {
                    return Err(AppError::DowngradeRequiresConfirmation {
                        installed: cur.version.clone(),
                        target: manifest.version.clone(),
                    });
                }
            }
        }
    }

    // Step 4: Sideloading Policy
    emit_step(&mut logger, &mut on_event, 4, "sideload", "Checking AppModelUnlock sideloading policy...".to_string(), Some(42), "INFO");
    ensure_sideloading(adapter, &status)?;

    // Step 5: Deploy via PackageManager (in-place ForceUpdateFromAnyVersion on downgrade; never uninstall on downgrade failure)
    emit_step(&mut logger, &mut on_event, 5, "deploy", format!("Deploying {} v{} via Windows PackageManager...", manifest.name, manifest.version), Some(55), "INFO");
    adapter.add_package(
        &req.package_path,
        target_drive_root.as_deref(),
        is_downgrade,
        &mut |pct| {
            on_event(DeploymentStepEvent {
                step: 5,
                total_steps: 6,
                phase: "deploy".to_string(),
                message: format!("Installing MSIX package... {pct}%"),
                progress_pct: Some(55 + (u16::from(pct.min(100)) * 30 / 100) as u8),
                level: "INFO".to_string(),
            });
        },
    )?;

    // Confirm the package is really registered before reporting success.
    let installed_after = verify_installed_after_deploy(adapter)?;
    let mut warning: Option<String> = None;
    if !installed_after.status_ok {
        let w = "Installed package reports a non-Ok servicing status; a Windows reboot may be required.".to_string();
        emit_step(&mut logger, &mut on_event, 5, "deploy", w.clone(), Some(85), "WARN");
        warning = Some(w);
    }

    // Step 6: Machine-wide provisioning with ChatGPT-License.xml (skipped on downgrade).
    // Runs for custom drives too: DISM is the only path that imports the offline license;
    // without it activation needs online licensing and fails with 0x80072EE2 when unreachable.
    let mut provisioned = false;
    if req.skip_provision || is_downgrade {
        let reason = if is_downgrade {
            "skipped for in-place downgrade"
        } else {
            "skipped by user option"
        };
        emit_step(&mut logger, &mut on_event, 6, "provision", format!("Machine-wide provisioning {reason}."), Some(95), "INFO");
    } else {
        provisioned = provision_with_license(adapter, &req.package_path, &mut logger, &mut on_event, &mut warning);
    }

    let final_loc = installed_after.install_location;
    let final_drive = final_loc
        .as_deref()
        .and_then(extract_drive_root_from_path)
        .or(target_drive_root);

    emit_step(&mut logger, &mut on_event, 6, "done", format!("Deployment complete ({action}): v{}", manifest.version), Some(100), "INFO");

    Ok(InstallResult {
        action,
        installed_version: installed_after.version,
        target_drive: final_drive,
        install_location: final_loc,
        provisioned,
        warning,
        log_path,
    })
}

pub fn collect_uninstall_inventory(
    adapter: &dyn PlatformAdapter,
    paths: &PortablePaths,
) -> Result<UninstallInventory, AppError> {
    let status = adapter.host_status(paths)?;
    let official: Vec<InstalledPackage> = status
        .installed_packages
        .into_iter()
        .filter(is_official_installed_package)
        .collect();
    let roots: Vec<String> = official
        .iter()
        .filter_map(|p| p.install_location.clone())
        .collect();
    let procs = adapter.list_processes()?;
    let running_owned_pids = procs
        .into_iter()
        .filter(|p| is_app_owned_process_path(p.exe_path.as_deref(), &p.exe_name, &roots))
        .map(|p| p.pid)
        .collect();
    let user_data_dir = adapter.user_data_dir();
    let cli_config_dir = adapter.cli_config_dir();

    Ok(UninstallInventory {
        installed_packages: official,
        provisioned_present: status.provisioned_present,
        service_status: status.service_status,
        running_owned_pids,
        user_data_exists: user_data_dir.as_deref().is_some_and(Path::exists),
        user_data_dir: user_data_dir.map(|p| p.display().to_string()),
        cli_config_exists: cli_config_dir.as_deref().is_some_and(Path::exists),
        cli_config_dir: cli_config_dir.map(|p| p.display().to_string()),
    })
}

pub fn execute_uninstall<F>(
    adapter: &dyn PlatformAdapter,
    paths: &PortablePaths,
    req: &UninstallRequest,
    lang: Language,
    mut on_event: F,
) -> Result<UninstallResult, AppError>
where
    F: FnMut(DeploymentStepEvent),
{
    let mut logger = RunLogger::new_for_dir(&paths.log_dir, "uninstall");
    let log_path = logger.as_ref().map(|l| l.path().to_path_buf());
    let mut emit = |step: u8, phase: &str, message: String, pct: Option<u8>, level: &str| {
        if let Some(l) = logger.as_mut() {
            l.log(level, &format!("[{step}/5 {phase}] {message}"));
        }
        on_event(DeploymentStepEvent {
            step,
            total_steps: 5,
            phase: phase.to_string(),
            message,
            progress_pct: pct,
            level: level.to_string(),
        });
    };

    let status = adapter.host_status(paths)?;
    if !status.is_elevated && (status.provisioned_present || status.service_status.exists) {
        return Err(AppError::ElevationRequired {
            reason: "Removing provisioned packages or sandbox service requires Administrator privileges".to_string(),
        });
    }

    // Step 1: Verified process termination (Test-AppOwnedPath)
    let official: Vec<InstalledPackage> = adapter
        .find_installed_packages()?
        .into_iter()
        .filter(is_official_installed_package)
        .collect();
    let verified_roots: Vec<String> = official
        .iter()
        .filter_map(|p| p.install_location.clone())
        .collect();

    let owned_processes: Vec<ProcessRecord> = adapter
        .list_processes()?
        .into_iter()
        .filter(|p| is_app_owned_process_path(p.exe_path.as_deref(), &p.exe_name, &verified_roots))
        .collect();
    if !owned_processes.is_empty() && !req.force {
        let running: Vec<String> = owned_processes
            .iter()
            .map(|p| format!("{} ({})", p.exe_name, p.pid))
            .collect();
        return Err(AppError::UninstallBlocked {
            reason: format!(
                "ChatGPT processes are running: {}. Close them or use force.",
                running.join(", ")
            ),
        });
    }

    if status.service_status.exists {
        emit(
            1,
            "processes",
            format!("Stopping {APP_SERVICE_NAME} service before process cleanup..."),
            Some(10),
            "INFO",
        );
        let _ = adapter.stop_service(APP_SERVICE_NAME);
    }
    emit(1, "processes", "Scanning and stopping verified ChatGPT processes...".to_string(), Some(15), "INFO");
    let mut terminated_pids = Vec::new();
    for proc_item in owned_processes {
        adapter.terminate_process(proc_item.pid)?;
        terminated_pids.push(proc_item.pid);
    }

    // Step 2: Remove installed Appx packages & verify none remain before touching service/aliases
    emit(2, "packages", "Removing installed OpenAI.Codex Appx packages...".to_string(), Some(35), "INFO");
    let mut removed_packages = Vec::new();
    for pkg in &official {
        adapter.remove_package(&pkg.full_name)?;
        removed_packages.push(pkg.full_name.clone());
    }

    let remaining: Vec<InstalledPackage> = adapter
        .find_installed_packages()?
        .into_iter()
        .filter(is_official_installed_package)
        .collect();
    if let Some(rem) = remaining.first() {
        return Err(AppError::PackageStillPresent {
            package: rem.full_name.clone(),
        });
    }

    // Step 3: Remove machine-wide provisioned packages
    emit(3, "provisioned", "Checking machine-wide provisioned packages...".to_string(), Some(55), "INFO");
    let mut removed_provisioned = false;
    for prov in adapter.find_provisioned_packages()? {
        if prov.eq_ignore_ascii_case(APP_PACKAGE_NAME)
            || prov.starts_with(&format!("{APP_PACKAGE_NAME}_"))
        {
            adapter.remove_provisioned_package(&prov)?;
            removed_provisioned = true;
        }
    }

    // Step 4: Stop & delete service + verify SCM code 1060 + clean execution aliases
    emit(4, "service", format!("Stopping and verifying absence of {APP_SERVICE_NAME}..."), Some(78), "INFO");
    let svc_after = adapter.stop_and_delete_service(APP_SERVICE_NAME)?;
    if svc_after.query_code != 1060 || svc_after.exists {
        return Err(AppError::ServiceStillPresent {
            service: APP_SERVICE_NAME.to_string(),
            code: svc_after.query_code,
            detail: format!("state={}", svc_after.state),
        });
    }
    adapter.clean_execution_aliases(APP_FAMILY_NAME)?;

    // Step 5: Opt-in cleanup & firewall policy notice
    emit(5, "cleanup", "Processing optional user/CLI data cleanup...".to_string(), Some(95), "INFO");
    let mut removed_user_data = false;
    if req.remove_user_data {
        if let Some(dir) = adapter.user_data_dir() {
            removed_user_data = adapter.remove_dir_if_exists(&dir)?;
        }
    }
    let mut removed_cli_config = false;
    if req.remove_cli_config {
        if let Some(dir) = adapter.cli_config_dir() {
            removed_cli_config = adapter.remove_dir_if_exists(&dir)?;
        }
    }

    let firewall_notice = msg(lang, MsgKey::FirewallPreserved).to_string();
    if req.clean_firewall {
        emit(5, "firewall", firewall_notice.clone(), Some(98), "INFO");
    }

    emit(5, "done", "Uninstall and cleanup verification passed.".to_string(), Some(100), "INFO");

    Ok(UninstallResult {
        removed_packages,
        removed_provisioned,
        service_absent_verified: true,
        service_query_code: svc_after.query_code,
        terminated_pids,
        removed_user_data,
        removed_cli_config,
        firewall_notice,
        log_path,
    })
}
