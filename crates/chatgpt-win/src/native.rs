use chatgpt_core::constants::{APP_FAMILY_NAME, APP_PACKAGE_NAME, APP_PUBLISHER, APP_SERVICE_NAME};
use chatgpt_core::downloader::AuthenticodeVerifier;
use chatgpt_core::error::AppError;
use chatgpt_core::msix::SignatureInfo;
use chatgpt_core::platform::{
    DriveInfo, HostStatus, InstalledPackage, PlatformAdapter, ProcessRecord, ServiceStatus,
    ServicingStatus,
};
use chatgpt_core::portable::PortablePaths;
use std::ffi::c_void;
use std::fs;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::thread;
use std::time::{Duration, Instant};
use windows::core::{w, HSTRING, PCWSTR, PWSTR};
use windows::ApplicationModel::Package;
use windows::Foundation::{AsyncOperationProgressHandler, IAsyncOperationWithProgress, Uri};
use windows::Management::Deployment::{
    AddPackageOptions, DeploymentOptions, DeploymentProgress, DeploymentResult, PackageInstallState,
    PackageManager, PackageVolume, RemovalOptions,
};
use windows::Win32::Foundation::{
    CloseHandle, GetLastError, LocalFree, ERROR_SERVICE_DOES_NOT_EXIST, HANDLE, HLOCAL, HWND,
    MAX_PATH, WIN32_ERROR,
};
use windows::Win32::Security::Authorization::ConvertSidToStringSidW;
use windows::Win32::Security::Cryptography::{
    CertCloseStore, CertFindCertificateInStore, CertFreeCertificateContext, CertNameToStrW,
    CryptMsgClose, CryptMsgGetParam, CryptQueryObject, CERT_FIND_SUBJECT_CERT, CERT_INFO,
    CERT_QUERY_CONTENT_FLAG_PKCS7_SIGNED_EMBED, CERT_QUERY_FORMAT_FLAG_BINARY,
    CERT_QUERY_OBJECT_FILE, CERT_X500_NAME_STR, CMSG_SIGNER_INFO, CMSG_SIGNER_INFO_PARAM,
    HCERTSTORE, PKCS_7_ASN_ENCODING, X509_ASN_ENCODING,
};
use windows::Win32::Security::WinTrust::{
    WinVerifyTrust, WINTRUST_ACTION_GENERIC_VERIFY_V2, WINTRUST_DATA, WINTRUST_DATA_0,
    WINTRUST_FILE_INFO, WTD_CHOICE_FILE, WTD_REVOKE_NONE, WTD_STATEACTION_CLOSE,
    WTD_STATEACTION_VERIFY, WTD_UI_NONE,
};
use windows::Win32::Security::{
    GetTokenInformation, TokenElevation, TokenUser, TOKEN_ELEVATION, TOKEN_QUERY, TOKEN_USER,
};
use windows::Win32::Storage::FileSystem::{
    GetDiskFreeSpaceExW, GetDriveTypeW, GetLogicalDriveStringsW, GetVolumeInformationW,
};
use windows::Win32::System::Com::{CoInitializeEx, COINIT_MULTITHREADED};
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
};
use windows::Win32::System::Registry::{
    RegCloseKey, RegCreateKeyExW, RegEnumKeyExW, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW,
    HKEY, HKEY_LOCAL_MACHINE, KEY_READ, KEY_SET_VALUE, REG_DWORD, REG_OPTION_NON_VOLATILE,
    REG_SZ, REG_VALUE_TYPE,
};
use windows::Win32::System::Services::{
    CloseServiceHandle, ControlService, DeleteService, OpenSCManagerW, OpenServiceW,
    QueryServiceStatusEx, SC_MANAGER_CONNECT, SC_STATUS_PROCESS_INFO, SERVICE_CONTROL_STOP,
    SERVICE_QUERY_STATUS, SERVICE_STATUS, SERVICE_STATUS_PROCESS, SERVICE_STOP,
    SERVICE_STOPPED,
};
use windows::Win32::System::SystemInformation::{
    GetNativeSystemInfo, PROCESSOR_ARCHITECTURE_AMD64, PROCESSOR_ARCHITECTURE_ARM64, SYSTEM_INFO,
};
use windows::Win32::System::Threading::{
    GetCurrentProcess, OpenProcess, OpenProcessToken, QueryFullProcessImageNameW, TerminateProcess,
    CREATE_NO_WINDOW, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_TERMINATE,
};

const DELETE_ACCESS: u32 = 0x0001_0000;
const DRIVE_FIXED: u32 = 3;

#[derive(Debug, Default, Clone, Copy)]
pub struct WindowsPlatform;

struct ComGuard;
impl ComGuard {
    fn init() -> Self {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        }
        Self
    }
}

fn to_wide_null(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn wide_buf_to_string(buf: &[u16]) -> String {
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..end])
}

