# Spec Delta

## MODIFIED Requirements

### Requirement: CLI-based client

The widget SHALL use the installed `gear` with fixed arguments and no shell. It MUST NOT open its own daemon connection, start the daemon or access hardware.

#### Scenario: Widget starts

- **WHEN** a valid endpoint is configured
- **THEN** it follows snapshots from `gear --json watch`

### Requirement: Connection states

The widget SHALL distinguish Connecting, Online, Offline with stale values, unavailable `gear` and an invalid endpoint. Ambiguous, permission-denied and failed drivers MUST activate the bar indicator.

#### Scenario: CLI missing

- **WHEN** `gear` is not installed
- **THEN** the widget says it is unavailable

#### Scenario: Offline

- **WHEN** the daemon disconnects
- **THEN** last values are marked stale and controls are disabled

### Requirement: Opening and shortcuts

Left click SHALL toggle the popup and right click open the web UI. The MyGear widget uses plugin ID `sergey-tihon.mygear`; its matching IPC target accepts `open`, `close` and `toggle`.

#### Scenario: Keyboard binding

- **WHEN** the user runs `omarchy-shell sergey-tihon.mygear toggle`
- **THEN** the popup opens or closes
