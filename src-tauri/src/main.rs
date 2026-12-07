#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod cli;
mod commands;

use chatgpt_core::portable::{PortableConfig, PortablePaths};
use commands::AppState;
use std::sync::Mutex;

fn main() {
    let paths = PortablePaths::resolve_current();
    let config = PortableConfig::load(&paths.config_path);

    let raw_args: Vec<std::ffi::OsString> = std::env::args_os().collect();
    if raw_args.len() > 1 {
        let parsed = match cli::parse_cli_from(&raw_args) {
            Ok(c) => c,
            Err(e) => {
                cli::attach_parent_console_if_needed();
                e.print().ok();
                std::process::exit(if e.use_stderr() { 2 } else { 0 });
            }
        };

        if parsed.elevated_worker {
            #[cfg(windows)]
            {
                let pipe = parsed.pipe.unwrap_or_default();
                let sid = parsed.expected_sid.unwrap_or_default();
                let code = chatgpt_win::elevation::win::serve_elevated_worker(&pipe, &sid, &paths);
                std::process::exit(code);
            }
            #[cfg(not(windows))]
            {
                eprintln!("--elevated-worker is only supported on Windows");
                std::process::exit(1);
            }
        }

        if let Some(cmd) = parsed.command {
            cli::attach_parent_console_if_needed();
            let code = cli::run_cli_command(cmd, &paths, &config);
            std::process::exit(code);
        }
    }

    if !chatgpt_win::ensure_webview2_or_notify(config.language) {
        std::process::exit(1);
    }
    // Keep the WebView2 profile in the temp runtime dir, off the portable medium,
    // unless the user pre-configured a location.
    if std::env::var_os("WEBVIEW2_USER_DATA_FOLDER").is_none() {
        let _ = std::fs::create_dir_all(&paths.webview2_udf_dir);
        std::env::set_var("WEBVIEW2_USER_DATA_FOLDER", &paths.webview2_udf_dir);
    }

    let state = AppState {
        paths,
        config: Mutex::new(config),
        active_download_cancel: Mutex::new(None),
    };

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .manage(state)
        .invoke_handler(tauri::generate_handler![
            commands::get_app_bootstrap,
            commands::inspect_package,
            commands::update_config,
            commands::start_install,
            commands::start_download,
            commands::cancel_download,
            commands::get_uninstall_inventory,
            commands::start_uninstall,
            commands::list_logs,
            commands::read_log,
        ])
        .run(tauri::generate_context!())
        .expect("error while running ChatGPT Offline");
}