pub fn query_current_process_identity() -> Result<(bool, String), AppError> {
    unsafe {
        let mut token = HANDLE::default();
        OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token)
            .map_err(|e| AppError::Other(format!("OpenProcessToken failed: {e}")))?;
        let _token_guard = HandleGuard(token);

        let mut elevation = TOKEN_ELEVATION::default();
        let mut ret_len = 0u32;
        GetTokenInformation(
            token,
            TokenElevation,
            Some(&mut elevation as *mut _ as *mut c_void),
            std::mem::size_of::<TOKEN_ELEVATION>() as u32,
            &mut ret_len,
        )
        .map_err(|e| AppError::Other(format!("GetTokenInformation(Elevation) failed: {e}")))?;

        let mut user_len = 0u32;
        let _ = GetTokenInformation(token, TokenUser, None, 0, &mut user_len);
        let mut buf = vec![0u8; user_len as usize];
        GetTokenInformation(
            token,
            TokenUser,
            Some(buf.as_mut_ptr() as *mut c_void),
            user_len,
            &mut user_len,
        )
        .map_err(|e| AppError::Other(format!("GetTokenInformation(TokenUser) failed: {e}")))?;

        let token_user = &*(buf.as_ptr() as *const TOKEN_USER);
        let mut sid_pwstr = PWSTR::null();
        ConvertSidToStringSidW(token_user.User.Sid, &mut sid_pwstr)
            .map_err(|e| AppError::Other(format!("ConvertSidToStringSidW failed: {e}")))?;
        let sid_str = sid_pwstr.to_string().unwrap_or_default();
        let _ = LocalFree(HLOCAL(sid_pwstr.0 as *mut c_void));

        Ok((elevation.TokenIsElevated != 0, sid_str))
    }
}

struct HandleGuard(HANDLE);
impl Drop for HandleGuard {
    fn drop(&mut self) {
        if !self.0.is_invalid() {
            unsafe {
                let _ = CloseHandle(self.0);
            }
        }
    }
}

fn read_os_build_and_caption() -> (u32, String) {
    unsafe {
        let mut hkey = HKEY::default();
        let subkey = w!("SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion");
        if RegOpenKeyExW(HKEY_LOCAL_MACHINE, subkey, 0, KEY_READ, &mut hkey).is_err() {
            return (0, "Windows".to_string());
        }
        let build_str = read_reg_sz(hkey, w!("CurrentBuildNumber")).unwrap_or_default();
        let product = read_reg_sz(hkey, w!("ProductName")).unwrap_or_else(|| "Windows".to_string());
        let _ = RegCloseKey(hkey);
        let build = build_str.trim().parse::<u32>().unwrap_or(0);
        (build, product)
    }
}

unsafe fn read_reg_sz(hkey: HKEY, name: PCWSTR) -> Option<String> {
    let mut ty = REG_VALUE_TYPE::default();
    let mut bytes = 0u32;
    if RegQueryValueExW(hkey, name, None, Some(&mut ty), None, Some(&mut bytes)).is_err()
        || ty != REG_SZ
        || bytes == 0
    {
        return None;
    }
    let mut buf = vec![0u16; (bytes as usize).div_ceil(2)];
    if RegQueryValueExW(
        hkey,
        name,
        None,
        Some(&mut ty),
        Some(buf.as_mut_ptr() as *mut u8),
        Some(&mut bytes),
    )
    .is_err()
    {
        return None;
    }
    Some(wide_buf_to_string(&buf))
}

fn read_sideloading_enabled() -> bool {
    unsafe {
        let mut hkey = HKEY::default();
        let subkey = w!("SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\AppModelUnlock");
        if RegOpenKeyExW(HKEY_LOCAL_MACHINE, subkey, 0, KEY_READ, &mut hkey).is_err() {
            return false;
        }
        let mut ty = REG_VALUE_TYPE::default();
        let mut val = 0u32;
        let mut size = std::mem::size_of::<u32>() as u32;
        let ok = RegQueryValueExW(
            hkey,
            w!("AllowAllTrustedApps"),
            None,
            Some(&mut ty),
            Some(&mut val as *mut u32 as *mut u8),
            Some(&mut size),
        )
        .is_ok()
            && ty == REG_DWORD
            && val == 1;
        let _ = RegCloseKey(hkey);
        ok
    }
}

fn reg_key_exists(subkey: &str) -> bool {
    let subkey_w = to_wide_null(subkey);
    unsafe {
        let mut hkey = HKEY::default();
        if RegOpenKeyExW(HKEY_LOCAL_MACHINE, PCWSTR(subkey_w.as_ptr()), 0, KEY_READ, &mut hkey).is_ok() {
            let _ = RegCloseKey(hkey);
            true
        } else {
            false
        }
    }
}

/// Detects blocking Windows Servicing reboot locks. Routine `PendingFileRenameOperations`
/// entries are present on most machines and are intentionally ignored.
fn detect_servicing_status() -> ServicingStatus {
    const KEYS: &[(&str, &str)] = &[
        (
            r"SOFTWARE\Microsoft\Windows\CurrentVersion\Component Based Servicing\RebootPending",
            r"ComponentBasedServicing\RebootPending",
        ),
        (
            r"SOFTWARE\Microsoft\Windows\CurrentVersion\WindowsUpdate\Auto Update\RebootRequired",
            r"WindowsUpdate\RebootRequired",
        ),
    ];
    let reasons: Vec<String> = KEYS
        .iter()
        .filter(|(key, _)| reg_key_exists(key))
        .map(|(_, label)| (*label).to_string())
        .collect();
    ServicingStatus {
        pending_reboot: !reasons.is_empty(),
        reasons,
    }
}

fn service_registry_exists(service_name: &str) -> bool {
    reg_key_exists(&format!(r"SYSTEM\CurrentControlSet\Services\{service_name}"))
}

fn native_arch() -> String {
    unsafe {
        let mut si = SYSTEM_INFO::default();
        GetNativeSystemInfo(&mut si);
        let arch = si.Anonymous.Anonymous.wProcessorArchitecture;
        if arch == PROCESSOR_ARCHITECTURE_AMD64 {
            "x64".to_string()
        } else if arch == PROCESSOR_ARCHITECTURE_ARM64 {
            "arm64".to_string()
        } else {
            "unknown".to_string()
        }
    }
}

