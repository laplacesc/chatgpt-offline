use chatgpt_core::downloader::{download_official_artifacts, DownloadEndpoints, DownloadRequest};
use chatgpt_core::msix::discover_local_package;
use chatgpt_core::platform::{
    execute_install, execute_uninstall, InstallRequest, PlatformAdapter, UninstallRequest,
};
use chatgpt_core::portable::{PortableConfig, PortablePaths};
use clap::{Args, Parser, Subcommand};
use serde::Serialize;
use std::path::PathBuf;
use tokio_util::sync::CancellationToken;

#[derive(Debug, Parser)]
#[command(
    name = "ChatGPT-Offline",
    version,
    about = "Portable Windows offline installer, downloader, and manager for ChatGPT Desktop"
)]
pub struct Cli {
    /// Internal elevated worker flag (launched via UAC)
    #[arg(long, hide = true)]
    pub elevated_worker: bool,

    /// Internal named pipe path for elevated worker
    #[arg(long, hide = true)]
    pub pipe: Option<String>,

    /// Expected originating user SID for elevated worker verification
    #[arg(long, hide = true)]
    pub expected_sid: Option<String>,

    #[command(subcommand)]
    pub command: Option<CliCommand>,
}

#[derive(Debug, Subcommand)]
pub enum CliCommand {
    /// Install, upgrade, downgrade (in-place), or migrate ChatGPT Desktop
    Install(InstallCliArgs),
    /// Download official ChatGPT MSIX and License XML into portable storage
    Download(DownloadCliArgs),
    /// Uninstall ChatGPT Desktop and clean CodexSandboxService
    Uninstall(UninstallCliArgs),
    /// Query host environment, installed package, service, and portable paths
    Status(StatusCliArgs),
}

#[derive(Debug, Args)]
pub struct InstallCliArgs {
    /// Path to .msix / .msixbundle (defaults to auto-discovery in ./pkg or exe dir)
    #[arg(long)]
    pub package: Option<PathBuf>,
    /// Target NTFS drive letter (e.g. D or D:)
    #[arg(long)]
    pub drive: Option<String>,
    /// Force reinstall or confirm downgrade
    #[arg(long)]
    pub force: bool,
    /// Skip machine-wide DISM provisioning
    #[arg(long)]
    pub skip_provision: bool,
    /// Explicitly allow in-place downgrade
    #[arg(long)]
    pub allow_downgrade: bool,
    /// Emit machine-readable JSON output
    #[arg(long)]
    pub json: bool,
}

#[derive(Debug, Args)]
pub struct DownloadCliArgs {
    /// Architecture to download (x64 or arm64; defaults to host arch)
    #[arg(long)]
    pub arch: Option<String>,
    /// Output directory (defaults to portable ./pkg)
    #[arg(long)]
    pub out: Option<PathBuf>,
    /// Force re-download even if a valid local pair exists
    #[arg(long)]
    pub force: bool,
    /// Emit machine-readable JSON output
    #[arg(long)]
    pub json: bool,
}

#[derive(Debug, Args)]
pub struct UninstallCliArgs {
    /// Skip interactive confirmation and terminate app-owned processes
    #[arg(long)]
    pub force: bool,
    /// Also remove %LOCALAPPDATA%\OpenAI
    #[arg(long)]
    pub remove_user_data: bool,
    /// Also remove %USERPROFILE%\.codex
    #[arg(long)]
    pub remove_cli_config: bool,
    /// Compatibility flag (preserves unmanaged firewall rules with notice)
    #[arg(long)]
    pub clean_firewall: bool,
    /// Emit machine-readable JSON output
    #[arg(long)]
    pub json: bool,
}

#[derive(Debug, Args)]
pub struct StatusCliArgs {
    /// Emit machine-readable JSON output
    #[arg(long)]
    pub json: bool,
}

#[derive(Debug, Serialize)]
struct CliErrorOutput {
    ok: bool,
    code: String,
    message: String,
    hresult: Option<String>,
    hint: Option<String>,
}

pub fn parse_cli_from<I, T>(itr: I) -> Result<Cli, clap::Error>
where
    I: IntoIterator<Item = T>,
    T: Into<std::ffi::OsString> + Clone,
{
    Cli::try_parse_from(itr)
}

pub fn attach_parent_console_if_needed() {
    chatgpt_win::attach_parent_console_if_needed();
}

