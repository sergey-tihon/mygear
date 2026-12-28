# CLI Specification

## Purpose

Lets users and scripts inspect and control published characteristics through `synapsectl`.

## Requirements

### Requirement: Commands

`synapsectl` SHALL provide `status`, `inventory`, `devices`, `get`, `set`, `step`, `toggle`, `invoke`, `watch [--changes]` and `logs [--follow]`. It MUST NOT start the daemon or offer raw hardware access.

#### Scenario: Negative step

- **WHEN** the user runs `synapsectl step monitor brightness -1`
- **THEN** -1 is treated as the step count

#### Scenario: Step out of range

- **WHEN** the step count is outside -100 to 100
- **THEN** it fails with usage exit code 2

### Requirement: Confirmed mutation output

A successful mutation SHALL print only the requested characteristic with its observed value and status.

#### Scenario: Coerced value

- **WHEN** the monitor settles on another value
- **THEN** the observed value is printed

### Requirement: JSON output

`--json` SHALL emit API-shaped JSON, with one object per line for `watch` and `logs --follow`. Diagnostics MUST go to standard error.

#### Scenario: Piped watch

- **WHEN** `synapsectl --json watch` is piped to a parser
- **THEN** standard output contains only snapshots, one per line

### Requirement: Inventory command

`synapsectl inventory` SHALL show each hardware source's state and the attached hardware as a tree. With `--json` it MUST print the inventory response as one JSON object.

#### Scenario: Human output

- **WHEN** the user runs `synapsectl inventory`
- **THEN** source states are listed, followed by nodes indented under their parents

#### Scenario: JSON output

- **WHEN** the user runs `synapsectl --json inventory`
- **THEN** standard output is one JSON inventory object

#### Scenario: Source not scanned

- **WHEN** no driver has started DDC
- **THEN** the DDC source is shown as not scanned and the command succeeds

### Requirement: Watch modes

`watch` SHALL print snapshots. `watch --changes` MUST print only live characteristic changes, with no initial snapshot or catch-up.

#### Scenario: No changes yet

- **WHEN** `watch --changes` connects and nothing changes
- **THEN** standard output stays empty

### Requirement: Reconnecting streams

`watch` and `logs --follow` SHALL reconnect after an ordinary disconnect and report stale state on standard error.

#### Scenario: Daemon restarts

- **WHEN** the daemon stops and returns during `watch`
- **THEN** the command reports the disconnect and resumes

### Requirement: Exit codes

Exit codes SHALL be 0 for success or Ctrl-C, 2 for usage or configuration errors and 1 for network, protocol, driver or command failures.

#### Scenario: Unknown device

- **WHEN** `get` names an unknown device
- **THEN** it exits with 1

## Reference

```text
synapsectl [--endpoint URL] [--client-config PATH] [--json] COMMAND

status
inventory
devices
get DEVICE CHARACTERISTIC
set DEVICE CHARACTERISTIC VALUE
step DEVICE CHARACTERISTIC STEPS
toggle DEVICE CHARACTERISTIC
invoke DEVICE CHARACTERISTIC
watch [--changes]
logs [--follow]
```