fn query_drive_info_native(drive_root: &str) -> Result<DriveInfo, AppError> {
    let root_w = to_wide_null(drive_root);
    let drive_type = unsafe { GetDriveTypeW(PCWSTR(root_w.as_ptr())) };
    let is_fixed = drive_type == DRIVE_FIXED;

    let mut vol_name = [0u16; MAX_PATH as usize + 1];
    let mut fs_name = [0u16; MAX_PATH as usize + 1];
    unsafe {
        GetVolumeInformationW(
            PCWSTR(root_w.as_ptr()),
            Some(&mut vol_name),
            None,
            None,
            None,
            Some(&mut fs_name),
        )
        .map_err(|e| AppError::InvalidDrive {
            drive: drive_root.to_string(),
            reason: e.to_string(),
        })?;
    }

    let mut free_avail = 0u64;
    let mut total = 0u64;
    unsafe {
        GetDiskFreeSpaceExW(
            PCWSTR(root_w.as_ptr()),
            Some(&mut free_avail),
            Some(&mut total),
            None,
        )
        .map_err(|e| AppError::InvalidDrive {
            drive: drive_root.to_string(),
            reason: e.to_string(),
        })?;
    }

    Ok(DriveInfo {
        letter: drive_root.chars().next().unwrap_or('C').to_ascii_uppercase().to_string(),
        root: drive_root.to_string(),
        volume_name: wide_buf_to_string(&vol_name),
        file_system: wide_buf_to_string(&fs_name),
        is_fixed,
        free_bytes: free_avail,
        total_bytes: total,
    })
}

fn list_all_drives() -> Vec<DriveInfo> {
    let mut buf = [0u16; 512];
    let len = unsafe { GetLogicalDriveStringsW(Some(&mut buf)) } as usize;
    if len == 0 || len >= buf.len() {
        return Vec::new();
    }
    let mut out = Vec::new();
    let mut start = 0usize;
    while start < len {
        if let Some(rel_end) = buf[start..len].iter().position(|&c| c == 0) {
            if rel_end == 0 {
                break;
            }
            let root = String::from_utf16_lossy(&buf[start..start + rel_end]);
            if let Ok(info) = query_drive_info_native(&root) {
                if info.is_fixed {
                    out.push(info);
                }
            }
            start += rel_end + 1;
        } else {
            break;
        }
    }
    out
}

fn package_to_installed(pkg: &Package) -> Option<InstalledPackage> {
    let id = pkg.Id().ok()?;
    let name = id.Name().ok()?.to_string_lossy();
    let family_name = id.FamilyName().ok()?.to_string_lossy();
    let full_name = id.FullName().ok()?.to_string_lossy();
    let publisher = id.Publisher().ok()?.to_string_lossy();
    let v = id.Version().ok()?;
    let version = format!("{}.{}.{}.{}", v.Major, v.Minor, v.Build, v.Revision);
    let install_location = pkg.InstalledPath().ok().map(|p| p.to_string_lossy());
    let status_ok = pkg.Status().and_then(|s| s.VerifyIsOK()).unwrap_or(true);
    Some(InstalledPackage {
        name,
        family_name,
        full_name,
        version,
        publisher,
        install_location,
        status_ok,
    })
}

fn extract_deployment_error(res: &Result<DeploymentResult, windows::core::Error>, op_name: &str) -> AppError {
    match res {
        Ok(dr) => {
            let hr = dr
                .ExtendedErrorCode()
                .map(|h| format!("0x{:08X}", h.0 as u32))
                .unwrap_or_else(|_| "0x80004005".to_string());
            let txt = dr
                .ErrorText()
                .map(|s| s.to_string_lossy())
                .unwrap_or_else(|_| format!("{op_name} failed"));
            AppError::AppxDeploymentError {
                hresult: hr,
                raw: txt,
            }
        }
        Err(e) => {
            let hr = format!("0x{:08X}", e.code().0 as u32);
            AppError::AppxDeploymentError {
                hresult: hr,
                raw: e.message(),
            }
        }
    }
}

fn wait_deployment_with_progress<F>(
    op: IAsyncOperationWithProgress<DeploymentResult, DeploymentProgress>,
    op_name: &str,
    mut on_progress: F,
) -> Result<(), AppError>
where
    F: FnMut(u8),
{
    let last_pct = std::sync::Arc::new(std::sync::atomic::AtomicU8::new(0));
    let pct_clone = last_pct.clone();
    let handler = AsyncOperationProgressHandler::new(move |_op, prog: &DeploymentProgress| {
        pct_clone.store(prog.percentage.min(100) as u8, std::sync::atomic::Ordering::Relaxed);
        Ok(())
    });
    let _ = op.SetProgress(&handler);
    while op.Status().map(|s| s.0) == Ok(0) {
        let p = last_pct.load(std::sync::atomic::Ordering::Relaxed);
        on_progress(p);
        thread::sleep(Duration::from_millis(120));
    }
    match op.GetResults() {
        Ok(dr) => {
            let is_ok = dr
                .ExtendedErrorCode()
                .map(|h| h.0 == 0)
                .unwrap_or(true);
            if is_ok {
                on_progress(100);
                Ok(())
            } else {
                Err(extract_deployment_error(&Ok(dr), op_name))
            }
        }
        Err(e) => Err(extract_deployment_error(&Err(e), op_name)),
    }
}

