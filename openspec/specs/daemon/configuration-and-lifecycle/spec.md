# Configuration and lifecycle Specification

## Purpose

Defines how `mygeard` finds and validates its configuration, protects private state and identity, and stops.

## Requirements

### Requirement: Configuration selection

The daemon SHALL read `--config PATH`, otherwise `$XDG_CONFIG_HOME/mygear/config.toml` or `~/.config/mygear/config.toml`. A missing default file means safe defaults; a missing explicit file MUST fail startup.

#### Scenario: No default file

- **WHEN** no configuration exists and none was selected
- **THEN** the daemon starts with defaults

#### Scenario: Missing explicit file

- **WHEN** `--config` names a missing file
- **THEN** startup fails

### Requirement: Strict configuration

Configuration SHALL be at most 64 KiB of TOML, and unknown server or plugin fields MUST fail startup. Relative paths resolve beside the file and only a leading `~/` is expanded.

#### Scenario: Unknown field

- **WHEN** the file contains an unrecognised section or field
- **THEN** startup fails with a message that does not echo its content

### Requirement: Driver directory selection

The driver directory SHALL default to `$XDG_DATA_HOME/mygear/drivers` or `~/.local/share/mygear/drivers`. A missing default directory means an empty catalog; a missing or unreadable explicit directory MUST fail startup.

#### Scenario: No drivers installed

- **WHEN** the default directory does not exist
- **THEN** the daemon runs with no devices and performs no hardware access

### Requirement: Bounded package settings

`plugins.settings.<id>` SHALL be a plain table with depth at most 8, 2048 values per package, 1024-character strings and 128-character keys, for at most 16 packages. Settings MUST NOT be logged or exposed to clients.

#### Scenario: Setting exceeds a limit

- **WHEN** a settings table is too deep or too large
- **THEN** startup fails

### Requirement: Private state and identity

State SHALL default to `$XDG_STATE_HOME/mygear` or `~/.local/state/mygear` and live in a 0700 directory with 0600 files: a lock held for the process lifetime and a canonical UUID-v4 node ID created atomically. Hardware state, EDID and secrets MUST NOT be persisted.

#### Scenario: Second daemon

- **WHEN** another process holds the lock
- **THEN** startup fails

#### Scenario: Corrupt node ID

- **WHEN** the stored node ID is invalid
- **THEN** startup fails and the ID is not regenerated

### Requirement: Bounded shutdown

On SIGINT or SIGTERM the daemon SHALL stop accepting work, revoke grants, drain started native operations and stop drivers within one shared five-second limit.

#### Scenario: Native work does not finish

- **WHEN** a started write outlasts the limit
- **THEN** the daemon reports an unknown outcome and does not claim the hardware was restored

## Reference

| Field                           | Default                                                            |
| ------------------------------- | ------------------------------------------------------------------ |
| `server.listen`                 | `127.0.0.1:24816`                                                  |
| `server.allowed_origins`        | empty                                                              |
| `server.name`                   | OS hostname                                                        |
| `server.state_dir`              | `$XDG_STATE_HOME/mygear` or `~/.local/state/mygear`                |
| `plugins.directory`             | `$XDG_DATA_HOME/mygear/drivers` or `~/.local/share/mygear/drivers` |
| `plugins.disabled`              | empty                                                              |
| `plugins.discovery_interval_ms` | 5000 (minimum 1000)                                                |
| `plugins.settings.<id>`         | empty table                                                        |

`deploy/config.example.toml` is a working example.
