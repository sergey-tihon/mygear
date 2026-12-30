# Product identity Specification

## Purpose

Separates the MyGear product and executable names from the identifiers used by drivers and on the wire.

## Requirements

### Requirement: Product and executable identity

User-facing surfaces SHALL use MyGear as the product name. Shipped command names SHALL be `gear` for the CLI and `mygeard` for the daemon, without legacy executable aliases. Branding MUST NOT change the local wire contract, Lua host contract, or existing driver, device and characteristic identifier rules.

#### Scenario: Installing and running MyGear

- **WHEN** a user installs a MyGear release
- **THEN** `gear --help` identifies the CLI and the user service runs `mygeard`
- **AND** an existing compatible Lua package can still be loaded under its original package ID

### Requirement: Shared product mark

The macOS app and menu bar, Stream Deck plugin, embedded dashboard icons, and Omarchy widget SHALL use variants of the same original MyGear mark. Compact monochrome variants MUST remain recognizable without relying on color.

#### Scenario: MyGear app icons

- **WHEN** a user sees the app bundle, menu-bar item, Stream Deck plugin, browser favicon, or Omarchy widget
- **THEN** its product icon shows the MyGear mark rather than the Synapsed mark

## Rationale

Use a single product name across clients and distinguish the interactive command from the background service. Keep driver and API identifiers independent of branding so that local integrations and Lua packages do not need to change when a product name changes.
