# BenQ RD280U Specification

## Purpose

Adds verified BenQ RD280U eye-care, MoonHalo and ambient-light support while refusing hardware it does not recognise.

## Requirements

### Requirement: Fingerprint gate

The driver SHALL claim the monitor only when its name is absent or equals `BenQ RD280U` or `RD280U` (trimmed, case-insensitive) and VCP 0x19, 0xD7 and 0xD9 report maxima 5, 0x0231 and 0x070A. Standard contrast MUST also be readable.

#### Scenario: Different BenQ model

- **WHEN** the name or a maximum does not match
- **THEN** the driver makes no claim and the generic driver may control the monitor

#### Scenario: Contrast unsupported

- **WHEN** the three maxima match but contrast cannot be read
- **THEN** the driver makes no claim

#### Scenario: Unexpected hardware

- **WHEN** a fingerprint check fails
- **THEN** the check is not relaxed to accept it

### Requirement: Published controls

The driver SHALL publish the supported standard controls plus Low Blue Light (0-5), MoonHalo power, brightness (0-10), color temperature (0-7) and light mode (270° or 360°), and a read-only unitless ambient-light reading.

#### Scenario: Color temperature

- **WHEN** a client reads MoonHalo color temperature
- **THEN** it is a device level and is not labelled as Kelvin

### Requirement: Packed field preservation

A MoonHalo command SHALL change only its own field. Brightness and color temperature preserve each other, light mode preserves the low byte, and power preserves the high byte and bit 0.

#### Scenario: Brightness +1

- **WHEN** register 0xD9 reads 0x0305
- **THEN** 0x0306 is written

#### Scenario: Color temperature +1

- **WHEN** register 0xD9 reads 0x0305
- **THEN** 0x0405 is written

#### Scenario: Power off

- **WHEN** register 0xD7 reads 0x0131
- **THEN** 0x0111 is written

#### Scenario: Light mode +1

- **WHEN** register 0xD7 reads 0x0120
- **THEN** 0x0220 is written

### Requirement: Targeted no-ops

Setting power to its observed state SHALL write nothing, including when "on" is represented by 0x30.

#### Scenario: Already on

- **WHEN** power is set to true while the state is 0x30
- **THEN** the register is not normalized or written

### Requirement: Unknown packed states

An unsupported packed state SHALL be reported as an error and MUST block writes to that field.

#### Scenario: Unknown power nibble

- **WHEN** register 0xD7 has an unrecognised power state
- **THEN** power is not guessed and the command fails

### Requirement: Partial failures

A failed vendor register SHALL NOT make healthy standard controls stale.

#### Scenario: MoonHalo read fails

- **WHEN** register 0xD9 fails during a refresh
- **THEN** its two fields report errors and brightness stays current

### Requirement: Strict reconnection

The driver SHALL use the `same` identity policy and require no Display Pilot software.

#### Scenario: Reconnect without identity

- **WHEN** the monitor reconnects and its identity cannot be read
- **THEN** control is refused until the daemon restarts

### Requirement: Safe physical testing

Physical writes for testing SHALL be performed only after capturing exact prior values, including packed flags, with guaranteed restoration. Fixtures MUST NOT be reported as physical evidence.

#### Scenario: Restoration not guaranteed

- **WHEN** prior values cannot be captured or restored reliably
- **THEN** no physical write is performed

## Reference

### Vendor registers

| Characteristic               | VCP  | Bits that may change | Encoding                                      |
| ---------------------------- | ---- | -------------------- | --------------------------------------------- |
| `low_blue_light`             | 0x19 | 0xFFFF               | 0-5                                           |
| `moonhalo.power`             | 0xD7 | 0x00FE               | Low-byte upper nibble: 1 is off, 2 or 3 is on |
| `moonhalo.light_mode`        | 0xD7 | 0xFF00               | High byte: 1 is 270°, 2 is 360°               |
| `moonhalo.brightness`        | 0xD9 | 0x00FF               | Low byte, 0-10                                |
| `moonhalo.color_temperature` | 0xD9 | 0xFF00               | High byte, 0-7                                |
| `ambient_light`              | 0xE1 | read-only            | Unitless, 0-65535                             |

Changing power clears low bits 1-3 and keeps bit 0, which is why its mask is 0x00FE and not 0x00F0. Brightness and contrast appear in General with Low Blue Light. MoonHalo and Sensors are separate groups.

### Packed-field fixtures

These expected values come from the original Swift prototype and are independent of the Lua implementation.

| Operation                  | Before | After  |
| -------------------------- | ------ | ------ |
| Power toggle, on to off    | 0x0120 | 0x0110 |
| Power toggle, off to on    | 0x0110 | 0x0120 |
| Power toggle keeping bit 0 | 0x0131 | 0x0111 |
| Brightness +1              | 0x0305 | 0x0306 |
| Color temperature +1       | 0x0305 | 0x0405 |
| Light mode +1              | 0x0120 | 0x0220 |
| Light mode -1              | 0x0220 | 0x0120 |

### Inventory

The package declares USB device `0bda:1100` as the monitor's companion. It only places that hub under the display in the [hardware inventory](../../daemon/hardware-inventory/spec.md) and is not part of the fingerprint.

## Evidence

All records below are read-only. No physical write has been performed or verified.

| Date       | Host                   | Result                                                                                                                                                                                                                   |
| ---------- | ---------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| 2026-10-31 | macOS 26.7.1           | One endpoint found: manufacturer BNQ, product BenQ RD280U, identity available. The probe first reported false scan errors from unrelated registry nodes, which are now skipped.                                          |
| 2026-10-31 | Linux x86_64           | `ddcutil` read 0x10 `0x0064/0x0064`, 0x19 `0x0002/0x0005`, 0xD7 `0x0120/0x0231` and 0xD9 `0x0305/0x070A` (current/maximum). The daemon refused selection because AMDGPU buses 0-6 returned EIO. No device was published. |
| 2026-11-06 | Linux x86_64, Hyprland | sysfs reported DP-1 and DP-3 disabled while Hyprland reported DP-1 active. With the connector hint the daemon published the monitor with observed values.                                                                |

Still unverified: physical writes and restoration, macOS 12, other Linux or Hyprland systems, and detection of changes made in the monitor's own menu on real hardware.
