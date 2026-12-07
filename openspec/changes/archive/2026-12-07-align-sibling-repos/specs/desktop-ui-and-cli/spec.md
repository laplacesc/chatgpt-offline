# Spec Delta

## MODIFIED Requirements

### Requirement: Headless CLI subcommands for automated provisioning
The executable SHALL expose `status`, `download`, `install`, and `uninstall` subcommands supporting scripted flags (`--arch`, `--out`, `--package`, `--drive`, `--force`, `--skip-provision`, `--allow-downgrade`, `--remove-user-data`, `--remove-cli-config`, `--clean-firewall`, `--json`) without opening any GUI window, and SHALL report failed commands with `--json` as a structured object that preserves the error code, message, HRESULT and hint, including errors raised inside the elevated worker.

#### Scenario: Automated batch installation via CLI
- **WHEN** an administrator runs `ChatGPT-Offline.exe install --drive D: --force`
- **THEN** the executable runs headlessly in the console, prints step progress (or JSON events with `--json`), and exits `0` on verified success or non-zero on failure

#### Scenario: Elevated worker failure keeps structure
- **WHEN** an install fails inside the elevated worker with a known HRESULT
- **THEN** the CLI JSON error and the GUI error card carry the same code, HRESULT and hint that the worker produced