pub fn run_cli_command(cmd: CliCommand, paths: &PortablePaths, config: &PortableConfig) -> i32 {
    #[cfg(windows)]
    let adapter = chatgpt_win::native::WindowsPlatform;
    #[cfg(not(windows))]
    let adapter = chatgpt_win::fallback::NonWindowsStub;

    let lang = config.language;

    match cmd {
        CliCommand::Status(args) => match adapter.host_status(paths) {
            Ok(status) => {
                if args.json {
                    println!("{}", serde_json::to_string_pretty(&status).unwrap_or_default());
                } else {
                    println!("OS Build: {} ({})", status.os_build, status.arch);
                    println!("Elevated: {}", status.is_elevated);
                    println!("Sideloading: {}", status.sideloading_enabled);
                    println!("Installed packages: {}", status.installed_packages.len());
                    for p in &status.installed_packages {
                        println!(
                            "  - {} v{} ({})",
                            p.name,
                            p.version,
                            p.install_location.as_deref().unwrap_or("unknown")
                        );
                    }
                    println!(
                        "Service ({}): {} (code={})",
                        chatgpt_core::constants::APP_SERVICE_NAME,
                        status.service_status.state,
                        status.service_status.query_code
                    );
                    println!("Portable package dir: {}", paths.pkg_dir.display());
                    println!("Portable log dir: {} (read_only={})", paths.log_dir.display(), paths.read_only_mode);
                }
                0
            }
            Err(e) => print_err(&e, lang, args.json),
        },

        CliCommand::Install(args) => {
            let pkg_path = match args.package {
                Some(p) => p,
                None => {
                    let arch = adapter
                        .host_status(paths)
                        .map(|s| s.arch)
                        .unwrap_or_else(|_| "x64".to_string());
                    match discover_local_package(&paths.pkg_dir, &arch)
                        .or_else(|_| discover_local_package(&paths.exe_dir, &arch))
                    {
                        Ok(p) => p,
                        Err(e) => return print_err(&e, lang, args.json),
                    }
                }
            };
            let req = InstallRequest {
                package_path: pkg_path,
                install_drive: args.drive,
                force: args.force,
                skip_provision: args.skip_provision,
                allow_downgrade: args.allow_downgrade,
            };

            let res = {
                #[cfg(windows)]
                {
                    let need_elevation = chatgpt_core::msix::read_msix_manifest(&req.package_path)
                        .map(|m| m.requires_service_privilege)
                        .unwrap_or(false);
                    let is_elevated = adapter
                        .host_status(paths)
                        .map(|s| s.is_elevated)
                        .unwrap_or(false);
                    if need_elevation && !is_elevated {
                        chatgpt_win::elevation::win::run_elevated_worker_command(
                            &chatgpt_win::protocol::WorkerCommand::Install {
                                request: req.clone(),
                                lang,
                            },
                            |ev| {
                                if !args.json {
                                    println!("[{}/{} {}] {}", ev.step, ev.total_steps, ev.phase, ev.message);
                                }
                            },
                        )
                    } else {
                        execute_install(&adapter, paths, &req, |ev| {
                            if !args.json {
                                println!("[{}/{} {}] {}", ev.step, ev.total_steps, ev.phase, ev.message);
                            }
                        })
                    }
                }
                #[cfg(not(windows))]
                {
                    execute_install(&adapter, paths, &req, |ev| {
                        if !args.json {
                            println!("[{}/{} {}] {}", ev.step, ev.total_steps, ev.phase, ev.message);
                        }
                    })
                }
            };

            match res {
                Ok(out) => {
                    if args.json {
                        println!("{}", serde_json::to_string_pretty(&out).unwrap_or_default());
                    } else {
                        println!("Install completed ({}): v{}", out.action, out.installed_version);
                    }
                    0
                }
                Err(e) => print_err(&e, lang, args.json),
            }
        }

        CliCommand::Download(args) => {
            let arch = args.arch.unwrap_or_else(|| {
                adapter
                    .host_status(paths)
                    .map(|s| s.arch)
                    .unwrap_or_else(|_| "x64".to_string())
            });
            let out_dir = args.out.unwrap_or_else(|| paths.pkg_dir.clone());
            let endpoints = DownloadEndpoints::default();
            let temp_root = std::env::temp_dir();

            let rt = match tokio::runtime::Runtime::new() {
                Ok(rt) => rt,
                Err(e) => {
                    eprintln!("Runtime init failed: {e}");
                    return 1;
                }
            };
            let res = rt.block_on(download_official_artifacts(
                &DownloadRequest {
                    arch,
                    out_dir,
                    force: args.force,
                },
                &endpoints,
                &temp_root,
                &adapter,
                CancellationToken::new(),
                |ev| {
                    if !args.json {
                        if let Some(tot) = ev.total_bytes {
                            let pct = ev.downloaded_bytes.saturating_mul(100).checked_div(tot).unwrap_or(0);
                            println!("[{}] {}% ({:.1} MB/s)", ev.artifact, pct, (ev.speed_bytes_per_sec as f64) / (1024.0 * 1024.0));
                        }
                    }
                },
            ));
            match res {
                Ok(out) => {
                    if args.json {
                        println!("{}", serde_json::to_string_pretty(&out).unwrap_or_default());
                    } else {
                        println!(
                            "Ready ({}): {} v{}",
                            if out.reused { "reused" } else { "downloaded" },
                            out.msix_path.display(),
                            out.version
                        );
                    }
                    0
                }
                Err(e) => print_err(&e, lang, args.json),
            }
        }

        CliCommand::Uninstall(args) => {
            let req = UninstallRequest {
                force: args.force,
                remove_user_data: args.remove_user_data,
                remove_cli_config: args.remove_cli_config,
                clean_firewall: args.clean_firewall,
            };
            let res = {
                #[cfg(windows)]
                {
                    let is_elevated = adapter
                        .host_status(paths)
                        .map(|s| s.is_elevated)
                        .unwrap_or(false);
                    if !is_elevated {
                        chatgpt_win::elevation::win::run_elevated_worker_command(
                            &chatgpt_win::protocol::WorkerCommand::Uninstall {
                                request: req.clone(),
                                lang,
                            },
                            |ev| {
                                if !args.json {
                                    println!("[{}/{} {}] {}", ev.step, ev.total_steps, ev.phase, ev.message);
                                }
                            },
                        )
                    } else {
                        execute_uninstall(&adapter, paths, &req, lang, |ev| {
                            if !args.json {
                                println!("[{}/{} {}] {}", ev.step, ev.total_steps, ev.phase, ev.message);
                            }
                        })
                    }
                }
                #[cfg(not(windows))]
                {
                    execute_uninstall(&adapter, paths, &req, lang, |ev| {
                        if !args.json {
                            println!("[{}/{} {}] {}", ev.step, ev.total_steps, ev.phase, ev.message);
                        }
                    })
                }
            };
            match res {
                Ok(out) => {
                    if args.json {
                        println!("{}", serde_json::to_string_pretty(&out).unwrap_or_default());
                    } else {
                        println!(
                            "Uninstall complete (service absent code={}): {}",
                            out.service_query_code, out.firewall_notice
                        );
                    }
                    0
                }
                Err(e) => print_err(&e, lang, args.json),
            }
        }
    }
}