fn find_or_add_volume(pm: &PackageManager, drive_root: &str) -> Result<PackageVolume, AppError> {
    let want_prefix = drive_root.to_ascii_uppercase();
    if let Ok(vols) = pm.FindPackageVolumes() {
        for vol in vols {
            if let Ok(path) = vol.PackageStorePath() {
                if path.to_string_lossy().to_ascii_uppercase().starts_with(&want_prefix) {
                    return Ok(vol);
                }
            }
        }
    }
    // AddPackageVolumeAsync rejects a trailing backslash ("D:\"), so pass "D:".
    let store_path = HSTRING::from(drive_root.trim_end_matches(['\\', '/']));
    let op = pm
        .AddPackageVolumeAsync(&store_path)
        .map_err(|e| AppError::InvalidDrive {
            drive: drive_root.to_string(),
            reason: e.message(),
        })?;
    op.get().map_err(|e| AppError::InvalidDrive {
        drive: drive_root.to_string(),
        reason: e.message(),
    })
}

fn path_to_file_uri(path: &Path) -> Result<String, AppError> {
    let abs = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let mut s = abs.to_string_lossy().replace('\\', "/");
    if let Some(stripped) = s.strip_prefix("//?/") {
        s = stripped.to_string();
    }
    if s.starts_with('/') {
        Ok(format!("file://{s}"))
    } else {
        Ok(format!("file:///{s}"))
    }
}

fn extract_signer_subject(path_wide: &[u16]) -> Option<String> {
    unsafe {
        let mut hstore = HCERTSTORE::default();
        let mut hmsg: *mut c_void = std::ptr::null_mut();
        let ok = CryptQueryObject(
            CERT_QUERY_OBJECT_FILE,
            path_wide.as_ptr() as *const c_void,
            CERT_QUERY_CONTENT_FLAG_PKCS7_SIGNED_EMBED,
            CERT_QUERY_FORMAT_FLAG_BINARY,
            0,
            None,
            None,
            None,
            Some(&mut hstore),
            Some(&mut hmsg),
            None,
        );
        if ok.is_err() || hmsg.is_null() {
            if !hstore.0.is_null() {
                let _ = CertCloseStore(hstore, 0);
            }
            return None;
        }

        let mut signer_bytes = 0u32;
        let _ = CryptMsgGetParam(
            hmsg as *const c_void,
            CMSG_SIGNER_INFO_PARAM,
            0,
            None,
            &mut signer_bytes,
        );
        if signer_bytes == 0 {
            let _ = CryptMsgClose(Some(hmsg as *const c_void));
            let _ = CertCloseStore(hstore, 0);
            return None;
        }
        let mut signer_buf = vec![0u8; signer_bytes as usize];
        if CryptMsgGetParam(
            hmsg as *const c_void,
            CMSG_SIGNER_INFO_PARAM,
            0,
            Some(signer_buf.as_mut_ptr() as *mut c_void),
            &mut signer_bytes,
        )
        .is_err()
        {
            let _ = CryptMsgClose(Some(hmsg as *const c_void));
            let _ = CertCloseStore(hstore, 0);
            return None;
        }

        let signer_info = &*(signer_buf.as_ptr() as *const CMSG_SIGNER_INFO);
        let cert_info = CERT_INFO {
            Issuer: signer_info.Issuer,
            SerialNumber: signer_info.SerialNumber,
            ..Default::default()
        };
        let cert_ctx = CertFindCertificateInStore(
            hstore,
            X509_ASN_ENCODING | PKCS_7_ASN_ENCODING,
            0,
            CERT_FIND_SUBJECT_CERT,
            Some(&cert_info as *const CERT_INFO as *const c_void),
            None,
        );

        let subject = if !cert_ctx.is_null() {
            let mut subj_buf = [0u16; 512];
            let written = CertNameToStrW(
                X509_ASN_ENCODING,
                &(*(*cert_ctx).pCertInfo).Subject,
                CERT_X500_NAME_STR,
                Some(&mut subj_buf),
            );
            let _ = CertFreeCertificateContext(Some(cert_ctx));
            if written > 1 {
                Some(wide_buf_to_string(&subj_buf))
            } else {
                None
            }
        } else {
            None
        };

        let _ = CryptMsgClose(Some(hmsg as *const c_void));
        let _ = CertCloseStore(hstore, 0);
        subject
    }
}

impl AuthenticodeVerifier for WindowsPlatform {
    fn verify_file(&self, path: &Path) -> Result<SignatureInfo, AppError> {
        let abs = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
        let path_str = abs.to_string_lossy();
        let clean = path_str.strip_prefix("\\\\?\\").unwrap_or(&path_str);
        let wide_path = to_wide_null(clean);

        unsafe {
            let mut file_info = WINTRUST_FILE_INFO {
                cbStruct: std::mem::size_of::<WINTRUST_FILE_INFO>() as u32,
                pcwszFilePath: PCWSTR(wide_path.as_ptr()),
                hFile: HANDLE::default(),
                pgKnownSubject: std::ptr::null_mut(),
            };
            let mut wvt_data = WINTRUST_DATA {
                cbStruct: std::mem::size_of::<WINTRUST_DATA>() as u32,
                dwUIChoice: WTD_UI_NONE,
                fdwRevocationChecks: WTD_REVOKE_NONE,
                dwUnionChoice: WTD_CHOICE_FILE,
                Anonymous: WINTRUST_DATA_0 {
                    pFile: &mut file_info,
                },
                dwStateAction: WTD_STATEACTION_VERIFY,
                ..Default::default()
            };
            let mut action = WINTRUST_ACTION_GENERIC_VERIFY_V2;
            let status = WinVerifyTrust(
                HWND::default(),
                &mut action,
                &mut wvt_data as *mut _ as *mut c_void,
            );
            wvt_data.dwStateAction = WTD_STATEACTION_CLOSE;
            let _ = WinVerifyTrust(
                HWND::default(),
                &mut action,
                &mut wvt_data as *mut _ as *mut c_void,
            );

            let signer_subject = extract_signer_subject(&wide_path);
            if status == 0 {
                Ok(SignatureInfo {
                    valid: true,
                    status: "Valid".to_string(),
                    signer_subject,
                    reason: None,
                })
            } else {
                Ok(SignatureInfo {
                    valid: false,
                    status: format!("0x{:08X}", status as u32),
                    signer_subject,
                    reason: Some(format!("WinVerifyTrust failed with status 0x{:08X}", status as u32)),
                })
            }
        }
    }
}

