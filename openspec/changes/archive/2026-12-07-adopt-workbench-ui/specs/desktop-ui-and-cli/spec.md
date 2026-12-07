# Spec Delta

## MODIFIED Requirements

### Requirement: Accurate theme state display and immediate theme toggling
The desktop GUI SHALL offer a three-way theme selector (`system`, `light`, `dark`) that derives the active appearance from the selected mode and the host OS color scheme, marks the selected mode, applies the choice immediately, and persists it to `config.json` when writable.

#### Scenario: Default system theme on a dark OS
- **WHEN** the application starts with `theme: "system"` on a Windows host using dark mode
- **THEN** the GUI renders in dark mode and the `system` option is marked selected

#### Scenario: Choosing a theme explicitly
- **WHEN** the user selects `light` while the OS is in dark mode
- **THEN** the GUI switches to light immediately and persists `"light"` to `config.json`

#### Scenario: Returning to system theme
- **WHEN** the user selects `system` after having chosen `dark`
- **THEN** the GUI follows the OS color scheme again, including live OS changes while the GUI is open

#### Scenario: Default system theme on a light OS
- **WHEN** the application starts with `theme: "system"` on a Windows host using light mode
- **THEN** the GUI renders in light mode and the `system` option is marked selected

#### Scenario: Live OS theme change while following system
- **WHEN** the configured theme is `"system"` and the host OS color scheme changes between light and dark while the GUI is open
- **THEN** the GUI updates its rendered dark/light classes immediately without requiring an application restart

## ADDED Requirements

### Requirement: Persistent workbench shell and environment header
The desktop GUI SHALL render a fixed top bar with the brand mark, installed version, Windows build and architecture, privilege and sideloading states, language control and theme control, plus a left navigation rail for the four views whose footer shows portable mode and `pkg/` status with an action to open `pkg/`.

#### Scenario: Standard user launches the GUI
- **WHEN** the GUI is launched without elevation
- **THEN** the top bar shows a non-elevated privilege state and the rail footer shows portable mode and package status

### Requirement: NTFS drive capacity cards
The Install view SHALL list only fixed drives as cards with file system badge, usage bar, free and total space and an installed-here marker, SHALL disable drives that are not NTFS or have less than `3 GiB` free while showing the reason, and SHALL NOT invent a drive when none is reported.

#### Scenario: Ineligible drive
- **WHEN** a FAT32 drive and an NTFS drive with enough space are present
- **THEN** the FAT32 card is disabled with its reason and the default selection is the eligible drive

### Requirement: Bottom action bar and task progress drawer
The Install, Download and Uninstall views SHALL keep a bottom action bar with a summary and primary action, and an expandable drawer that keeps the step log and final outcome of the running or last job, including structured error code, HRESULT and hint. Progress events SHALL be shown only in the view of the operation that emitted them.

#### Scenario: Progress during an install while viewing Uninstall
- **WHEN** an install is emitting progress and the user opens the Uninstall view
- **THEN** no install steps appear in the Uninstall view and returning to Install shows the full step log

### Requirement: Explicit downgrade confirmation
Installing a lower version SHALL require the explicit downgrade confirmation option regardless of the force option.

#### Scenario: Downgrade with force only
- **WHEN** the selected package is older than the installed one and only force is enabled
- **THEN** the primary install action stays disabled until downgrade confirmation is checked

### Requirement: Download telemetry and uninstall inventory feedback
The Download view SHALL show resolved version, percentage, transferred and total bytes, speed, ETA and verification phase, and its error card SHALL include hint and HRESULT. The Uninstall view SHALL show a localized error banner with retry when inventory detection fails and SHALL render each cleanup checkbox once.

#### Scenario: Inventory detection fails
- **WHEN** the uninstall inventory IPC call rejects
- **THEN** the view leaves the loading state, shows an error banner and keeps Refresh enabled

### Requirement: Logs and diagnostics workbench
The Logs view SHALL provide a searchable list of log files tagged by operation, and a viewer with level filter, content search, word wrap, line numbers, level highlighting, copy content, copy diagnostic summary, refresh, and buttons to open `pkg/` and `log/`.

#### Scenario: Filtering warnings
- **WHEN** the user selects a log and filters by `WARN`
- **THEN** only warning lines remain visible with line numbers preserved
