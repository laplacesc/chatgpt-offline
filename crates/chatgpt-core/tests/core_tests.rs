use chatgpt_core::constants::{
    APP_FAMILY_NAME, APP_PACKAGE_NAME, APP_PUBLISHER, MIN_MSIX_SIZE_BYTES,
    MIN_OS_BUILD, REQUIRED_FREE_BYTES,
};
use chatgpt_core::downloader::{
    download_official_artifacts, AuthenticodeVerifier, DownloadEndpoints, DownloadRequest,
};
use chatgpt_core::error::{explain_appx_hresult, extract_hresult, AppError};
use chatgpt_core::i18n::Language;
use chatgpt_core::msix::{
    compare_msix_versions, discover_local_package_with_min, parse_msix_manifest_xml,
    parse_x500_rdns, validate_license_xml_str, verify_package_contract, SignatureInfo,
};
use chatgpt_core::platform::{
    check_free_space, collect_uninstall_inventory, execute_install_with_min_size,
    execute_uninstall, is_app_owned_process_path, normalize_drive_root, DriveInfo, HostStatus,
    InstallRequest, InstalledPackage, PlatformAdapter, ProcessRecord, ServiceStatus,
    ServicingStatus, UninstallRequest,
};
use chatgpt_core::portable::{read_log_file, PortableConfig, PortablePaths, RunLogger};
use std::collections::HashMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use tempfile::TempDir;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio_util::sync::CancellationToken;
use zip::write::SimpleFileOptions;
use zip::ZipWriter;

fn build_test_msix(
    path: &Path,
    name: &str,
    version: &str,
    arch: &str,
    publisher: &str,
    has_service: bool,
    pad_bytes: usize,
) {
    let file = fs::File::create(path).unwrap();
    let mut zip = ZipWriter::new(file);
    let opts = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    let ext_xml = if has_service {
        r#"<Applications><Application Id="App"><Extensions><desktop6:Extension Category="windows.service"/></Extensions></Application></Applications>"#
    } else {
        r#"<Applications><Application Id="App"/></Applications>"#
    };
    let manifest = format!(
        r#"<?xml version="1.0" encoding="utf-8"?>
<Package xmlns="http://schemas.microsoft.com/appx/manifest/foundation/windows10"
         xmlns:desktop6="http://schemas.microsoft.com/appx/manifest/desktop/windows10/6">
  <Identity Name="{name}" Publisher="{publisher}" Version="{version}" ProcessorArchitecture="{arch}" />
  <Properties><DisplayName>ChatGPT</DisplayName></Properties>
  {ext_xml}
</Package>"#
    );
    zip.start_file("AppxManifest.xml", opts).unwrap();
    zip.write_all(manifest.as_bytes()).unwrap();
    if pad_bytes > 0 {
        zip.start_file("payload.bin", opts).unwrap();
        zip.write_all(&vec![0x42u8; pad_bytes]).unwrap();
    }
    zip.finish().unwrap();
}

#[derive(Clone)]
struct MockState {
    os_build: u32,
    arch: String,
    is_elevated: bool,
    sideloading_enabled: bool,
    drives: HashMap<String, DriveInfo>,
    installed: Vec<InstalledPackage>,
    provisioned: Vec<String>,
    service: ServiceStatus,
    servicing: ServicingStatus,
    processes: Vec<ProcessRecord>,
    signatures: HashMap<PathBuf, SignatureInfo>,
    default_signature: SignatureInfo,
    fail_add_package: Option<String>,
    add_package_registers: bool,
    fail_provision: bool,
    fail_uninstall_remove: bool,
    service_remains_after_delete: Option<ServiceStatus>,
    calls: Vec<String>,
    killed_pids: Vec<u32>,
    user_data_dir: Option<PathBuf>,
    cli_config_dir: Option<PathBuf>,
}

fn valid_signature() -> SignatureInfo {
    SignatureInfo {
        valid: true,
        status: "Valid".to_string(),
        signer_subject: Some(APP_PUBLISHER.to_string()),
        reason: None,
    }
}

impl Default for MockState {
    fn default() -> Self {
        Self {
            os_build: MIN_OS_BUILD,
            arch: "x64".to_string(),
            is_elevated: true,
            sideloading_enabled: false,
            drives: HashMap::new(),
            installed: Vec::new(),
            provisioned: Vec::new(),
            service: ServiceStatus {
                exists: false,
                state: "NotFound".to_string(),
                query_code: 1060,
                orphan_registry_present: false,
            },
            servicing: ServicingStatus::default(),
            processes: Vec::new(),
            signatures: HashMap::new(),
            default_signature: valid_signature(),
            fail_add_package: None,
            add_package_registers: true,
            fail_provision: false,
            fail_uninstall_remove: false,
            service_remains_after_delete: None,
            calls: Vec::new(),
            killed_pids: Vec::new(),
            user_data_dir: None,
            cli_config_dir: None,
        }
    }
}

struct MockPlatform {
    state: Arc<Mutex<MockState>>,
}

impl MockPlatform {
    fn new(state: MockState) -> Self {
        Self {
            state: Arc::new(Mutex::new(state)),
        }
    }
}

impl AuthenticodeVerifier for MockPlatform {
    fn verify_file(&self, path: &Path) -> Result<SignatureInfo, AppError> {
        let st = self.state.lock().unwrap();
        Ok(st
            .signatures
            .get(path)
            .cloned()
            .unwrap_or_else(|| st.default_signature.clone()))
    }
}

