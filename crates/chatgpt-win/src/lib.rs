pub mod elevation;
pub mod protocol;

#[cfg(windows)]
pub mod native;

#[cfg(windows)]
pub fn attach_parent_console_if_needed() {
    use windows::Win32::System::Console::{AttachConsole, ATTACH_PARENT_PROCESS};
    unsafe {
        let _ = AttachConsole(ATTACH_PARENT_PROCESS);
    }
}

#[cfg(not(windows))]
pub fn attach_parent_console_if_needed() {}

#[cfg(windows)]
pub fn ensure_webview2_or_notify(lang: chatgpt_core::i18n::Language) -> bool {
    use windows::core::PCWSTR;
    use windows::Win32::System::Registry::{
        RegGetValueW, HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ,
    };
    use windows::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONWARNING, MB_OK};

    fn to_wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn has_pv(root: HKEY, subkey: &str) -> bool {
        let sub_w = to_wide(subkey);
        let val_w = to_wide("pv");
        let mut buf = [0u16; 128];
        let mut bytes = (buf.len() * 2) as u32;
        let st = unsafe {
            RegGetValueW(
                root,
                PCWSTR(sub_w.as_ptr()),
                PCWSTR(val_w.as_ptr()),
                RRF_RT_REG_SZ,
                None,
                Some(buf.as_mut_ptr() as *mut _),
                Some(&mut bytes),
            )
        };
        if st.0 != 0 || bytes <= 2 {
            return false;
        }
        let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        let pv = String::from_utf16_lossy(&buf[..end]);
        !pv.is_empty() && pv != "0.0.0.0"
    }

    const KEYS: &[(HKEY, &str)] = &[
        (
            HKEY_LOCAL_MACHINE,
            r"SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}",
        ),
        (
            HKEY_LOCAL_MACHINE,
            r"SOFTWARE\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}",
        ),
        (
            HKEY_CURRENT_USER,
            r"Software\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}",
        ),
    ];

    if KEYS.iter().any(|(root, key)| has_pv(*root, key)) {
        return true;
    }

    let (title, body) = match lang {
        chatgpt_core::i18n::Language::ZhCn => (
            "ChatGPT Offline — 缺少 WebView2 Runtime",
            "当前 Windows 系统未安装 Microsoft Edge WebView2 Runtime，无法启动图形界面。\n\n\
            1. 请在联网设备下载离线安装包：\nhttps://go.microsoft.com/fwlink/p/?LinkId=2124703\n\n\
            2. 或者直接通过命令行模式运行本便携程序（无需 WebView2）：\nChatGPT-Offline.exe install --help",
        ),
        chatgpt_core::i18n::Language::EnUs => (
            "ChatGPT Offline — WebView2 Runtime Required",
            "Microsoft Edge WebView2 Runtime was not detected on this Windows host.\n\n\
            1. Download the offline WebView2 Evergreen Standalone Installer:\nhttps://go.microsoft.com/fwlink/p/?LinkId=2124703\n\n\
            2. Or run this portable executable in headless CLI mode without WebView2:\nChatGPT-Offline.exe install --help",
        ),
    };
    let title_w = to_wide(title);
    let body_w = to_wide(body);
    unsafe {
        let _ = MessageBoxW(
            None,
            PCWSTR(body_w.as_ptr()),
            PCWSTR(title_w.as_ptr()),
            MB_OK | MB_ICONWARNING,
        );
    }
    false
}

#[cfg(not(windows))]
pub fn ensure_webview2_or_notify(_lang: chatgpt_core::i18n::Language) -> bool {
    true
}

#[cfg(not(windows))]
pub mod fallback {
    use chatgpt_core::error::AppError;
    use chatgpt_core::msix::SignatureInfo;
    use chatgpt_core::platform::{
        DriveInfo, HostStatus, InstalledPackage, PlatformAdapter, ProcessRecord, ServiceStatus,
    };
    use chatgpt_core::portable::PortablePaths;
    use chatgpt_core::downloader::AuthenticodeVerifier;
    use std::path::{Path, PathBuf};

    #[derive(Debug, Default)]
    pub struct NonWindowsStub;

    impl AuthenticodeVerifier for NonWindowsStub {
        fn verify_file(&self, _path: &Path) -> Result<SignatureInfo, AppError> {
            Err(AppError::Other(
                "Windows native backend is only available on Windows".to_string(),
            ))
        }
    }

    impl PlatformAdapter for NonWindowsStub {
        fn host_status(&self, _paths: &PortablePaths) -> Result<HostStatus, AppError> {
            Err(AppError::Other("Windows only".to_string()))
        }
        fn drive_info(&self, _drive_root: &str) -> Result<DriveInfo, AppError> {
            Err(AppError::Other("Windows only".to_string()))
        }
        fn enable_sideloading(&self) -> Result<(), AppError> {
            Err(AppError::Other("Windows only".to_string()))
        }
        fn find_installed_packages(&self) -> Result<Vec<InstalledPackage>, AppError> {
            Err(AppError::Other("Windows only".to_string()))
        }
        fn find_provisioned_packages(&self) -> Result<Vec<String>, AppError> {
            Err(AppError::Other("Windows only".to_string()))
        }
        fn add_package(
            &self,
            _msix_path: &Path,
            _target_drive_root: Option<&str>,
            _force_update_from_any_version: bool,
            _on_progress: &mut dyn FnMut(u8),
        ) -> Result<(), AppError> {
            Err(AppError::Other("Windows only".to_string()))
        }
        fn move_package_to_drive(
            &self,
            _full_name: &str,
            _drive_root: &str,
            _on_progress: &mut dyn FnMut(u8),
        ) -> Result<(), AppError> {
            Err(AppError::Other("Windows only".to_string()))
        }
        fn add_provisioned_package(
            &self,
            _msix_path: &Path,
            _license_path: Option<&Path>,
        ) -> Result<(), AppError> {
            Err(AppError::Other("Windows only".to_string()))
        }
        fn remove_provisioned_package(&self, _pkg_name: &str) -> Result<(), AppError> {
            Err(AppError::Other("Windows only".to_string()))
        }
        fn remove_package(&self, _full_name: &str) -> Result<(), AppError> {
            Err(AppError::Other("Windows only".to_string()))
        }
        fn query_service(&self, _service_name: &str) -> Result<ServiceStatus, AppError> {
            Err(AppError::Other("Windows only".to_string()))
        }
        fn stop_service(&self, _service_name: &str) -> Result<(), AppError> {
            Err(AppError::Other("Windows only".to_string()))
        }
        fn stop_and_delete_service(&self, _service_name: &str) -> Result<ServiceStatus, AppError> {
            Err(AppError::Other("Windows only".to_string()))
        }
        fn list_processes(&self) -> Result<Vec<ProcessRecord>, AppError> {
            Err(AppError::Other("Windows only".to_string()))
        }
        fn terminate_process(&self, _pid: u32) -> Result<(), AppError> {
            Err(AppError::Other("Windows only".to_string()))
        }
        fn clean_execution_aliases(&self, _family_name: &str) -> Result<(), AppError> {
            Err(AppError::Other("Windows only".to_string()))
        }
        fn remove_dir_if_exists(&self, _path: &Path) -> Result<bool, AppError> {
            Err(AppError::Other("Windows only".to_string()))
        }
        fn user_data_dir(&self) -> Option<PathBuf> {
            None
        }
        fn cli_config_dir(&self) -> Option<PathBuf> {
            None
        }
    }
}
