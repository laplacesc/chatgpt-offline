#[cfg(windows)]
use crate::protocol::{reconcile_worker_outcome, WorkerCommand, WorkerMessage};
#[cfg(windows)]
use chatgpt_core::error::AppError;
#[cfg(windows)]
use chatgpt_core::platform::DeploymentStepEvent;
#[cfg(windows)]
use serde::de::DeserializeOwned;
use uuid::Uuid;

pub fn make_pipe_name() -> String {
    format!(r"\\.\pipe\chatgpt-offline-{}", Uuid::new_v4())
}

pub fn build_worker_args(pipe_name: &str, expected_sid: &str) -> String {
    format!(
        "--elevated-worker --pipe \"{}\" --expected-sid \"{}\"",
        pipe_name.replace('"', ""),
        expected_sid.replace('"', "")
    )
}

#[cfg(windows)]
pub mod win {
    use super::*;
    use crate::native::query_current_process_identity;
    use std::fs::OpenOptions;
    use std::io::{BufRead, BufReader, Write};
    use std::os::windows::io::FromRawHandle;
    use windows::core::PCWSTR;
    use windows::Win32::Foundation::{
        CloseHandle, GetLastError, LocalFree, ERROR_PIPE_CONNECTED, HLOCAL, HWND,
        INVALID_HANDLE_VALUE,
    };
    use windows::Win32::Security::Authorization::{
        ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1,
    };
    use windows::Win32::Security::{PSECURITY_DESCRIPTOR, SECURITY_ATTRIBUTES};
    use windows::Win32::Storage::FileSystem::PIPE_ACCESS_DUPLEX;
    use windows::Win32::System::Pipes::{
        ConnectNamedPipe, CreateNamedPipeW, PIPE_READMODE_BYTE, PIPE_TYPE_BYTE, PIPE_WAIT,
    };
    use windows::Win32::System::Threading::{
        GetExitCodeProcess, WaitForSingleObject, INFINITE,
    };
    use windows::Win32::UI::Shell::{ShellExecuteExW, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW};
    use windows::Win32::UI::WindowsAndMessaging::SW_HIDE;