fn print_err(e: &chatgpt_core::error::AppError, lang: chatgpt_core::i18n::Language, json: bool) -> i32 {
    let s = e.to_structured(lang);
    if json {
        let out = CliErrorOutput {
            ok: false,
            code: s.code,
            message: s.message,
            hresult: s.hresult,
            hint: s.hint,
        };
        eprintln!("{}", serde_json::to_string_pretty(&out).unwrap_or_default());
    } else {
        eprintln!("[{}] {}", s.code, s.message);
        if let Some(hint) = s.hint {
            eprintln!("Hint: {hint}");
        }
    }
    1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cli_parses_unicode_paths_and_flags() {
        let cli = parse_cli_from([
            "ChatGPT-Offline",
            "install",
            "--package",
            "C:\\软件\\离线安装包\\ChatGPT-x64.msix",
            "--drive",
            "D",
            "--allow-downgrade",
            "--json",
        ])
        .unwrap();
        match cli.command {
            Some(CliCommand::Install(args)) => {
                assert_eq!(
                    args.package.unwrap().to_string_lossy(),
                    "C:\\软件\\离线安装包\\ChatGPT-x64.msix"
                );
                assert_eq!(args.drive.as_deref(), Some("D"));
                assert!(args.allow_downgrade);
                assert!(args.json);
            }
            _ => panic!("expected install subcommand"),
        }
    }

    #[test]
    fn cli_parses_uninstall_and_download_subcommands() {
        let dl = parse_cli_from(["ChatGPT-Offline", "download", "--arch", "arm64", "--force"]).unwrap();
        assert!(matches!(dl.command, Some(CliCommand::Download(a)) if a.arch.as_deref() == Some("arm64") && a.force));

        let un = parse_cli_from([
            "ChatGPT-Offline",
            "uninstall",
            "--force",
            "--remove-user-data",
            "--clean-firewall",
        ])
        .unwrap();
        assert!(matches!(
            un.command,
            Some(CliCommand::Uninstall(a)) if a.force && a.remove_user_data && !a.remove_cli_config && a.clean_firewall
        ));
    }
}
