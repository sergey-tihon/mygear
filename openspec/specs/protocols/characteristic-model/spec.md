# Characteristic model Specification

## Purpose

Defines the device-neutral data that drivers publish and clients consume: devices, characteristics, typed values, commands and their limits.

## Requirements

### Requirement: Device-neutral declarations

Devices, kinds, groups and characteristics SHALL be data declared by installed drivers, not closed monitor or profile enums. Device, kind, group and characteristic IDs MUST match `^[a-z][a-z0-9_.-]{0,63}$`, and device IDs MUST be unique in a snapshot.

#### Scenario: New driver using existing capabilities

- **WHEN** a new driver package declares a previously unseen device kind
- **THEN** clients render and control it from metadata without a host or client rebuild

### Requirement: Typed characteristic metadata

Every characteristic SHALL declare exactly one spec kind: number (nullable finite ordered bounds, nullable positive step, integer flag, nullable unit), boolean, enum (non-empty unique value/label options), string (bounded maximum length) or action (no argument).

#### Scenario: Fractional metadata on an integer characteristic

- **WHEN** an integer number declares a fractional bound or step
- **THEN** the declaration is rejected

#### Scenario: No declared step

- **WHEN** a number declares no step
- **THEN** no step operation is offered and no default step is invented

### Requirement: Access consistency

Access SHALL be explicit `read`, `write` and `notify` flags. Notify MUST imply read. An action MUST be write-only and its value MUST be null.

#### Scenario: Notify without read

- **WHEN** a characteristic declares notify without read
- **THEN** the declaration is rejected

### Requirement: Observed values only

A value SHALL be the last hardware observation, or null before the first one. A failed reading MUST keep the prior value with status `unavailable` or `error`; a requested value MUST NOT be published as an observation.

#### Scenario: Failed refresh

- **WHEN** a readable characteristic fails to refresh after an earlier success
- **THEN** its prior value is retained with a non-`ok` status and an error

#### Scenario: Never observed

- **WHEN** the first read fails
- **THEN** the value stays null

### Requirement: Typed commands

Commands SHALL be `set{value}`, `step{steps}`, `toggle` or `invoke`, and unknown fields MUST be rejected. Steps MUST be an integer from -100 to 100. Set requires a writable non-action, step a writable enum or number with a step, toggle a writable boolean, and invoke an action.

#### Scenario: Inapplicable operation

- **WHEN** `toggle` is sent to a number
- **THEN** the command is rejected and nothing is written

#### Scenario: Value outside metadata

- **WHEN** `set` supplies a value of the wrong type or outside declared bounds
- **THEN** the command is rejected and nothing is written

#### Scenario: Zero steps

- **WHEN** `step` supplies 0
- **THEN** the command is valid and changes nothing

### Requirement: Characteristic groups

A device SHALL publish an ordered list of at most 16 `{id,label}` groups. When groups exist, every group MUST be used and every characteristic MUST name one; otherwise `groups` is empty and each `group` is null.

#### Scenario: Ungrouped characteristic on a grouped device

- **WHEN** a device declares groups but one characteristic names none
- **THEN** the declaration is rejected

### Requirement: Publication limits

Snapshots SHALL be limited to 512 KiB encoded, 16 drivers, 64 devices, 512 characteristics in total and 64 per device. Labels MUST be at most 128 characters, units 32, strings 1024, error messages 256 and enum options 32.

#### Scenario: Oversized report

- **WHEN** a driver report would make the snapshot exceed a limit
- **THEN** the whole report is rejected without partial publication or a revision change
