# macOS tray Specification

## Purpose

The MyGear menu-bar app provides quick control of published characteristics from the macOS menu bar without owning the daemon or hardware.

## Requirements

### Requirement: Menu-bar client

The `MyGear.app` bundle SHALL display as MyGear, use bundle ID `com.sergey-tihon.mygear.tray`, and run as a menu-bar item with no window or Dock icon on Apple Silicon macOS. Quitting it MUST NOT stop the daemon.

#### Scenario: Quit Tray

- **WHEN** the user chooses Quit Tray
- **THEN** the menu item disappears and the daemon keeps running

### Requirement: Metadata-driven menu

The menu SHALL offer decrease and increase for stepped numbers, checked options for enums, Toggle for booleans and Invoke for actions. Read-only values show no command.

#### Scenario: Value that needs typing

- **WHEN** a characteristic is a writable string or a number without a step
- **THEN** the menu offers Edit in Web UI at that characteristic

### Requirement: Observed check marks

Check marks SHALL reflect observations only. Selecting an option MUST NOT leave it checked until confirmed.

#### Scenario: Command rejected

- **WHEN** the user selects an enum option and the command fails
- **THEN** the previously observed option remains checked

### Requirement: Revalidated commands

Before sending, the tray SHALL confirm that the target, metadata and status still match. An item from an outdated menu MUST NOT act on a new target.

#### Scenario: Device changed while menu open

- **WHEN** the device is replaced before the user clicks
- **THEN** no command is sent

### Requirement: Status and driver restart

The tray SHALL show Connecting, Online, Offline or Incompatible, flag driver problems and offer a restart for each driver.

#### Scenario: Offline

- **WHEN** the daemon stops
- **THEN** values are marked stale and commands are disabled

### Requirement: Unsigned distribution

The tray app SHALL be labelled unsigned and not notarized unless real signing credentials were used.

#### Scenario: Local package

- **WHEN** the tray is packaged without credentials
- **THEN** the output states that it is unsigned and not notarized

## Reference

- `MyGear.app` contains the `mygear-macos-tray` executable and uses bundle identifier `com.sergey-tihon.mygear.tray`.
- Native menu objects stay on the main thread, and network work runs on a separate worker.
- While a menu is open, the newest state is kept and applied when the menu closes.

## Evidence

Compilation and packaging do not prove menu behaviour. Full interaction with an open menu while devices change is unverified.