    fn to_wide_null(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    pub fn run_elevated_worker_command<T, F>(
        command: &WorkerCommand,
        mut on_event: F,
    ) -> Result<T, AppError>
    where
        T: DeserializeOwned,
        F: FnMut(DeploymentStepEvent),
    {
        let (_, current_sid) = query_current_process_identity()?;
        let pipe_name = make_pipe_name();
        let pipe_wide = to_wide_null(&pipe_name);

        // Restrict named pipe access to SYSTEM, Built-in Administrators, and the originating user SID (R5).
        let sddl = format!("D:(A;;GA;;;SY)(A;;GA;;;BA)(A;;GA;;;{current_sid})");
        let sddl_w = to_wide_null(&sddl);
        let mut sd = PSECURITY_DESCRIPTOR::default();
        unsafe {
            ConvertStringSecurityDescriptorToSecurityDescriptorW(
                PCWSTR(sddl_w.as_ptr()),
                SDDL_REVISION_1,
                &mut sd,
                None,
            )
            .map_err(|e| AppError::Other(format!("SDDL creation failed: {e}")))?;
        }
        let sa = SECURITY_ATTRIBUTES {
            nLength: std::mem::size_of::<SECURITY_ATTRIBUTES>() as u32,
            lpSecurityDescriptor: sd.0,
            bInheritHandle: false.into(),
        };

        let pipe_handle = unsafe {
            CreateNamedPipeW(
                PCWSTR(pipe_wide.as_ptr()),
                PIPE_ACCESS_DUPLEX,
                PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT,
                1,
                65536,
                65536,
                0,
                Some(&sa),
            )
        };
        unsafe {
            let _ = LocalFree(HLOCAL(sd.0));
        }
        if pipe_handle == INVALID_HANDLE_VALUE || pipe_handle.is_invalid() {
            return Err(AppError::Other("CreateNamedPipeW failed".to_string()));
        }

        let exe = std::env::current_exe()?;
        let exe_w = to_wide_null(&exe.to_string_lossy());
        let verb_w = to_wide_null("runas");
        let params = build_worker_args(&pipe_name, &current_sid);
        let params_w = to_wide_null(&params);

        let mut sei = SHELLEXECUTEINFOW {
            cbSize: std::mem::size_of::<SHELLEXECUTEINFOW>() as u32,
            fMask: SEE_MASK_NOCLOSEPROCESS,
            hwnd: HWND::default(),
            lpVerb: PCWSTR(verb_w.as_ptr()),
            lpFile: PCWSTR(exe_w.as_ptr()),
            lpParameters: PCWSTR(params_w.as_ptr()),
            lpDirectory: PCWSTR::null(),
            nShow: SW_HIDE.0,
            ..Default::default()
        };

        let launched = unsafe { ShellExecuteExW(&mut sei) };
        if launched.is_err() {
            unsafe {
                let _ = CloseHandle(pipe_handle);
            }
            return Err(AppError::ElevationRequired {
                reason: "UAC elevation was cancelled or failed".to_string(),
            });
        }

        let connected = unsafe { ConnectNamedPipe(pipe_handle, None) };
        if connected.is_err() {
            let last = unsafe { GetLastError() };
            if last != ERROR_PIPE_CONNECTED {
                unsafe {
                    let _ = CloseHandle(pipe_handle);
                    if !sei.hProcess.is_invalid() {
                        let _ = CloseHandle(sei.hProcess);
                    }
                }
                return Err(AppError::Other("Elevated worker failed to connect to pipe".to_string()));
            }
        }

        let mut file = unsafe { std::fs::File::from_raw_handle(pipe_handle.0) };
        let payload = serde_json::to_string(command)
            .map_err(|e| AppError::Other(e.to_string()))?;
        file.write_all(payload.as_bytes())?;
        file.write_all(b"\n")?;
        file.flush()?;

        let mut reader = BufReader::new(file);
        let mut final_msg: Option<WorkerMessage> = None;
        let mut line = String::new();
        while reader.read_line(&mut line)? > 0 {
            let trimmed = line.trim();
            if !trimmed.is_empty() {
                if let Ok(msg) = serde_json::from_str::<WorkerMessage>(trimmed) {
                    match &msg {
                        WorkerMessage::Event { event } => on_event(event.clone()),
                        WorkerMessage::InstallDone { .. } | WorkerMessage::UninstallDone { .. } => {
                            final_msg = Some(msg);
                            break;
                        }
                    }
                }
            }
            line.clear();
        }

        let proc_exit = if !sei.hProcess.is_invalid() {
            unsafe {
                WaitForSingleObject(sei.hProcess, INFINITE);
                let mut code = 0u32;
                let got = GetExitCodeProcess(sei.hProcess, &mut code).is_ok();
                let _ = CloseHandle(sei.hProcess);
                if got {
                    Some(code as i32)
                } else {
                    None
                }
            }
        } else {
            None
        };

        let raw_val = match final_msg {
            Some(WorkerMessage::InstallDone {
                exit_code,
                result,
                error,
            }) => {
                let json_val = result.map(|r| serde_json::to_value(r).unwrap());
                reconcile_worker_outcome(proc_exit, Some(exit_code), json_val, error)
                    .map_err(AppError::Other)?
            }
            Some(WorkerMessage::UninstallDone {
                exit_code,
                result,
                error,
            }) => {
                let json_val = result.map(|r| serde_json::to_value(r).unwrap());
                reconcile_worker_outcome(proc_exit, Some(exit_code), json_val, error)
                    .map_err(AppError::Other)?
            }
            _ => {
                reconcile_worker_outcome::<serde_json::Value>(proc_exit, None, None, None)
                    .map_err(AppError::Other)?;
                unreachable!()
            }
        };

        serde_json::from_value(raw_val).map_err(|e| AppError::Other(e.to_string()))
    }

    pub fn serve_elevated_worker(
        pipe_name: &str,
        expected_sid: &str,
        paths: &chatgpt_core::portable::PortablePaths,
    ) -> i32 {
        let Ok((is_elevated, actual_sid)) = query_current_process_identity() else {
            return 1;
        };
        if !is_elevated || !actual_sid.eq_ignore_ascii_case(expected_sid) {
            return 5; // ERROR_ACCESS_DENIED / SID mismatch (R5)
        }

        let Ok(mut pipe) = OpenOptions::new().read(true).write(true).open(pipe_name) else {
            return 2;
        };
        let mut reader = BufReader::new(pipe.try_clone().unwrap());
        let mut line = String::new();
        if reader.read_line(&mut line).unwrap_or(0) == 0 {
            return 3;
        }
        let Ok(cmd) = serde_json::from_str::<WorkerCommand>(line.trim()) else {
            return 4;
        };

        let adapter = crate::native::WindowsPlatform;
        match cmd {
            WorkerCommand::Install { request } => {
                let res = chatgpt_core::platform::execute_install(&adapter, paths, &request, |ev| {
                    let msg = WorkerMessage::Event { event: ev };
                    if let Ok(s) = serde_json::to_string(&msg) {
                        let _ = pipe.write_all(s.as_bytes());
                        let _ = pipe.write_all(b"\n");
                        let _ = pipe.flush();
                    }
                });
                let (code, msg) = match res {
                    Ok(r) => (
                        0,
                        WorkerMessage::InstallDone {
                            exit_code: 0,
                            result: Some(r),
                            error: None,
                        },
                    ),
                    Err(e) => (
                        1,
                        WorkerMessage::InstallDone {
                            exit_code: 1,
                            result: None,
                            error: Some(e.to_structured(chatgpt_core::i18n::Language::EnUs)),
                        },
                    ),
                };
                if let Ok(s) = serde_json::to_string(&msg) {
                    let _ = pipe.write_all(s.as_bytes());
                    let _ = pipe.write_all(b"\n");
                    let _ = pipe.flush();
                }
                code
            }
            WorkerCommand::Uninstall { request, lang } => {
                let res = chatgpt_core::platform::execute_uninstall(&adapter, paths, &request, lang, |ev| {
                    let msg = WorkerMessage::Event { event: ev };
                    if let Ok(s) = serde_json::to_string(&msg) {
                        let _ = pipe.write_all(s.as_bytes());
                        let _ = pipe.write_all(b"\n");
                        let _ = pipe.flush();
                    }
                });
                let (code, msg) = match res {
                    Ok(r) => (
                        0,
                        WorkerMessage::UninstallDone {
                            exit_code: 0,
                            result: Some(r),
                            error: None,
                        },
                    ),
                    Err(e) => (
                        1,
                        WorkerMessage::UninstallDone {
                            exit_code: 1,
                            result: None,
                            error: Some(e.to_structured(lang)),
                        },
                    ),
                };
                if let Ok(s) = serde_json::to_string(&msg) {
                    let _ = pipe.write_all(s.as_bytes());
                    let _ = pipe.write_all(b"\n");
                    let _ = pipe.flush();
                }
                code
            }
        }
    }
}
