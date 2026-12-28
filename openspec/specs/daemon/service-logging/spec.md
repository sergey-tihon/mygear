# Service logging Specification

## Purpose

Gives users a short, safe record of daemon, driver and command activity without exposing private data.

## Requirements

### Requirement: Bounded recent logs

The daemon SHALL keep the latest 200 entries in memory and write entries to standard error. It MUST NOT keep its own log file or restore entries after a restart.

#### Scenario: More than 200 entries

- **WHEN** entry 201 is recorded
- **THEN** the oldest entry is no longer returned

### Requirement: Entry format

An entry SHALL have an increasing decimal ID, UTC timestamp, level (`debug`, `info`, `warn` or `error`), target of at most 128 characters and message of at most 256 without control characters.

#### Scenario: Long message

- **WHEN** a message is longer than 256 characters
- **THEN** it is shortened

### Requirement: Private data exclusion

Logs SHALL NOT contain settings, Lua source, request bodies, raw EDID, credentials or unreviewed messages from dependencies.

#### Scenario: Dependency error

- **WHEN** a dependency logs a message containing a path
- **THEN** a generic message is recorded instead

### Requirement: Command audit

The daemon SHALL log received, applied, failed and rejected commands with their target and operation. String values MUST be omitted.

#### Scenario: String command

- **WHEN** a string characteristic is set
- **THEN** the entry says that the value was omitted

#### Scenario: Unknown target

- **WHEN** a command names an undeclared device
- **THEN** the rejection is logged without the supplied ID

### Requirement: Driver activity

The daemon SHALL log driver state changes, using info for online or disabled, warning for disconnected or ambiguous and error for permission or driver errors, and SHALL log driver restarts.

#### Scenario: Driver disconnects

- **WHEN** an online driver becomes disconnected
- **THEN** one warning names the driver
