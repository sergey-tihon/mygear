# Spec Delta

## MODIFIED Requirements

### Requirement: Configuration selection

The daemon SHALL read `--config PATH`, otherwise `$XDG_CONFIG_HOME/mygear/config.toml` or `~/.config/mygear/config.toml`. A missing default file means safe defaults; a missing explicit file MUST fail startup.

#### Scenario: No default file

- **WHEN** no configuration exists and none was selected
- **THEN** the daemon starts with defaults

#### Scenario: Missing explicit file

- **WHEN** `--config` names a missing file
- **THEN** startup fails

### Requirement: Driver directory selection

The driver directory SHALL default to `$XDG_DATA_HOME/mygear/drivers` or `~/.local/share/mygear/drivers`. A missing default directory means an empty catalog; a missing or unreadable explicit directory MUST fail startup.

#### Scenario: No drivers installed

- **WHEN** the default directory does not exist
- **THEN** the daemon runs with no devices and performs no hardware access

### Requirement: Private state and identity

State SHALL default to `$XDG_STATE_HOME/mygear` or `~/.local/state/mygear` and live in a 0700 directory with 0600 files: a lock held for the process lifetime and a canonical UUID-v4 node ID created atomically. Hardware state, EDID and secrets MUST NOT be persisted.

#### Scenario: Second daemon

- **WHEN** another process holds the lock
- **THEN** startup fails

#### Scenario: Corrupt node ID

- **WHEN** the stored node ID is invalid
- **THEN** startup fails and the ID is not regenerated
