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
        #[serde(default)]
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

pub const WORKER_PROTOCOL_CODE: &str = "UAC_WORKER_PROTOCOL";

fn protocol_error(message: String) -> StructuredError {
    StructuredError {
        code: WORKER_PROTOCOL_CODE.to_string(),
        message,
        hint: None,
        hresult: None,
    }
}

/// Reconciles the child process exit code against the structured worker completion message.
/// Never trusts exit code 0 when no terminal message arrived or when the codes disagree, and
/// returns the worker's own structured error unchanged when it reported one.
pub fn reconcile_worker_outcome<T>(
    process_exit_code: Option<i32>,
    msg_exit_code: Option<i32>,
    payload: Option<T>,
    error: Option<StructuredError>,
) -> Result<T, StructuredError> {
    let Some(msg_code) = msg_exit_code else {
        return Err(protocol_error(format!(
            "Elevated worker disconnected without final result (process_exit={process_exit_code:?})"
        )));
    };
    if let Some(proc_code) = process_exit_code {
        if proc_code != msg_code {
            return Err(protocol_error(format!(
                "Worker exit code mismatch (process={proc_code}, payload={msg_code})"
            )));
        }
    }
    if msg_code != 0 {
        return Err(error.unwrap_or_else(|| {
            protocol_error(format!("Worker exited with code {msg_code}"))
        }));
    }
    payload.ok_or_else(|| protocol_error("Worker reported success without result payload".to_string()))
}