impl PlatformAdapter for MockPlatform {
    fn host_status(&self, paths: &PortablePaths) -> Result<HostStatus, AppError> {
        let st = self.state.lock().unwrap();
        Ok(HostStatus {
            os_build: st.os_build,
            os_caption: "Windows 11 Pro".to_string(),
            arch: st.arch.clone(),
            is_elevated: st.is_elevated,
            current_user_sid: "S-1-5-21-1001".to_string(),
            sideloading_enabled: st.sideloading_enabled,
            installed_packages: st.installed.clone(),
            provisioned_present: !st.provisioned.is_empty(),
            service_status: st.service.clone(),
            servicing_status: st.servicing.clone(),
            drives: st.drives.values().cloned().collect(),
            portable_paths: paths.clone(),
        })
    }

    fn drive_info(&self, drive_root: &str) -> Result<DriveInfo, AppError> {
        let st = self.state.lock().unwrap();
        st.drives
            .get(drive_root)
            .cloned()
            .ok_or_else(|| AppError::InvalidDrive {
                drive: drive_root.to_string(),
                reason: "Drive not found".to_string(),
            })
    }

    fn enable_sideloading(&self) -> Result<(), AppError> {
        let mut st = self.state.lock().unwrap();
        st.calls.push("enable_sideloading".to_string());
        st.sideloading_enabled = true;
        Ok(())
    }

    fn find_installed_packages(&self) -> Result<Vec<InstalledPackage>, AppError> {
        Ok(self.state.lock().unwrap().installed.clone())
    }

    fn find_provisioned_packages(&self) -> Result<Vec<String>, AppError> {
        Ok(self.state.lock().unwrap().provisioned.clone())
    }

    fn add_package(
        &self,
        msix_path: &Path,
        target_drive_root: Option<&str>,
        force_update: bool,
        on_progress: &mut dyn FnMut(u8),
    ) -> Result<(), AppError> {
        let manifest = chatgpt_core::msix::read_msix_manifest(msix_path)?;
        let mut st = self.state.lock().unwrap();
        st.calls.push(format!(
            "add_package:drive={:?}:force_update={force_update}",
            target_drive_root
        ));
        if let Some(err) = st.fail_add_package.clone() {
            let hr = extract_hresult(&err).unwrap_or_else(|| "0x80073CF3".to_string());
            return Err(AppError::AppxDeploymentError {
                hresult: hr,
                raw: err,
            });
        }
        on_progress(50);
        on_progress(100);
        if !st.add_package_registers {
            return Ok(());
        }
        let root = target_drive_root.unwrap_or("C:\\");
        st.installed.retain(|p| p.name != APP_PACKAGE_NAME);
        st.installed.push(InstalledPackage {
            name: APP_PACKAGE_NAME.to_string(),
            family_name: APP_FAMILY_NAME.to_string(),
            full_name: format!("{APP_PACKAGE_NAME}_{}_x64__2p2nqsd0c76g0", manifest.version),
            version: manifest.version,
            publisher: APP_PUBLISHER.to_string(),
            install_location: Some(format!("{root}Program Files\\WindowsApps\\{APP_FAMILY_NAME}")),
            status_ok: true,
        });
        Ok(())
    }

    fn move_package_to_drive(
        &self,
        full_name: &str,
        drive_root: &str,
        on_progress: &mut dyn FnMut(u8),
    ) -> Result<(), AppError> {
        let mut st = self.state.lock().unwrap();
        st.calls.push(format!("move_package:{full_name}->{drive_root}"));
        on_progress(100);
        for pkg in &mut st.installed {
            if pkg.full_name == full_name {
                pkg.install_location = Some(format!("{drive_root}WpSystem\\{APP_FAMILY_NAME}"));
            }
        }
        Ok(())
    }

    fn add_provisioned_package(
        &self,
        _msix_path: &Path,
        _license_path: Option<&Path>,
    ) -> Result<(), AppError> {
        let mut st = self.state.lock().unwrap();
        st.calls.push("add_provisioned_package".to_string());
        if st.fail_provision {
            return Err(AppError::Other("DISM failed".to_string()));
        }
        st.provisioned.push(APP_PACKAGE_NAME.to_string());
        Ok(())
    }

    fn remove_provisioned_package(&self, pkg_name: &str) -> Result<(), AppError> {
        let mut st = self.state.lock().unwrap();
        st.calls.push(format!("remove_provisioned:{pkg_name}"));
        st.provisioned.retain(|p| p != pkg_name);
        Ok(())
    }

    fn remove_package(&self, full_name: &str) -> Result<(), AppError> {
        let mut st = self.state.lock().unwrap();
        st.calls.push(format!("remove_package:{full_name}"));
        if !st.fail_uninstall_remove {
            st.installed.retain(|p| p.full_name != full_name);
        }
        Ok(())
    }

    fn query_service(&self, _service_name: &str) -> Result<ServiceStatus, AppError> {
        Ok(self.state.lock().unwrap().service.clone())
    }

    fn stop_service(&self, service_name: &str) -> Result<(), AppError> {
        let mut st = self.state.lock().unwrap();
        st.calls.push(format!("stop_service:{service_name}"));
        st.service.state = "Stopped".to_string();
        Ok(())
    }

