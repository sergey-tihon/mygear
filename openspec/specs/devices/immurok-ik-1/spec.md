# immurok IK-1 Specification

## Purpose

Lets owners view the immurok IK-1 battery level in MyGear without integrating its authentication functions.

## Requirements

### Requirement: Explicit trial installation

The experimental package SHALL require manual installation from source. Default installers and release archives MUST NOT include it. Trial instructions MUST describe native BLE access and companion coexistence as unverified on any platform without physical evidence.

#### Scenario: Standard daemon installation

- **WHEN** a user installs MyGear from a release archive
- **THEN** no immurok driver is installed or loaded by default

### Requirement: Unique model selection

The driver SHALL select only the exact advertised name `immurok IK-1` and MUST NOT connect if more than one candidate matches. It MUST NOT accept settings.

#### Scenario: Unrelated peripheral

- **WHEN** only a different name advertises the standard Battery Service
- **THEN** the driver does not connect to it or publish it

#### Scenario: Two identical advertised names

- **WHEN** two visible endpoints have the exact advertised name
- **THEN** discovery reports `ambiguous_device` instead of picking an endpoint

### Requirement: Battery telemetry only

The driver SHALL publish only the read-only numeric characteristic `battery` on device `immurok-ik-1`. It SHALL report an integer percentage between 0 and 100 from the standard Battery Level read. It MUST NOT subscribe to events, write GATT characteristics, perform pairing or access the custom immurok services.

#### Scenario: Valid battery sample

- **WHEN** the selected IK-1 returns the single byte `0x64`
- **THEN** clients receive `100%` with no writable operation

#### Scenario: Malformed or unavailable sample

- **WHEN** a read fails or returns something other than one byte in the range 0 to 100
- **THEN** no new value is published; the observation is non-`ok` with the last valid value or null if none was observed

## Evidence

A [read-only Apple Silicon macOS trial](../../protocols/bluetooth-le/spec.md#evidence) confirmed a battery reading from an already-connected device. Linux battery reads and companion-app authentication remain unverified.
