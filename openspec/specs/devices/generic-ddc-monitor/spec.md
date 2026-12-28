# Generic DDC monitor Specification

## Purpose

Controls the standard MCCS settings of one external DDC/CI monitor without vendor-specific probing.

## Requirements

### Requirement: Single monitor selection

The driver SHALL claim exactly one brightness-capable external monitor. Several candidates, or an access failure that could hide one, MUST prevent any claim.

#### Scenario: Two monitors

- **WHEN** two brightness-capable monitors are connected
- **THEN** the driver reports `ambiguous_device` and publishes no controllable monitor

#### Scenario: Denied bus

- **WHEN** an eligible bus is denied
- **THEN** selection fails with that error

### Requirement: Standard controls

Brightness SHALL always be published. Contrast, sharpness, color preset, RGB gain and black level, volume, mute, input source and read-only power mode are published when supported, under Picture, Color, Audio and System.

#### Scenario: Unsupported control

- **WHEN** an optional control stays unavailable after one retry
- **THEN** it is omitted and probed again in a later discovery

### Requirement: No vendor probing

The driver SHALL access only the standard registers declared in its manifest.

#### Scenario: Generic driver only

- **WHEN** only `generic-ddc` is installed
- **THEN** no BenQ-specific register is read or written

### Requirement: Range and step behaviour

Levels SHALL use the monitor's reported maximum and a step of `max(1, floor(maximum / 20))`. Commands use a fresh reading and steps clamp at the ends.

#### Scenario: Step past the maximum

- **WHEN** brightness is near maximum and a large positive step is sent
- **THEN** the target is the fresh maximum

### Requirement: Choice and mute behaviour

Enum steps SHALL follow declared option order and clamp at the ends. Writes to choice and mute controls MUST preserve the register's high byte.

#### Scenario: Unknown value

- **WHEN** the monitor reports a value outside the standard table
- **THEN** that characteristic reports an error and the driver keeps running

### Requirement: Replaceable slot

The driver SHALL publish `monitor` with the `slot` policy, poll every two seconds and accept only empty settings.

#### Scenario: Monitor replaced

- **WHEN** a different monitor is connected in place of the old one
- **THEN** it is controlled after fresh discovery and observation

## Reference

| Characteristic                                             | VCP              | Kind            | Group   |
| ---------------------------------------------------------- | ---------------- | --------------- | ------- |
| `brightness`                                               | 0x10             | number          | Picture |
| `contrast`                                                 | 0x12             | number          | Picture |
| `sharpness`                                                | 0x87             | number          | Picture |
| `color_preset`                                             | 0x14             | enum            | Picture |
| `red_gain`, `green_gain`, `blue_gain`                      | 0x16, 0x18, 0x1A | number          | Color   |
| `red_black_level`, `green_black_level`, `blue_black_level` | 0x6C, 0x6E, 0x70 | number          | Color   |
| `volume`                                                   | 0x62             | number          | Audio   |
| `mute`                                                     | 0x8D             | boolean         | Audio   |
| `input_source`                                             | 0x60             | enum            | System  |
| `power_mode`                                               | 0xD6             | enum, read-only | System  |

Enum options follow the MCCS standard tables in `drivers/generic-ddc/features.lua`. For mute, low byte 1 means muted and 2 means not muted. Changing the input source can switch the display away from this computer.

## Evidence

Behaviour is covered by hardware-free tests that run the real Lua driver on a fake transport. Physical writes are unverified.