    fn stop_and_delete_service(&self, service_name: &str) -> Result<ServiceStatus, AppError> {
        let mut st = self.state.lock().unwrap();
        st.calls.push(format!("stop_and_delete_service:{service_name}"));
        if let Some(rem) = st.service_remains_after_delete.clone() {
            return Ok(rem);
        }
        st.service = ServiceStatus {
            exists: false,
            state: "NotFound".to_string(),
            query_code: 1060,
            orphan_registry_present: false,
        };
        Ok(st.service.clone())
    }

    fn list_processes(&self) -> Result<Vec<ProcessRecord>, AppError> {
        Ok(self.state.lock().unwrap().processes.clone())
    }

    fn terminate_process(&self, pid: u32) -> Result<(), AppError> {
        let mut st = self.state.lock().unwrap();
        st.calls.push(format!("terminate_process:{pid}"));
        st.killed_pids.push(pid);
        Ok(())
    }

    fn clean_execution_aliases(&self, family_name: &str) -> Result<(), AppError> {
        let mut st = self.state.lock().unwrap();
        st.calls.push(format!("clean_execution_aliases:{family_name}"));
        Ok(())
    }

    fn remove_dir_if_exists(&self, path: &Path) -> Result<bool, AppError> {
        if path.exists() {
            fs::remove_dir_all(path)?;
            Ok(true)
        } else {
            Ok(false)
        }
    }

    fn user_data_dir(&self) -> Option<PathBuf> {
        self.state.lock().unwrap().user_data_dir.clone()
    }

    fn cli_config_dir(&self) -> Option<PathBuf> {
        self.state.lock().unwrap().cli_config_dir.clone()
    }
}

fn base_state() -> MockState {
    let mut drives = HashMap::new();
    drives.insert(
        "C:\\".to_string(),
        DriveInfo {
            letter: "C".to_string(),
            root: "C:\\".to_string(),
            volume_name: "OS".to_string(),
            file_system: "NTFS".to_string(),
            is_fixed: true,
            free_bytes: 20 * 1024 * 1024 * 1024,
            total_bytes: 100 * 1024 * 1024 * 1024,
        },
    );
    drives.insert(
        "D:\\".to_string(),
        DriveInfo {
            letter: "D".to_string(),
            root: "D:\\".to_string(),
            volume_name: "Apps".to_string(),
            file_system: "NTFS".to_string(),
            is_fixed: true,
            free_bytes: 50 * 1024 * 1024 * 1024,
            total_bytes: 100 * 1024 * 1024 * 1024,
        },
    );
    MockState {
        os_build: MIN_OS_BUILD,
        arch: "x64".to_string(),
        is_elevated: true,
        drives,
        service: ServiceStatus {
            exists: false,
            state: "NotFound".to_string(),
            query_code: 1060,
            orphan_registry_present: false,
        },
        ..Default::default()
    }
}

#[test]
fn unrounded_disk_threshold_rejects_2_96_gib() {
    let below = DriveInfo {
        letter: "C".to_string(),
        root: "C:\\".to_string(),
        volume_name: "OS".to_string(),
        file_system: "NTFS".to_string(),
        is_fixed: true,
        free_bytes: (2.96 * 1024.0 * 1024.0 * 1024.0) as u64,
        total_bytes: 100 * 1024 * 1024 * 1024,
    };
    assert!(matches!(
        check_free_space(&below),
        Err(AppError::InsufficientDiskSpace { .. })
    ));

    let exact = DriveInfo {
        free_bytes: REQUIRED_FREE_BYTES,
        ..below
    };
    assert!(check_free_space(&exact).is_ok());
}

#[test]
fn read_only_portable_fallback_and_logger_none_when_blocked() {
    let tmp = TempDir::new().unwrap();
    // A regular file path cannot host new probe files on either Windows or Unix
    // (Windows ignores FILE_ATTRIBUTE_READONLY on directories for file creation).
    let unwritable_exe_dir = tmp.path().join("readonly_blocker");
    fs::write(&unwritable_exe_dir, b"ro").unwrap();

    let paths = PortablePaths::resolve_from(&unwritable_exe_dir, tmp.path());
    assert!(paths.read_only_mode);
    assert!(paths.log_dir.starts_with(tmp.path()));

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let ro_dir = tmp.path().join("readonly_dir");
        fs::create_dir_all(&ro_dir).unwrap();
        fs::set_permissions(&ro_dir, fs::Permissions::from_mode(0o555)).unwrap();
        let unix_paths = PortablePaths::resolve_from(&ro_dir, tmp.path());
        assert!(unix_paths.read_only_mode);
        assert!(unix_paths.log_dir.starts_with(tmp.path()));
        let _ = fs::set_permissions(&ro_dir, fs::Permissions::from_mode(0o755));
    }

    // Verify RunLogger returns None when log_dir itself cannot be created/written
    let blocked_file = tmp.path().join("not_a_dir");
    fs::write(&blocked_file, b"x").unwrap();
    assert!(RunLogger::new_for_dir(&blocked_file, "install").is_none());

    let cfg = PortableConfig::default();
    cfg.save(&paths.config_path).unwrap();
    assert_eq!(PortableConfig::load(&paths.config_path).language, Language::ZhCn);
}