impl PlatformAdapter for WindowsPlatform {
    fn host_status(&self, paths: &PortablePaths) -> Result<HostStatus, AppError> {
        let (os_build, os_caption) = read_os_build_and_caption();
        let (is_elevated, current_user_sid) = query_current_process_identity()?;
        let installed_packages = self.find_installed_packages()?;
        let provisioned_present = !self.find_provisioned_packages()?.is_empty();
        let service_status = self.query_service(APP_SERVICE_NAME)?;
        Ok(HostStatus {
            os_build,
            os_caption,
            arch: native_arch(),
            is_elevated,
            current_user_sid,
            sideloading_enabled: read_sideloading_enabled(),
            installed_packages,
            provisioned_present,
            service_status,
            servicing_status: detect_servicing_status(),
            drives: list_all_drives(),
            portable_paths: paths.clone(),
        })
    }

    fn drive_info(&self, drive_root: &str) -> Result<DriveInfo, AppError> {
        query_drive_info_native(drive_root)
    }

    fn enable_sideloading(&self) -> Result<(), AppError> {
        if read_sideloading_enabled() {
            return Ok(());
        }
        unsafe {
            let mut hkey = HKEY::default();
            let subkey = w!("SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\AppModelUnlock");
            RegCreateKeyExW(
                HKEY_LOCAL_MACHINE,
                subkey,
                0,
                None,
                REG_OPTION_NON_VOLATILE,
                KEY_SET_VALUE | KEY_READ,
                None,
                &mut hkey,
                None,
            )
            .ok()
            .map_err(|e| AppError::ElevationRequired {
                reason: format!("Cannot open AppModelUnlock registry key: {e}"),
            })?;
            let val: u32 = 1;
            let res = RegSetValueExW(
                hkey,
                w!("AllowAllTrustedApps"),
                0,
                REG_DWORD,
                Some(&val.to_ne_bytes()),
            )
            .ok();
            let _ = RegCloseKey(hkey);
            res.map_err(|e| AppError::ElevationRequired {
                reason: format!("Cannot write AllowAllTrustedApps: {e}"),
            })
        }
    }

    fn find_installed_packages(&self) -> Result<Vec<InstalledPackage>, AppError> {
        let _com = ComGuard::init();
        let pm = PackageManager::new()
            .map_err(|e| AppError::Other(format!("PackageManager::new failed: {}", e.message())))?;
        fn push_unique(results: &mut Vec<InstalledPackage>, item: InstalledPackage) {
            if !results
                .iter()
                .any(|existing| existing.full_name == item.full_name)
            {
                results.push(item);
            }
        }
        let mut results = Vec::new();

        let current_user = HSTRING::new();
        if let Ok(pkgs) = pm.FindPackagesByUserSecurityIdPackageFamilyName(
            &current_user,
            &HSTRING::from(APP_FAMILY_NAME),
        ) {
            for p in pkgs {
                if let Some(item) = package_to_installed(&p) {
                    push_unique(&mut results, item);
                }
            }
        }
        if results.is_empty() {
            if let Ok(pkgs) = pm.FindPackagesByUserSecurityIdNamePublisher(
                &current_user,
                &HSTRING::from(APP_PACKAGE_NAME),
                &HSTRING::from(APP_PUBLISHER),
            ) {
                for p in pkgs {
                    if let Some(item) = package_to_installed(&p) {
                        push_unique(&mut results, item);
                    }
                }
            }
        }

        if results.is_empty() && matches!(query_current_process_identity(), Ok((true, _))) {
            let has_installed_user = |full_name: &windows::core::HSTRING| -> bool {
                let Ok(users) = pm.FindUsers(full_name) else {
                    return true;
                };
                users
                    .into_iter()
                    .any(|u| u.InstallState() == Ok(PackageInstallState::Installed))
            };
            if let Ok(pkgs) = pm.FindPackagesByPackageFamilyName(&HSTRING::from(APP_FAMILY_NAME)) {
                for p in pkgs {
                    let is_installed = p
                        .Id()
                        .and_then(|id| id.FullName())
                        .map(|fnm| has_installed_user(&fnm))
                        .unwrap_or(false);
                    if is_installed {
                        if let Some(item) = package_to_installed(&p) {
                            push_unique(&mut results, item);
                        }
                    }
                }
            }
            if results.is_empty() {
                if let Ok(pkgs) = pm.FindPackagesByNamePublisher(
                    &HSTRING::from(APP_PACKAGE_NAME),
                    &HSTRING::from(APP_PUBLISHER),
                ) {
                    for p in pkgs {
                        let is_installed = p
                            .Id()
                            .and_then(|id| id.FullName())
                            .map(|fnm| has_installed_user(&fnm))
                            .unwrap_or(false);
                        if is_installed {
                            if let Some(item) = package_to_installed(&p) {
                                push_unique(&mut results, item);
                            }
                        }
                    }
                }
            }
        }
        Ok(results)
    }

