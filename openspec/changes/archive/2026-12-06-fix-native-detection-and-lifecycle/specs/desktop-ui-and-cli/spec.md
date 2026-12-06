# Spec Delta

## ADDED Requirements

### Requirement: Localized error reporting for elevated install worker failures
When an installation fails inside the elevated worker process, the worker SHALL format its structured error using the caller's active UI or CLI language (`zh-CN` or `en-US`).

#### Scenario: Elevated install failure under Simplified Chinese locale
- **WHEN** a user running the GUI or CLI in `zh-CN` triggers an elevated install that fails during preflight, deployment, or verification
- **THEN** the returned structured error message and remediation hint are localized in Simplified Chinese
