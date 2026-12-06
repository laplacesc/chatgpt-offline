use chatgpt_core::error::StructuredError;
use chatgpt_core::i18n::Language;
use chatgpt_core::platform::{
    DeploymentStepEvent, InstallRequest, InstallResult, UninstallRequest, UninstallResult,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "cmd", rename_all = "snake_case")]
pub enum WorkerCommand {
    Install {
        request: InstallRequest,
        #[serde(default)]
        lang: Language,
    },
    Uninstall {
        request: UninstallRequest,
        lang: Language,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum WorkerMessage {
    Event {
        event: DeploymentStepEvent,
    },
    InstallDone {
        exit_code: i32,
        result: Option<InstallResult>,
        error: Option<StructuredError>,
    },
    UninstallDone {
        exit_code: i32,
        result: Option<UninstallResult>,
        error: Option<StructuredError>,
    },
}

/// Reconciles the child process exit code against the structured worker completion message.
/// Prevents trusting exit code 0 when no terminal message arrived or when codes disagree.
pub fn reconcile_worker_outcome<T>(
    process_exit_code: Option<i32>,
    msg_exit_code: Option<i32>,
    payload: Option<T>,
    error: Option<StructuredError>,
) -> Result<T, String> {
    let Some(msg_code) = msg_exit_code else {
        return Err(format!(
            "Elevated worker disconnected without final result (process_exit={process_exit_code:?})"
        ));
    };
    if let Some(proc_code) = process_exit_code {
        if proc_code != msg_code {
            return Err(format!(
                "Worker exit code mismatch (process={proc_code}, payload={msg_code})"
            ));
        }
    }
    if msg_code != 0 {
        let detail = error
            .map(|e| format!("[{}] {}", e.code, e.message))
            .unwrap_or_else(|| format!("Worker exited with code {msg_code}"));
        return Err(detail);
    }
    payload.ok_or_else(|| "Worker reported success without result payload".to_string())
}