    fn find_provisioned_packages(&self) -> Result<Vec<String>, AppError> {
        let _com = ComGuard::init();
        let pm = PackageManager::new()
            .map_err(|e| AppError::Other(format!("PackageManager::new failed: {}", e.message())))?;
        let mut names = Vec::new();
        if let Ok(pkgs) = pm.FindProvisionedPackages() {
            for p in pkgs {
                if let Ok(id) = p.Id() {
                    if let (Ok(name), Ok(pub_name)) = (id.Name(), id.Publisher()) {
                        let name_s = name.to_string_lossy();
                        let pub_s = pub_name.to_string_lossy();
                        if name_s == APP_PACKAGE_NAME && pub_s == APP_PUBLISHER {
                            names.push(name_s);
                        }
                    }
                }
            }
            return Ok(names);
        }

        // Non-elevated callers receive 0x80070005 from FindProvisionedPackages; fall back to read-only registry.
        unsafe {
            let mut hkey = HKEY::default();
            let subkey = w!(r"SOFTWARE\Microsoft\Windows\CurrentVersion\Appx\AppxAllUserStore\Applications");
            if RegOpenKeyExW(HKEY_LOCAL_MACHINE, subkey, 0, KEY_READ, &mut hkey).is_ok() {
                let mut idx = 0u32;
                loop {
                    let mut name_buf = [0u16; 256];
                    let mut name_len = name_buf.len() as u32;
                    let err = RegEnumKeyExW(
                        hkey,
                        idx,
                        PWSTR(name_buf.as_mut_ptr()),
                        &mut name_len,
                        None,
                        PWSTR::null(),
                        None,
                        None,
                    );
                    if err.is_err() {
                        break;
                    }
                    let key_name = String::from_utf16_lossy(&name_buf[..name_len as usize]);
                    if key_name.eq_ignore_ascii_case(APP_PACKAGE_NAME)
                        || key_name.starts_with(&format!("{APP_PACKAGE_NAME}_"))
                    {
                        names.push(key_name);
                    }
                    idx += 1;
                }
                let _ = RegCloseKey(hkey);
            }
        }
        Ok(names)
    }

    fn add_package(
        &self,
        msix_path: &Path,
        target_drive_root: Option<&str>,
        force_update: bool,
        on_progress: &mut dyn FnMut(u8),
    ) -> Result<(), AppError> {
        let _com = ComGuard::init();
        let pm = PackageManager::new()
            .map_err(|e| AppError::Other(format!("PackageManager::new failed: {}", e.message())))?;
        let uri_str = path_to_file_uri(msix_path)?;
        let uri = Uri::CreateUri(&HSTRING::from(uri_str))
            .map_err(|e| AppError::Other(format!("Invalid MSIX URI: {}", e.message())))?;
        let opts = AddPackageOptions::new()
            .map_err(|e| AppError::Other(format!("AddPackageOptions::new failed: {}", e.message())))?;
        let _ = opts.SetForceAppShutdown(true);
        if force_update {
            opts.SetForceUpdateFromAnyVersion(true)
                .map_err(|e| AppError::DowngradeUnsupported {
                    reason: format!("SetForceUpdateFromAnyVersion failed: {}", e.message()),
                })?;
        }
        if let Some(root) = target_drive_root {
            let vol = find_or_add_volume(&pm, root)?;
            opts.SetTargetVolume(&vol).map_err(|e| AppError::InvalidDrive {
                drive: root.to_string(),
                reason: e.message(),
            })?;
        }
        let op = pm
            .AddPackageByUriAsync(&uri, &opts)
            .map_err(|e| extract_deployment_error(&Err(e), "AddPackageByUriAsync"))?;
        wait_deployment_with_progress(op, "AddPackageByUriAsync", on_progress)
    }

    fn move_package_to_drive(
        &self,
        full_name: &str,
        drive_root: &str,
        on_progress: &mut dyn FnMut(u8),
    ) -> Result<(), AppError> {
        let _com = ComGuard::init();
        let pm = PackageManager::new()
            .map_err(|e| AppError::Other(format!("PackageManager::new failed: {}", e.message())))?;
        let vol = find_or_add_volume(&pm, drive_root)?;
        let op = pm
            .MovePackageToVolumeAsync(
                &HSTRING::from(full_name),
                DeploymentOptions::ForceApplicationShutdown,
                &vol,
            )
            .map_err(|e| extract_deployment_error(&Err(e), "MovePackageToVolumeAsync"))?;
        wait_deployment_with_progress(op, "MovePackageToVolumeAsync", on_progress)
    }

    fn add_provisioned_package(
        &self,
        msix_path: &Path,
        license_path: Option<&Path>,
    ) -> Result<(), AppError> {
        if let Some(lic) = license_path {
            let sys_root = std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".to_string());
            let dism = PathBuf::from(sys_root).join("System32").join("dism.exe");
            let out = Command::new(dism)
                .creation_flags(CREATE_NO_WINDOW.0)
                .arg("/Online")
                .arg("/Add-ProvisionedAppxPackage")
                .arg(format!("/PackagePath:{}", msix_path.display()))
                .arg(format!("/LicensePath:{}", lic.display()))
                .arg("/Quiet")
                .arg("/NoRestart")
                .output()?;
            if !out.status.success() {
                let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
                let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
                return Err(AppError::Other(format!(
                    "dism.exe provisioning failed (exit {:?}): {stderr} {stdout}",
                    out.status.code()
                )));
            }
            return Ok(());
        }

        let _com = ComGuard::init();
        let pm = PackageManager::new()
            .map_err(|e| AppError::Other(format!("PackageManager::new failed: {}", e.message())))?;
        let op = pm
            .ProvisionPackageForAllUsersAsync(&HSTRING::from(APP_FAMILY_NAME))
            .map_err(|e| extract_deployment_error(&Err(e), "ProvisionPackageForAllUsersAsync"))?;
        wait_deployment_with_progress(op, "ProvisionPackageForAllUsersAsync", |_| {})
    }

