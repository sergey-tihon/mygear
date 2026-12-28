# DDC/CI Specification

## Purpose

Provides bounded, validated DDC/CI access to external displays on macOS and Linux without any monitor-specific policy.

## Requirements

### Requirement: Policy-free transport

The transport SHALL enumerate endpoints and perform requested register reads and writes only. It MUST NOT probe brightness on its own, choose models, interpret vendor registers or publish devices.

#### Scenario: Enumeration

- **WHEN** endpoints are scanned
- **THEN** no VCP register is read or written

### Requirement: Protocol validation

Requests and replies SHALL use DDC/CI framing with a 50 ms delay between request and reply and after a write. A reply with a wrong length, source, opcode, result, code or checksum MUST fail as `ddc_error`.

#### Scenario: Corrupted reply

- **WHEN** a reply has an invalid checksum
- **THEN** the read fails and no value is reported

### Requirement: Optional display identity

Identity SHALL be a digest of a validated base EDID tied to the selected endpoint. Missing EDID means unknown identity and MUST NOT disable generic control.

#### Scenario: EDID unavailable on macOS

- **WHEN** the private EDID symbol is absent or fails
- **THEN** generic brightness still works with unknown identity

### Requirement: Linux adapter eligibility

Linux SHALL skip known non-display adapters and those whose DRM connector reports `enabled` = `disabled`. Missing connector attributes leave an adapter eligible, and every endpoint requires a valid EDID.

#### Scenario: Eligible bus denied

- **WHEN** an eligible bus cannot be opened or read
- **THEN** the failure stays visible so a hidden monitor is not mistaken for uniqueness

### Requirement: Hyprland connector hint

In a Hyprland session, active outputs that map to exactly one DRM connector may override a conflicting `enabled` flag. If the bounded query fails or the mapping is ambiguous, the kernel policy SHALL apply.

#### Scenario: Active output marked disabled

- **WHEN** Hyprland reports DP-1 active, sysfs reports it disabled and the name is unique
- **THEN** the DP-1 bus becomes eligible, still subject to EDID validation

### Requirement: No privilege workarounds

The project SHALL NOT use forced I2C access, automatic sudo, world-writable devices or shell commands to reach displays.

#### Scenario: Permission missing

- **WHEN** the user cannot open a display bus
- **THEN** access is reported as denied and permissions are unchanged

### Requirement: Supported platforms

DDC support SHALL be claimed only for Apple Silicon macOS and Linux x86_64. Reliance on private macOS APIs and unverified hardware behaviour MUST be stated.

#### Scenario: Operating system change

- **WHEN** a macOS update breaks the private API
- **THEN** documentation already identifies this as a limit

## Reference

### Frames

Independent fixtures for brightness (VCP 0x10), in hexadecimal:

| Operation             | macOS               | Linux                  |
| --------------------- | ------------------- | ---------------------- |
| Get brightness        | `82 01 10 FD`       | `51 82 01 10 AC`       |
| Set brightness to 100 | `84 03 10 00 64 CC` | `51 84 03 10 00 64 CC` |

The device address is 0x37. On macOS the data address 0x51 is passed separately, so the Get checksum seed is 0x6E and the Set seed is 0x6E XOR 0x51. On Linux 0x51 is part of the payload and checksum.

A Get reply is exactly 11 bytes:

| Index | Content                              |
| ----- | ------------------------------------ |
| 0     | Source, 0x6E                         |
| 1     | Length, 0x88                         |
| 2     | Opcode, 0x02                         |
| 3     | Result, 0x00                         |
| 4     | Requested register                   |
| 5     | Register type                        |
| 6-7   | Maximum, big-endian                  |
| 8-9   | Current value, big-endian            |
| 10    | Checksum of bytes 0-9 with seed 0x50 |

### Display identity

Only the 128-byte base EDID is read. Its header and checksum are validated, then manufacturer, product code and the 0xFC product name are decoded. Identity is the SHA-256 digest of the block. On Linux the EDID is read from address 0x50.

### Platform notes

- **macOS:** uses the private IOKit `IOAVService` API on external displays. Registry IDs are valid only until reboot. The EDID function is looked up at run time and may be absent.
- **Linux:** uses `/dev/i2c-*`. Adapters whose names start with `SMBus`, `soc:i2cdsi`, `smu`, `mac-io` or `u4` are skipped.
- **Hyprland:** only output names and their disabled flag are used from the session's local socket. The query is limited to 250 ms and 64 KiB.

## Evidence

- Frame and EDID handling are covered by hardware-free fixtures.
- Read-only enumeration on real hardware is recorded in the [BenQ RD280U spec](../../devices/benq-rd280u/spec.md).
- EDID access on macOS 12 and behaviour on other Linux graphics hardware are unverified.
