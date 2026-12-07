# Spec Delta

## MODIFIED Requirements

### Requirement: Portable bilingual preference persistence
The application SHALL persist the user's interface language and theme preferences in the portable `config.json`, defaulting to `zh-CN` and `system` if no valid preference exists. When the executable directory is read-only, the configuration SHALL be saved to the writable fallback directory and save errors SHALL be reported to the caller. Saving SHALL replace the file atomically so a crash cannot leave no configuration.

#### Scenario: Switching and reloading language preference
- **WHEN** the user switches the interface language to English in a writable portable directory and restarts the application
- **THEN** the application loads `en-US` from `config.json` and renders the interface in English on startup

#### Scenario: Preference change on read-only media
- **WHEN** the user changes the theme while running from read-only media
- **THEN** the preference is written to the fallback configuration path and loaded on the next start

## ADDED Requirements

### Requirement: Log reading confined to the log directory
The GUI log reader SHALL accept only a bare log file name, SHALL reject names containing path separators or `..`, and SHALL resolve the file inside the resolved log directory.

#### Scenario: Path traversal attempt
- **WHEN** the frontend requests a log named `..\..\Windows\win.ini`
- **THEN** the request is rejected with an error and no file outside the log directory is read

### Requirement: WebView2 profile kept off the portable medium
The WebView2 user data folder SHALL live in the temporary runtime directory and not next to the executable. A pre-configured `WEBVIEW2_USER_DATA_FOLDER` SHALL be preserved.

#### Scenario: Running from a USB drive
- **WHEN** the GUI starts from a writable USB drive
- **THEN** no WebView2 profile files are created in the executable directory
