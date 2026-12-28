# IKEA IDÅSEN Specification

## Purpose

Controls the height of one IKEA IDÅSEN desk over Bluetooth, with bounded movement and an explicit stop command.

## Requirements

### Requirement: Opt-in installation

The driver SHALL be installed only on explicit request and MUST be documented as unverified on a physical desk until such evidence is recorded.

#### Scenario: Default Linux installation

- **WHEN** the installer runs without `--idasen`
- **THEN** the desk driver is not installed

### Requirement: Unique desk selection

The driver SHALL control one matching desk. Its only setting is an optional `name` of 1 to 64 bytes that must equal the advertised name.

#### Scenario: Two desks without a name

- **WHEN** two matching desks are visible and `name` is not set
- **THEN** the driver reports `ambiguous_device` and publishes no desk

#### Scenario: Two desks with a name

- **WHEN** two desks are visible and `name` equals one of them
- **THEN** only that desk is published

#### Scenario: Unknown setting

- **WHEN** the settings contain another field
- **THEN** the driver configuration is rejected

### Requirement: Published desk controls

The driver SHALL publish device `desk` with writable `height` in centimetres (62 to 127, step 1, fractions allowed) and a `stop` action.

#### Scenario: Height outside the range

- **WHEN** the desk reports a height outside 62-127 cm
- **THEN** the reading is an error and is not clamped

### Requirement: Height commands

Set SHALL accept 62 to 127 cm. Step MUST start from a fresh reading and clamp to that range. A new target replaces any movement in progress.

#### Scenario: Set out of range

- **WHEN** height is set to 130
- **THEN** the command fails with `invalid_value` and the desk is not moved

#### Scenario: Already at the target

- **WHEN** the target is within 0.4 cm of the current height
- **THEN** an active movement is stopped and no new one starts

### Requirement: Movement is not completion

A successful height command SHALL mean that movement started. Clients see only observed heights while the desk moves.

#### Scenario: Long movement

- **WHEN** height is set from 72 to 110 cm
- **THEN** the command returns without waiting for 110 cm and later notifications update the height

### Requirement: Bounded movement

Movement SHALL end when the desk settles within 0.4 cm of its target, makes no progress for about two seconds, or reaches 45 seconds. Stop and abort writes MUST follow.

#### Scenario: Desk is blocked

- **WHEN** height stops changing before the target
- **THEN** movement commands end and the stop and abort writes are sent

#### Scenario: Driver restarts while moving

- **WHEN** the driver is restarted during a movement
- **THEN** the final writes finish before the replacement starts

### Requirement: Stop action

Invoking `stop` SHALL end movement commands and send the stop and abort writes, even when no movement is active.

#### Scenario: Stop during movement

- **WHEN** the user invokes `stop` while the desk moves
- **THEN** no further target writes are sent

## Reference

### Bluetooth interface

The scan service is `99fa0001-338a-1024-8a49-009c0215f78a`. Accepted name prefixes are `Desk`, `IDASEN` and `IDÅSEN`.

| ID          | Characteristic UUID                    | Access       | Payload                                                 |
| ----------- | -------------------------------------- | ------------ | ------------------------------------------------------- |
| `command`   | `99fa0002-338a-1024-8a49-009c0215f78a` | write        | Wake `FE 00`, stop `FF 00`                              |
| `height`    | `99fa0021-338a-1024-8a49-009c0215f78a` | read, notify | Little-endian height (16-bit) and signed speed (16-bit) |
| `reference` | `99fa0031-338a-1024-8a49-009c0215f78a` | write        | Little-endian target height, or abort `01 80`           |

Raw height is in 0.1 mm above 62 cm, so `cm = 62 + raw / 100`. For example, 110 cm is raw 4800, sent as `C0 12`.

### Movement

The driver sends wake, then stop, then repeats the target every 100 ms. The final writes are stop followed by abort. If the Bluetooth link is lost, the final writes cannot be delivered.

### Settings

```toml
[plugins.settings.ikea-idasen]
name = "Desk 1234"
```

## Evidence

Tested only with a fake Bluetooth backend. Physical desk movement, firmware stop behaviour, macOS permission prompts and BlueZ at run time are **unverified**. Watch the desk and keep its controls within reach during first use.