    fn remove_provisioned_package(&self, _pkg_name: &str) -> Result<(), AppError> {
        let _com = ComGuard::init();
        let pm = PackageManager::new()
            .map_err(|e| AppError::Other(format!("PackageManager::new failed: {}", e.message())))?;
        let op = pm
            .DeprovisionPackageForAllUsersAsync(&HSTRING::from(APP_FAMILY_NAME))
            .map_err(|e| extract_deployment_error(&Err(e), "DeprovisionPackageForAllUsersAsync"))?;
        wait_deployment_with_progress(op, "DeprovisionPackageForAllUsersAsync", |_| {})
    }

    fn remove_package(&self, full_name: &str) -> Result<(), AppError> {
        let _com = ComGuard::init();
        let pm = PackageManager::new()
            .map_err(|e| AppError::Other(format!("PackageManager::new failed: {}", e.message())))?;
        let full_h = HSTRING::from(full_name);
        let is_elevated = matches!(query_current_process_identity(), Ok((true, _)));
        let op = if is_elevated {
            pm.RemovePackageWithOptionsAsync(&full_h, RemovalOptions::RemoveForAllUsers)
                .or_else(|_| pm.RemovePackageAsync(&full_h))
        } else {
            pm.RemovePackageAsync(&full_h)
        }
        .map_err(|e| extract_deployment_error(&Err(e), "RemovePackageAsync"))?;
        wait_deployment_with_progress(op, "RemovePackageAsync", |_| {})
    }

    fn query_service(&self, service_name: &str) -> Result<ServiceStatus, AppError> {
        let name_w = to_wide_null(service_name);
        let orphan_registry_present = service_registry_exists(service_name);
        unsafe {
            let scm = OpenSCManagerW(None, None, SC_MANAGER_CONNECT)
                .map_err(|e| AppError::Other(format!("OpenSCManagerW failed: {e}")))?;
            let svc_res = OpenServiceW(scm, PCWSTR(name_w.as_ptr()), SERVICE_QUERY_STATUS);
            match svc_res {
                Err(e) => {
                    let code = WIN32_ERROR::from_error(&e).map(|w| w.0).unwrap_or(e.code().0 as u32);
                    let _ = CloseServiceHandle(scm);
                    if code == ERROR_SERVICE_DOES_NOT_EXIST.0 {
                        Ok(ServiceStatus {
                            exists: false,
                            state: "NotFound".to_string(),
                            query_code: 1060,
                            orphan_registry_present,
                        })
                    } else {
                        Ok(ServiceStatus {
                            exists: true,
                            state: format!("QueryError({code})"),
                            query_code: code,
                            orphan_registry_present,
                        })
                    }
                }
                Ok(svc) => {
                    let mut ssp = SERVICE_STATUS_PROCESS::default();
                    let mut needed = 0u32;
                    let buf = std::slice::from_raw_parts_mut(
                        &mut ssp as *mut _ as *mut u8,
                        std::mem::size_of::<SERVICE_STATUS_PROCESS>(),
                    );
                    let q_ok = QueryServiceStatusEx(svc, SC_STATUS_PROCESS_INFO, Some(buf), &mut needed);
                    let _ = CloseServiceHandle(svc);
                    let _ = CloseServiceHandle(scm);
                    if q_ok.is_err() {
                        return Ok(ServiceStatus {
                            exists: true,
                            state: "Unknown".to_string(),
                            query_code: GetLastError().0,
                            orphan_registry_present,
                        });
                    }
                    let state_str = match ssp.dwCurrentState.0 {
                        1 => "Stopped",
                        2 => "StartPending",
                        3 => "StopPending",
                        4 => "Running",
                        5 => "ContinuePending",
                        6 => "PausePending",
                        7 => "Paused",
                        _ => "Unknown",
                    };
                    Ok(ServiceStatus {
                        exists: true,
                        state: state_str.to_string(),
                        query_code: 0,
                        orphan_registry_present,
                    })
                }
            }
        }
    }

    fn stop_service(&self, service_name: &str) -> Result<(), AppError> {
        let name_w = to_wide_null(service_name);
        unsafe {
            let scm = OpenSCManagerW(None, None, SC_MANAGER_CONNECT)
                .map_err(|e| AppError::Other(format!("OpenSCManagerW failed: {e}")))?;
            let svc = match OpenServiceW(
                scm,
                PCWSTR(name_w.as_ptr()),
                SERVICE_QUERY_STATUS | SERVICE_STOP,
            ) {
                Ok(s) => s,
                Err(e) => {
                    let code = WIN32_ERROR::from_error(&e)
                        .map(|w| w.0)
                        .unwrap_or(e.code().0 as u32);
                    let _ = CloseServiceHandle(scm);
                    if code == ERROR_SERVICE_DOES_NOT_EXIST.0 {
                        return Ok(());
                    }
                    return Err(AppError::Other(format!(
                        "OpenServiceW({service_name}) failed: {code}"
                    )));
                }
            };

            let mut ss = SERVICE_STATUS::default();
            let _ = ControlService(svc, SERVICE_CONTROL_STOP, &mut ss);
            let start = Instant::now();
            while start.elapsed() < Duration::from_secs(10) {
                let mut ssp = SERVICE_STATUS_PROCESS::default();
                let mut needed = 0u32;
                let buf = std::slice::from_raw_parts_mut(
                    &mut ssp as *mut _ as *mut u8,
                    std::mem::size_of::<SERVICE_STATUS_PROCESS>(),
                );
                if QueryServiceStatusEx(svc, SC_STATUS_PROCESS_INFO, Some(buf), &mut needed).is_ok()
                    && ssp.dwCurrentState == SERVICE_STOPPED
                {
                    break;
                }
                thread::sleep(Duration::from_millis(250));
            }

            let _ = CloseServiceHandle(svc);
            let _ = CloseServiceHandle(scm);
        }
        Ok(())
    }

