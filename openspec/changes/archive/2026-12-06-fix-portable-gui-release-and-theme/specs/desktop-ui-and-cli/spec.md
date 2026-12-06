# Spec Delta

## ADDED Requirements

### Requirement: Accurate theme state display and immediate theme toggling
The desktop GUI SHALL derive the active dark or light appearance from the configured theme mode (`system`, `light`, or `dark`) and the host OS color scheme, display an indicator consistent with the configured and active state, and switch the visible theme immediately on the first toggle click while persisting the selected theme to `config.json` when writable.

#### Scenario: Default system theme on a dark OS
- **WHEN** the application starts with `theme: "system"` on a Windows host using dark mode
- **THEN** the GUI renders in dark mode, the sidebar theme control displays the localized system theme label (`跟随系统` / `System`) rather than Light, and the first click switches immediately to light mode and persists `"light"` to `config.json`

#### Scenario: Default system theme on a light OS
- **WHEN** the application starts with `theme: "system"` on a Windows host using light mode
- **THEN** the GUI renders in light mode, the sidebar theme control displays the localized system theme label (`跟随系统` / `System`), and the first click switches immediately to dark mode and persists `"dark"` to `config.json`

#### Scenario: Live OS theme change while following system
- **WHEN** the configured theme is `"system"` and the host OS color scheme changes between light and dark while the GUI is open
- **THEN** the GUI updates its rendered dark/light classes immediately without requiring an application restart