#[test]
fn force_never_bypasses_publisher_pinning_or_signature() {
    let xml = format!(
        r#"<Package><Identity Name="{APP_PACKAGE_NAME}" Publisher="CN=Untrusted" Version="1.0.0.0" ProcessorArchitecture="x64" /></Package>"#
    );
    let manifest = parse_msix_manifest_xml(&xml).unwrap();
    let sig = SignatureInfo {
        valid: true,
        status: "Valid".to_string(),
        signer_subject: Some(APP_PUBLISHER.to_string()),
        reason: None,
    };
    assert!(matches!(
        verify_package_contract(&manifest, &sig, "x64"),
        Err(AppError::PublisherMismatch { .. })
    ));

    let official_xml = format!(
        r#"<Package><Identity Name="{APP_PACKAGE_NAME}" Publisher="{APP_PUBLISHER}" Version="1.0.0.0" ProcessorArchitecture="x64" /></Package>"#
    );
    let official_manifest = parse_msix_manifest_xml(&official_xml).unwrap();
    let bad_sig = SignatureInfo {
        valid: false,
        status: "NotSigned".to_string(),
        signer_subject: None,
        reason: Some("Unsigned".to_string()),
    };
    assert!(matches!(
        verify_package_contract(&official_manifest, &bad_sig, "x64"),
        Err(AppError::SignatureInvalid { .. })
    ));
}

#[test]
fn package_discovery_prefers_arch_name_and_rejects_small_file() {
    let tmp = TempDir::new().unwrap();
    let small = tmp.path().join("ChatGPT-x64.msix");
    fs::write(&small, b"too small").unwrap();
    assert!(matches!(
        discover_local_package_with_min(tmp.path(), "x64", MIN_MSIX_SIZE_BYTES),
        Err(AppError::InvalidPackageFile { .. })
    ));

    let fallback = tmp.path().join("custom.msix");
    build_test_msix(&fallback, APP_PACKAGE_NAME, "1.2.3.4", "x64", APP_PUBLISHER, false, 1024);
    fs::remove_file(&small).unwrap();
    let found = discover_local_package_with_min(tmp.path(), "x64", 512).unwrap();
    assert_eq!(found, fallback);

    build_test_msix(&small, APP_PACKAGE_NAME, "1.2.3.4", "x64", APP_PUBLISHER, false, 1024);
    let preferred = discover_local_package_with_min(tmp.path(), "x64", 512).unwrap();
    assert_eq!(preferred, small);
}

#[test]
fn downgrade_uses_in_place_update_and_never_uninstalls_on_failure() {
    let tmp = TempDir::new().unwrap();
    let pkg = tmp.path().join("ChatGPT-x64.msix");
    build_test_msix(&pkg, APP_PACKAGE_NAME, "1.2025.100.0", "x64", APP_PUBLISHER, true, 128);
    fs::write(tmp.path().join("ChatGPT-License.xml"), "<License><Id>1</Id></License>").unwrap();

    let mut st = base_state();
    st.installed.push(InstalledPackage {
        name: APP_PACKAGE_NAME.to_string(),
        family_name: APP_FAMILY_NAME.to_string(),
        full_name: format!("{APP_PACKAGE_NAME}_1.2026.200.0_x64__2p2nqsd0c76g0"),
        version: "1.2026.200.0".to_string(),
        publisher: APP_PUBLISHER.to_string(),
        install_location: Some(format!("C:\\Program Files\\WindowsApps\\{APP_FAMILY_NAME}")),
        status_ok: true,
    });
    st.fail_add_package = Some("Deployment failed 0x80073D06".to_string());

    let adapter = MockPlatform::new(st);
    let paths = PortablePaths::resolve_from(tmp.path(), tmp.path());

    // Without confirmation/force -> rejected before touching system
    let err = execute_install_with_min_size(
        &adapter,
        &paths,
        &InstallRequest {
            package_path: pkg.clone(),
            install_drive: None,
            force: false,
            skip_provision: false,
            allow_downgrade: false,
        },
        64,
        |_| {},
    )
    .unwrap_err();
    assert!(matches!(err, AppError::DowngradeRequiresConfirmation { .. }));

    // Confirmed downgrade fails cleanly without calling remove_package
    let err2 = execute_install_with_min_size(
        &adapter,
        &paths,
        &InstallRequest {
            package_path: pkg,
            install_drive: None,
            force: false,
            skip_provision: false,
            allow_downgrade: true,
        },
        64,
        |_| {},
    )
    .unwrap_err();
    assert!(matches!(err2, AppError::AppxDeploymentError { .. }));
    let guard = adapter.state.lock().unwrap();
    assert_eq!(guard.installed.len(), 1);
    assert!(!guard.calls.iter().any(|c| c.starts_with("remove_package")));
}

