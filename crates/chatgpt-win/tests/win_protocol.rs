use chatgpt_core::error::StructuredError;
use chatgpt_core::i18n::Language;
use chatgpt_core::platform::{InstallRequest, InstallResult};
use chatgpt_win::elevation::{build_worker_args, make_pipe_name};
use chatgpt_win::protocol::{reconcile_worker_outcome, WorkerCommand};
use std::path::PathBuf;
#[test]
fn worker_reconciliation_rejects_missing_payload_and_exit_mismatch() {
    let sample = InstallResult {
        action: "fresh_install".to_string(),
        installed_version: "1.2026.1.0".to_string(),
        target_drive: Some("C:\\".to_string()),
        install_location: None,
        provisioned: false,
        warning: None,
        log_path: None,
    };

    // Exact match with exit 0 succeeds
    let ok = reconcile_worker_outcome(Some(0), Some(0), Some(sample.clone()), None).unwrap();
    assert_eq!(ok.installed_version, "1.2026.1.0");

    // Process exited 0 without terminal IPC message -> rejected (R5)
    let missing = reconcile_worker_outcome::<InstallResult>(Some(0), None, None, None).unwrap_err();
    assert!(missing.contains("without final result"));

    // Process exit != payload exit -> rejected (R5)
    let mismatch =
        reconcile_worker_outcome(Some(1), Some(0), Some(sample), None).unwrap_err();
    assert!(mismatch.contains("mismatch"));

    // Structured error propagated
    let err = reconcile_worker_outcome::<InstallResult>(
        Some(1),
        Some(1),
        None,
        Some(StructuredError {
            code: "E_APPX_DEPLOYMENT".to_string(),
            message: "Deployment failed".to_string(),
            hresult: Some("0x80073CF3".to_string()),
            hint: Some("Close ChatGPT".to_string()),
        }),
    )
    .unwrap_err();
    assert!(err.contains("E_APPX_DEPLOYMENT"));
}

#[test]
fn pipe_name_and_worker_args_format_cleanly() {
    let pipe = make_pipe_name();
    assert!(pipe.starts_with(r"\\.\pipe\chatgpt-offline-"));
    let args = build_worker_args(&pipe, "S-1-5-21-1234-5678");
    assert!(args.contains("--elevated-worker"));
    assert!(args.contains("--expected-sid \"S-1-5-21-1234-5678\""));
}

#[test]
fn worker_install_command_preserves_language_and_defaults_on_legacy_json() {
    let cmd = WorkerCommand::Install {
        request: InstallRequest {
            package_path: PathBuf::from("ChatGPT-x64.msix"),
            install_drive: None,
            force: false,
            skip_provision: false,
            allow_downgrade: false,
        },
        lang: Language::ZhCn,
    };
    let json = serde_json::to_string(&cmd).unwrap();
    let parsed: WorkerCommand = serde_json::from_str(&json).unwrap();
    assert!(matches!(parsed, WorkerCommand::Install { lang: Language::ZhCn, .. }));

    let legacy = r#"{"cmd":"install","request":{"package_path":"ChatGPT-x64.msix","install_drive":null,"force":false,"skip_provision":false,"allow_downgrade":false}}"#;
    let legacy_parsed: WorkerCommand = serde_json::from_str(legacy).unwrap();
    assert!(matches!(legacy_parsed, WorkerCommand::Install { lang: Language::ZhCn, .. }));
}
