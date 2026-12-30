# Stream Deck Specification

## Purpose

The MyGear Stream Deck plugin lets keys and dials display and control any published characteristic through explicit user bindings.

## Requirements

### Requirement: Two generic actions

The MyGear plugin (`com.sergey-tihon.mygear`) SHALL provide Key (`com.sergey-tihon.mygear.key`) and Dial (`com.sergey-tihon.mygear.dial`) for Stream Deck 7.1 or later on macOS. It MUST NOT contain monitor-specific actions or access hardware.

#### Scenario: MoonHalo control

- **WHEN** the user wants to rotate brightness and press to toggle power
- **THEN** they configure a generic Dial with two characteristics of the same device

### Requirement: Explicit bindings

Settings SHALL store only selected device and characteristic IDs, typed commands and an optional title. An unbound action MUST show Configure and never choose a device itself.

#### Scenario: New action

- **WHEN** an action is added and not configured
- **THEN** it shows Configure and sends nothing

### Requirement: Safe dispatch

A command SHALL be sent only when connected, the device is online, the characteristic is `ok` and the command applies to current metadata.

#### Scenario: Bound device removed

- **WHEN** the saved device no longer exists
- **THEN** the action shows Missing, keeps its settings and sends nothing

#### Scenario: Incompatible binding

- **WHEN** the characteristic no longer supports the action
- **THEN** it shows Unsupported and sends nothing

### Requirement: Key behaviour

A key SHALL send its saved command. Newly selected characteristics default to step +1, toggle or invoke where supported. Read-only characteristics may be bound for display, and any writable value may use an explicit set.

#### Scenario: Display-only key

- **WHEN** a key is bound to ambient light and pressed
- **THEN** nothing is sent

### Requirement: Dial behaviour

Rotation SHALL send signed ticks, clockwise positive, clamped to -100..100, for enums and numbers with a step. Zero is ignored. Press uses an optional boolean or action on the same device.

#### Scenario: Counterclockwise turn

- **WHEN** the dial reports -3 ticks
- **THEN** `step` with -3 is sent

### Requirement: Observed display

Keys and dials SHALL show observed values, mark retained ones stale and derive dial ranges from metadata only. Pending requests MUST NOT be shown as values.

#### Scenario: No bounds

- **WHEN** a number has no bounds
- **THEN** no bar, minimum or maximum is shown

#### Scenario: Command fails

- **WHEN** a user command fails
- **THEN** an alert is shown once and later polls do not repeat it

### Requirement: Property inspector

The inspector SHALL obtain its catalog from the plugin, offer eligible characteristics by group, keep missing saved IDs visible and preserve unrelated settings. It MUST NOT connect to the daemon itself.

#### Scenario: Inspector opens

- **WHEN** the inspector opens for a configured action
- **THEN** saved settings are shown and not rewritten

#### Scenario: Compact width

- **WHEN** the inspector is narrow
- **THEN** it needs no horizontal scrolling

### Requirement: Subscription demand

Visible actions and an open inspector SHALL share one subscription, released when none remain.

#### Scenario: All actions hidden

- **WHEN** the last action disappears and no inspector is open
- **THEN** the subscription ends and late results are not rendered

### Requirement: Breaking cutover

Synapsed (`com.sergey-tihon.synapsed`) and Monitor Control (`com.sergey-tihon.streamdeck-monitor-control`) action IDs and settings SHALL NOT be aliased or migrated. Users are told to remove the old plugins, add MyGear Key or Dial, and bind them explicitly.

#### Scenario: Upgrade from Monitor Control

- **WHEN** the user installs the new plugin
- **THEN** documentation tells them to remove the old one so two writers do not run

#### Scenario: Upgrade from Synapsed

- **WHEN** a user installs MyGear with a Synapsed Key or Dial on an existing profile
- **THEN** the old binding does not transfer; a newly added MyGear action shows Configure until explicitly bound

## Reference

| Setting                                 | Key | Dial              |
| --------------------------------------- | --- | ----------------- |
| `deviceId`, `characteristicId`          | yes | yes, for rotation |
| `command`                               | yes | no                |
| `pressCharacteristicId`, `pressCommand` | no  | yes               |
| `title` (at most 64 characters)         | yes | yes               |

The inspector asks the plugin for `getCatalog` and receives a `catalog` message with connection state, devices and metadata.

The plugin runs on the Node.js 24 runtime supplied by Stream Deck, whatever version is used to build it. `streamdeck validate` does not check that the declared version is available.

## Evidence

Settings, command, rendering and inspector logic have automated tests. Physical key and dial input is unverified.