#[test]
fn drive_migration_and_custom_drive_install_provision_license() {
    let tmp = TempDir::new().unwrap();
    let pkg = tmp.path().join("ChatGPT-x64.msix");
    build_test_msix(&pkg, APP_PACKAGE_NAME, "1.2026.200.0", "x64", APP_PUBLISHER, false, 128);
    fs::write(tmp.path().join("ChatGPT-License.xml"), "<License/>").unwrap();

    let mut st = base_state();
    st.installed.push(InstalledPackage {
        name: APP_PACKAGE_NAME.to_string(),
        family_name: APP_FAMILY_NAME.to_string(),
        full_name: format!("{APP_PACKAGE_NAME}_1.2026.200.0_x64__2p2nqsd0c76g0"),
        version: "1.2026.200.0".to_string(),
        publisher: APP_PUBLISHER.to_string(),
        install_location: Some(format!("C:\\Program Files\\WindowsApps\\{APP_FAMILY_NAME}")),
        status_ok: true,
    });
    let adapter = MockPlatform::new(st);
    let paths = PortablePaths::resolve_from(tmp.path(), tmp.path());

    let res = execute_install_with_min_size(
        &adapter,
        &paths,
        &InstallRequest {
            package_path: pkg,
            install_drive: Some("D:".to_string()),
            force: false,
            skip_provision: false,
            allow_downgrade: false,
        },
        64,
        |_| {},
    )
    .unwrap();
    assert_eq!(res.action, "migrate_drive");
    assert_eq!(res.target_drive.as_deref(), Some("D:\\"));
    assert!(res.provisioned);
    assert!(adapter.state.lock().unwrap().calls.iter().any(|c| c == "add_provisioned_package"));

    // Fresh install onto a chosen drive must still import ChatGPT-License.xml via provisioning.
    let fresh_pkg = tmp.path().join("fresh").join("ChatGPT-x64.msix");
    fs::create_dir_all(fresh_pkg.parent().unwrap()).unwrap();
    build_test_msix(&fresh_pkg, APP_PACKAGE_NAME, "1.2026.200.0", "x64", APP_PUBLISHER, false, 128);
    fs::write(fresh_pkg.with_file_name("ChatGPT-License.xml"), "<License/>").unwrap();
    let adapter = MockPlatform::new(base_state());
    let res = execute_install_with_min_size(
        &adapter,
        &paths,
        &InstallRequest {
            package_path: fresh_pkg,
            install_drive: Some("D:".to_string()),
            force: false,
            skip_provision: false,
            allow_downgrade: false,
        },
        64,
        |_| {},
    )
    .unwrap();
    assert_eq!(res.action, "fresh_install");
    assert!(res.provisioned);
    assert!(adapter.state.lock().unwrap().calls.iter().any(|c| c == "add_provisioned_package"));
}

#[test]
fn uninstall_verifies_app_owned_paths_and_scm_1060() {
    let tmp = TempDir::new().unwrap();
    let user_data = tmp.path().join("OpenAI");
    let cli_cfg = tmp.path().join(".codex");
    fs::create_dir_all(&user_data).unwrap();
    fs::create_dir_all(&cli_cfg).unwrap();

    let official_root = format!("C:\\Program Files\\WindowsApps\\{APP_FAMILY_NAME}");
    let mut st = base_state();
    st.installed.push(InstalledPackage {
        name: APP_PACKAGE_NAME.to_string(),
        family_name: APP_FAMILY_NAME.to_string(),
        full_name: format!("{APP_PACKAGE_NAME}_1.2026.200.0_x64__2p2nqsd0c76g0"),
        version: "1.2026.200.0".to_string(),
        publisher: APP_PUBLISHER.to_string(),
        install_location: Some(official_root.clone()),
        status_ok: true,
    });
    st.provisioned.push(APP_PACKAGE_NAME.to_string());
    st.service = ServiceStatus {
        exists: true,
        state: "Running".to_string(),
        query_code: 0,
        orphan_registry_present: false,
    };
    st.processes = vec![
        ProcessRecord {
            pid: 101,
            exe_name: "ChatGPT.exe".to_string(),
            exe_path: Some(format!("{official_root}\\app\\ChatGPT.exe")),
        },
        ProcessRecord {
            pid: 202,
            exe_name: "ChatGPT.exe".to_string(),
            exe_path: Some("C:\\Users\\alice\\Downloads\\ChatGPT.exe".to_string()),
        },
        ProcessRecord {
            pid: 303,
            exe_name: "codex.exe".to_string(),
            exe_path: Some("C:\\Tools\\codex.exe".to_string()),
        },
    ];
    st.user_data_dir = Some(user_data.clone());
    st.cli_config_dir = Some(cli_cfg.clone());

    let adapter = MockPlatform::new(st);
    let paths = PortablePaths::resolve_from(tmp.path(), tmp.path());

    let inv = collect_uninstall_inventory(&adapter, &paths).unwrap();
    assert_eq!(inv.running_owned_pids, vec![101]);

    // Without force, running app-owned processes block uninstall before anything is touched
    let blocked = execute_uninstall(
        &adapter,
        &paths,
        &UninstallRequest {
            force: false,
            remove_user_data: false,
            remove_cli_config: false,
            clean_firewall: false,
        },
        Language::EnUs,
        |_| {},
    )
    .unwrap_err();
    assert!(matches!(blocked, AppError::UninstallBlocked { .. }));
    assert!(adapter.state.lock().unwrap().calls.is_empty());

    // First verify failure if SCM returns 1072 (marked for delete) instead of 1060
    adapter.state.lock().unwrap().service_remains_after_delete = Some(ServiceStatus {
        exists: true,
        state: "DeletePending".to_string(),
        query_code: 1072,
        orphan_registry_present: false,
    });
    let err = execute_uninstall(
        &adapter,
        &paths,
        &UninstallRequest {
            force: true,
            remove_user_data: false,
            remove_cli_config: false,
            clean_firewall: false,
        },
        Language::EnUs,
        |_| {},
    )
    .unwrap_err();
    assert!(matches!(err, AppError::ServiceStillPresent { code: 1072, .. }));
    assert!(user_data.exists());
    assert!(cli_cfg.exists());

    // Now re-seed installed and succeed with 1060 verification and opt-in cleanup off
    adapter.state.lock().unwrap().service_remains_after_delete = None;
    let res = execute_uninstall(
        &adapter,
        &paths,
        &UninstallRequest {
            force: true,
            remove_user_data: false,
            remove_cli_config: false,
            clean_firewall: true,
        },
        Language::EnUs,
        |_| {},
    )
    .unwrap();
    assert!(res.service_absent_verified);
    assert_eq!(res.service_query_code, 1060);
    assert!(res.firewall_notice.contains("preserved"));
    assert!(user_data.exists());
    assert!(cli_cfg.exists());

    // Only PID 101 was terminated, never unrelated 202 or 303
    assert!(!adapter.state.lock().unwrap().killed_pids.contains(&202));
    assert!(!adapter.state.lock().unwrap().killed_pids.contains(&303));
    // Service was gracefully stopped before app-owned process termination, and deleted only after package removal
    let calls = &adapter.state.lock().unwrap().calls;
    let stop_idx = calls.iter().position(|c| c.starts_with("stop_service:")).unwrap();
    let term_idx = calls.iter().position(|c| c == "terminate_process:101").unwrap();
    let rem_idx = calls.iter().position(|c| c.starts_with("remove_package:")).unwrap();
    let del_idx = calls.iter().position(|c| c.starts_with("stop_and_delete_service:")).unwrap();
    assert!(stop_idx < term_idx && term_idx < rem_idx && rem_idx < del_idx);
}