    fn stop_and_delete_service(&self, service_name: &str) -> Result<ServiceStatus, AppError> {
        let name_w = to_wide_null(service_name);
        unsafe {
            let scm = OpenSCManagerW(None, None, SC_MANAGER_CONNECT)
                .map_err(|e| AppError::Other(format!("OpenSCManagerW failed: {e}")))?;
            let svc = match OpenServiceW(
                scm,
                PCWSTR(name_w.as_ptr()),
                SERVICE_QUERY_STATUS | SERVICE_STOP | DELETE_ACCESS,
            ) {
                Ok(s) => s,
                Err(e) => {
                    let code = WIN32_ERROR::from_error(&e).map(|w| w.0).unwrap_or(e.code().0 as u32);
                    let _ = CloseServiceHandle(scm);
                    if code == ERROR_SERVICE_DOES_NOT_EXIST.0 {
                        return Ok(ServiceStatus {
                            exists: false,
                            state: "NotFound".to_string(),
                            query_code: 1060,
                            orphan_registry_present: service_registry_exists(service_name),
                        });
                    }
                    return Ok(ServiceStatus {
                        exists: true,
                        state: format!("OpenFailed({code})"),
                        query_code: code,
                        orphan_registry_present: service_registry_exists(service_name),
                    });
                }
            };

            let mut ss = SERVICE_STATUS::default();
            let _ = ControlService(svc, SERVICE_CONTROL_STOP, &mut ss);
            let start = Instant::now();
            while start.elapsed() < Duration::from_secs(10) {
                let mut ssp = SERVICE_STATUS_PROCESS::default();
                let mut needed = 0u32;
                let buf = std::slice::from_raw_parts_mut(
                    &mut ssp as *mut _ as *mut u8,
                    std::mem::size_of::<SERVICE_STATUS_PROCESS>(),
                );
                if QueryServiceStatusEx(svc, SC_STATUS_PROCESS_INFO, Some(buf), &mut needed).is_ok()
                    && ssp.dwCurrentState == SERVICE_STOPPED
                {
                    break;
                }
                thread::sleep(Duration::from_millis(250));
            }

            let _ = DeleteService(svc);
            let _ = CloseServiceHandle(svc);
            let _ = CloseServiceHandle(scm);
        }

        // Verify absence via query_service (1060 confirms removal; 1072 fails cleanly)
        let deadline = Instant::now() + Duration::from_secs(6);
        loop {
            let st = self.query_service(service_name)?;
            if st.query_code == 1060 || Instant::now() >= deadline {
                return Ok(st);
            }
            thread::sleep(Duration::from_millis(300));
        }
    }

    fn list_processes(&self) -> Result<Vec<ProcessRecord>, AppError> {
        unsafe {
            let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0)
                .map_err(|e| AppError::Other(format!("CreateToolhelp32Snapshot failed: {e}")))?;
            let _snap_guard = HandleGuard(snap);
            let mut entry = PROCESSENTRY32W {
                dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
                ..Default::default()
            };
            let mut out = Vec::new();
            if Process32FirstW(snap, &mut entry).is_ok() {
                loop {
                    let pid = entry.th32ProcessID;
                    let exe_name = wide_buf_to_string(&entry.szExeFile);
                    let mut exe_path = None;
                    if pid != 0 {
                        if let Ok(proc_h) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) {
                            let _pguard = HandleGuard(proc_h);
                            let mut pbuf = [0u16; 1024];
                            let mut plen = pbuf.len() as u32;
                            if QueryFullProcessImageNameW(
                                proc_h,
                                PROCESS_NAME_WIN32,
                                PWSTR(pbuf.as_mut_ptr()),
                                &mut plen,
                            )
                            .is_ok()
                            {
                                exe_path = Some(String::from_utf16_lossy(&pbuf[..plen as usize]));
                            }
                        }
                    }
                    out.push(ProcessRecord {
                        pid,
                        exe_name,
                        exe_path,
                    });
                    if Process32NextW(snap, &mut entry).is_err() {
                        break;
                    }
                }
            }
            Ok(out)
        }
    }

    fn terminate_process(&self, pid: u32) -> Result<(), AppError> {
        unsafe {
            let h = OpenProcess(PROCESS_TERMINATE, false, pid)
                .map_err(|e| AppError::Other(format!("OpenProcess({pid}) failed: {e}")))?;
            let _guard = HandleGuard(h);
            TerminateProcess(h, 1)
                .map_err(|e| AppError::Other(format!("TerminateProcess({pid}) failed: {e}")))?;
            Ok(())
        }
    }

    fn clean_execution_aliases(&self, family_name: &str) -> Result<(), AppError> {
        if let Ok(local_app_data) = std::env::var("LOCALAPPDATA") {
            let alias_dir = PathBuf::from(local_app_data)
                .join("Microsoft")
                .join("WindowsApps")
                .join(family_name);
            if alias_dir.exists() {
                let _ = fs::remove_dir_all(alias_dir);
            }
        }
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
        std::env::var("LOCALAPPDATA")
            .ok()
            .map(|p| PathBuf::from(p).join("OpenAI"))
    }

    fn cli_config_dir(&self) -> Option<PathBuf> {
        std::env::var("USERPROFILE")
            .ok()
            .map(|p| PathBuf::from(p).join(".codex"))
    }
}
