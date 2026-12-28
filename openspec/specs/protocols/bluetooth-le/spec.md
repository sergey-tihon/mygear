# Bluetooth LE Specification

## Purpose

Gives permitted drivers bounded Bluetooth LE access while keeping device policy and native addresses out of the transport.

## Requirements

### Requirement: Declared Bluetooth permissions

A package SHALL declare up to 8 scan services and 8 name prefixes (at least one filter in total), and 1 to 32 uniquely identified characteristics with `read`, `write` or `notify` access. Other access MUST be denied.

#### Scenario: Undeclared access

- **WHEN** a driver writes a characteristic declared only for reading
- **THEN** the write is denied

### Requirement: Private endpoints

Drivers SHALL receive only matching devices as opaque endpoints with a sanitized name. Bluetooth addresses and platform keys MUST NOT be exposed.

#### Scenario: Unrelated advertisement

- **WHEN** a nearby device does not match the filters
- **THEN** it is not returned

### Requirement: Non-blocking connection

Connecting SHALL report ready, pending or the previous attempt's failure without holding the driver until the link is established.

#### Scenario: First connection attempt

- **WHEN** a driver connects to a disconnected device
- **THEN** it receives pending and can retry in a later discovery

### Requirement: Bounded writes

A write payload SHALL be 1 to 512 bytes. Writes MUST occur only within a command or observation lease that permits them.

#### Scenario: Read-only operation

- **WHEN** a write is attempted from a read-only context
- **THEN** it is denied

### Requirement: Bounded repeated writes

A repeat SHALL run every 100 to 1000 ms for 1 to 60 seconds with up to four final writes. Final writes MUST run in order when it is stopped, expires or its grant is revoked.

#### Scenario: Grant revoked

- **WHEN** the owning device is retired during a repeat
- **THEN** repeating stops and the final writes run

#### Scenario: Link lost

- **WHEN** the device disconnects during a repeat
- **THEN** repeating stops and the final writes cannot be delivered

### Requirement: Notifications

A driver may subscribe only to characteristics it declared `notify`. A lost link SHALL deliver an error and end the subscription.

#### Scenario: Undeclared notification

- **WHEN** a driver subscribes without notify permission
- **THEN** it receives `unsupported_operation`

## Reference

### Driver operations

| Operation                                                                 | Result                                                            |
| ------------------------------------------------------------------------- | ----------------------------------------------------------------- |
| `enumerate()`                                                             | Matching endpoints and scan errors                                |
| `connect(endpoint)`                                                       | `true` when ready, `false` while pending, or the previous failure |
| `read(endpoint, id)`                                                      | Bytes                                                             |
| `write(endpoint, id, bytes)`                                              | Success or error                                                  |
| `start_repeat(endpoint, id, bytes, {intervalMs, maxDurationMs, finally})` | Starts a bounded repeated write                                   |
| `stop_repeat(endpoint)`                                                   | Stops it and runs its final writes                                |
| `ctx.subscribe("bluetooth", endpoint, id, callback)`                      | Notifications for a `notify` characteristic                       |

The capability is `bluetooth` version 1. Characteristic IDs in a package are at most 32 characters. Linux builds need the libdbus development files and the system needs BlueZ.

## Evidence

The transport is tested with a fake backend. macOS authorization prompts, BlueZ at run time and real devices are unverified.