#[test]
fn helper_invariants_drive_paths_versions_and_hresult_explain() {
    assert_eq!(normalize_drive_root("d").unwrap(), "D:\\");
    assert_eq!(normalize_drive_root("D:\\").unwrap(), "D:\\");
    assert!(normalize_drive_root("D:\\sub").is_err());
    assert!(normalize_drive_root("1:").is_err());
    assert_eq!(
        compare_msix_versions("1.2026.10.2", "1.2026.2.99"),
        std::cmp::Ordering::Greater
    );
    assert!(validate_license_xml_str("<License><Data/></License>").is_ok());
    assert!(validate_license_xml_str("<NotLicense/>").is_err());
    assert!(explain_appx_hresult("0x80073D28", Language::ZhCn).is_some());
    assert!(!is_app_owned_process_path(
        Some("C:\\Users\\bob\\Desktop\\ChatGPT.exe"),
        "ChatGPT.exe",
        &[format!("C:\\Program Files\\WindowsApps\\{APP_FAMILY_NAME}")],
    ));
}

struct StubVerifier(bool);
impl AuthenticodeVerifier for StubVerifier {
    fn verify_file(&self, _path: &Path) -> Result<SignatureInfo, AppError> {
        if self.0 {
            Ok(valid_signature())
        } else {
            Ok(SignatureInfo {
                valid: false,
                status: "NotSigned".to_string(),
                signer_subject: None,
                reason: Some("Bad sig".to_string()),
            })
        }
    }
}

#[tokio::test]
async fn downloader_atomic_swap_preserves_existing_on_failure_and_reuses_valid_local() {
    let tmp = TempDir::new().unwrap();
    let src_dir = tmp.path().join("src");
    let out_dir = tmp.path().join("pkg");
    fs::create_dir_all(&src_dir).unwrap();
    fs::create_dir_all(&out_dir).unwrap();

    let good_msix = src_dir.join("ChatGPT-x64.msix");
    build_test_msix(&good_msix, APP_PACKAGE_NAME, "1.2026.300.0", "x64", APP_PUBLISHER, false, 2048);
    let msix_bytes = fs::read(&good_msix).unwrap();
    let lic_bytes = b"<License><Valid>true</Valid></License>".to_vec();

    // Seed existing valid local pair
    let existing_msix = out_dir.join("ChatGPT-x64.msix");
    let existing_lic = out_dir.join("ChatGPT-License.xml");
    fs::write(&existing_msix, &msix_bytes).unwrap();
    fs::write(&existing_lic, &lic_bytes).unwrap();

    // Start local mock HTTP server serving bad/truncated MSIX
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let server_msix = msix_bytes.clone();
    let server_lic = lic_bytes.clone();
    let handle = tokio::spawn(async move {
        for _ in 0..8 {
            let Ok((mut sock, _)) = listener.accept().await else {
                break;
            };
            let msix = server_msix.clone();
            let lic = server_lic.clone();
            tokio::spawn(async move {
                let mut buf = [0u8; 1024];
                let n = sock.read(&mut buf).await.unwrap_or(0);
                let req = String::from_utf8_lossy(&buf[..n]);
                let first_line = req.lines().next().unwrap_or("");
                let is_head = first_line.starts_with("HEAD ");
                let (body, content_len_override) = if first_line.contains("/bad-len") {
                    (b"short".to_vec(), Some(10u64))
                } else if first_line.contains("License.xml") {
                    (lic, None)
                } else {
                    (msix, None)
                };
                let clen = content_len_override.unwrap_or(body.len() as u64);
                let header = format!(
                    "HTTP/1.1 200 OK\r\nContent-Length: {clen}\r\nConnection: close\r\n\r\n"
                );
                let _ = sock.write_all(header.as_bytes()).await;
                if !is_head {
                    let _ = sock.write_all(&body).await;
                }
            });
        }
    });

    let endpoints_bad = DownloadEndpoints {
        msix_x64_url: format!("http://{addr}/bad-len"),
        msix_arm64_url: format!("http://{addr}/ChatGPT-arm64.msix"),
        license_url: format!("http://{addr}/ChatGPT-License.xml"),
        min_msix_size_bytes: 1024,
    };

    // 1. Reuse existing valid local pair without hitting network when force=false
    let reused = download_official_artifacts(
        &DownloadRequest {
            arch: "x64".to_string(),
            out_dir: out_dir.clone(),
            force: false,
        },
        &endpoints_bad,
        tmp.path(),
        &StubVerifier(true),
        CancellationToken::new(),
        |_| {},
    )
    .await
    .unwrap();
    assert!(reused.reused);

    // 2. Force download against invalid small endpoint fails at size stage and preserves existing valid file!
    let err = download_official_artifacts(
        &DownloadRequest {
            arch: "x64".to_string(),
            out_dir: out_dir.clone(),
            force: true,
        },
        &endpoints_bad,
        tmp.path(),
        &StubVerifier(true),
        CancellationToken::new(),
        |_| {},
    )
    .await
    .unwrap_err();
    assert!(matches!(err, AppError::DownloadFailed { stage, .. } if stage == "size"));
    assert_eq!(fs::read(&existing_msix).unwrap(), msix_bytes);
    assert_eq!(fs::read(&existing_lic).unwrap(), lic_bytes);

    // 3. Valid force download succeeds and swaps atomically
    let endpoints_ok = DownloadEndpoints {
        msix_x64_url: format!("http://{addr}/ChatGPT-x64.msix"),
        msix_arm64_url: format!("http://{addr}/ChatGPT-arm64.msix"),
        license_url: format!("http://{addr}/ChatGPT-License.xml"),
        min_msix_size_bytes: 1024,
    };
    let ok = download_official_artifacts(
        &DownloadRequest {
            arch: "x64".to_string(),
            out_dir: out_dir.clone(),
            force: true,
        },
        &endpoints_ok,
        tmp.path(),
        &StubVerifier(true),
        CancellationToken::new(),
        |_| {},
    )
    .await
    .unwrap();
    assert!(!ok.reused);
    assert_eq!(ok.version, "1.2026.300.0");

    handle.abort();
}

fn fresh_install_request(pkg: PathBuf) -> InstallRequest {
    InstallRequest {
        package_path: pkg,
        install_drive: None,
        force: false,
        skip_provision: true,
        allow_downgrade: false,
    }
}

fn official_manifest() -> chatgpt_core::msix::MsixManifestInfo {
    parse_msix_manifest_xml(&format!(
        r#"<Package><Identity Name="{APP_PACKAGE_NAME}" Publisher="{APP_PUBLISHER}" Version="1.0.0.0" ProcessorArchitecture="x64" /></Package>"#
    ))
    .unwrap()
}

#[test]
fn signer_cn_must_match_exactly_not_as_substring() {
    let manifest = official_manifest();
    let signed_by = |subject: &str| SignatureInfo {
        valid: true,
        status: "Valid".to_string(),
        signer_subject: Some(subject.to_string()),
        reason: None,
    };

    let genuine = format!("{APP_PUBLISHER}, O=OpenAI OpCo, L=San Francisco, S=California, C=US");
    assert!(verify_package_contract(&manifest, &signed_by(&genuine), "x64").is_ok());

    for spoof in [
        format!("{APP_PUBLISHER}-evil, O=Attacker"),
        format!("CN=Attacker, O=\"{APP_PUBLISHER}\""),
        format!("CN=Attacker, OU={APP_PUBLISHER}"),
    ] {
        assert!(
            matches!(
                verify_package_contract(&manifest, &signed_by(&spoof), "x64"),
                Err(AppError::PublisherMismatch { .. })
            ),
            "spoofed signer accepted: {spoof}"
        );
    }

    let rdns = parse_x500_rdns(r#"CN="OpenAI, L.L.C.", O=OpenAI, ST=California"#);
    assert_eq!(rdns.get("CN").map(String::as_str), Some("OpenAI, L.L.C."));
    assert_eq!(rdns.get("S").map(String::as_str), Some("California"));
}

#[test]
fn read_log_file_accepts_bare_names_only() {
    let tmp = TempDir::new().unwrap();
    let log_dir = tmp.path().join("log");
    fs::create_dir_all(&log_dir).unwrap();
    fs::write(log_dir.join("install-1.log"), "[INFO] ok").unwrap();
    fs::write(tmp.path().join("secret.txt"), "secret").unwrap();

    assert_eq!(read_log_file(&log_dir, "install-1.log").unwrap(), "[INFO] ok");
    for bad in ["..\\secret.txt", "../secret.txt", "a/b", "a\\b", "..", "C:secret.txt", ""] {
        assert!(read_log_file(&log_dir, bad).is_err(), "accepted {bad:?}");
    }
}

#[test]
fn config_save_overwrites_existing_file() {
    let tmp = TempDir::new().unwrap();
    let path = tmp.path().join("config.json");
    PortableConfig::default().save(&path).unwrap();
    let cfg = PortableConfig {
        language: Language::EnUs,
        ..PortableConfig::default()
    };
    cfg.save(&path).unwrap();
    assert_eq!(PortableConfig::load(&path).language, Language::EnUs);
    let leftovers = fs::read_dir(tmp.path()).unwrap().count();
    assert_eq!(leftovers, 1, "temporary config files must not be left behind");
}

#[test]
fn install_fails_when_package_absent_after_deploy() {
    let tmp = TempDir::new().unwrap();
    let pkg = tmp.path().join("ChatGPT-x64.msix");
    build_test_msix(&pkg, APP_PACKAGE_NAME, "1.2026.300.0", "x64", APP_PUBLISHER, false, 128);
    let mut st = base_state();
    st.add_package_registers = false;
    let adapter = MockPlatform::new(st);
    let paths = PortablePaths::resolve_from(tmp.path(), tmp.path());

    let err = execute_install_with_min_size(&adapter, &paths, &fresh_install_request(pkg), 64, |_| {})
        .unwrap_err();
    assert!(matches!(err, AppError::DeploymentUnverified { .. }));
}

#[test]
fn preflight_requires_reboot_for_pending_service_or_servicing_state() {
    let tmp = TempDir::new().unwrap();
    let pkg = tmp.path().join("ChatGPT-x64.msix");
    build_test_msix(&pkg, APP_PACKAGE_NAME, "1.2026.300.0", "x64", APP_PUBLISHER, false, 128);
    let paths = PortablePaths::resolve_from(tmp.path(), tmp.path());

    let marked = {
        let mut st = base_state();
        st.service = ServiceStatus {
            exists: true,
            state: "MarkedForDelete".to_string(),
            query_code: 1072,
            orphan_registry_present: true,
        };
        st
    };
    let orphan = {
        let mut st = base_state();
        st.service.orphan_registry_present = true;
        st
    };
    let servicing = {
        let mut st = base_state();
        st.servicing = ServicingStatus {
            pending_reboot: true,
            reasons: vec!["ComponentBasedServicing\\RebootPending".to_string()],
        };
        st
    };

    for st in [marked, orphan, servicing] {
        let adapter = MockPlatform::new(st);
        let err = execute_install_with_min_size(
            &adapter,
            &paths,
            &fresh_install_request(pkg.clone()),
            64,
            |_| {},
        )
        .unwrap_err();
        assert!(matches!(err, AppError::PendingRebootRequired { .. }), "{err}");
        assert!(adapter.state.lock().unwrap().calls.is_empty(), "nothing may be deployed");
        assert!(err.to_structured(Language::ZhCn).hint.is_some());
    }
}

#[test]
fn sideloading_written_only_when_elevated_and_off() {
    let tmp = TempDir::new().unwrap();
    let pkg = tmp.path().join("ChatGPT-x64.msix");
    build_test_msix(&pkg, APP_PACKAGE_NAME, "1.2026.300.0", "x64", APP_PUBLISHER, false, 128);
    let paths = PortablePaths::resolve_from(tmp.path(), tmp.path());

    for (elevated, enabled, expect_write) in [(false, true, false), (true, true, false), (true, false, true)] {
        let mut st = base_state();
        st.is_elevated = elevated;
        st.sideloading_enabled = enabled;
        let adapter = MockPlatform::new(st);
        let res = execute_install_with_min_size(
            &adapter,
            &paths,
            &fresh_install_request(pkg.clone()),
            64,
            |_| {},
        )
        .unwrap();
        assert_eq!(res.installed_version, "1.2026.300.0");
        let wrote = adapter
            .state
            .lock()
            .unwrap()
            .calls
            .iter()
            .any(|c| c == "enable_sideloading");
        assert_eq!(wrote, expect_write, "elevated={elevated} enabled={enabled}");
    }
}

#[test]
fn structured_errors_extract_hresult_safely_and_scope_elevation_hresult() {
    assert_eq!(
        extract_hresult("部署失败 0x80073cf3：资源占用").as_deref(),
        Some("0x80073CF3")
    );
    // Multi-byte characters right after `0x` must not panic.
    assert_eq!(extract_hresult("错误 0x中文中文中文"), None);
    assert_eq!(extract_hresult("0x8007"), None);

    let generic = AppError::Other("AddPackage failed with 0x80073D02".to_string())
        .to_structured(Language::EnUs);
    assert_eq!(generic.hresult.as_deref(), Some("0x80073D02"));
    assert!(generic.hint.is_some());

    let uac_cancelled = AppError::ElevationRequired {
        reason: "UAC elevation was cancelled or failed".to_string(),
    }
    .to_structured(Language::ZhCn);
    assert_eq!(uac_cancelled.hresult, None);
    assert!(uac_cancelled.hint.is_some());
}

#[test]
fn manifest_service_elevation_error_carries_0x80073d28() {
    let tmp = TempDir::new().unwrap();
    let pkg = tmp.path().join("ChatGPT-x64.msix");
    build_test_msix(&pkg, APP_PACKAGE_NAME, "1.2026.300.0", "x64", APP_PUBLISHER, true, 128);
    let mut st = base_state();
    st.is_elevated = false;
    let adapter = MockPlatform::new(st);
    let paths = PortablePaths::resolve_from(tmp.path(), tmp.path());

    let err = execute_install_with_min_size(&adapter, &paths, &fresh_install_request(pkg), 64, |_| {})
        .unwrap_err();
    let s = err.to_structured(Language::EnUs);
    assert_eq!(s.code, "UAC_ELEVATION_REQUIRED");
    assert_eq!(s.hresult.as_deref(), Some("0x80073D28"));
}
