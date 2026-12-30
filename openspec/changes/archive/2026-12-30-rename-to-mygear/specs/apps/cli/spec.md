# Spec Delta

## MODIFIED Requirements

### Requirement: Commands

`gear` SHALL provide `status`, `inventory`, `devices`, `get`, `set`, `step`, `toggle`, `invoke`, `watch [--changes]` and `logs [--follow]`. It MUST NOT start the daemon or offer raw hardware access.

#### Scenario: Negative step

- **WHEN** the user runs `gear step monitor brightness -1`
- **THEN** -1 is treated as the step count

#### Scenario: Step out of range

- **WHEN** the step count is outside -100 to 100
- **THEN** it fails with usage exit code 2

### Requirement: JSON output

`--json` SHALL emit API-shaped JSON, with one object per line for `watch` and `logs --follow`. Diagnostics MUST go to standard error.

#### Scenario: Piped watch

- **WHEN** `gear --json watch` is piped to a parser
- **THEN** standard output contains only snapshots, one per line

### Requirement: Inventory command

`gear inventory` SHALL show each hardware source's state and the attached hardware as a tree. With `--json` it MUST print the inventory response as one JSON object.

#### Scenario: Human output

- **WHEN** the user runs `gear inventory`
- **THEN** source states are listed, followed by nodes indented under their parents

#### Scenario: JSON output

- **WHEN** the user runs `gear --json inventory`
- **THEN** standard output is one JSON inventory object

#### Scenario: Source not scanned

- **WHEN** no driver has started DDC
- **THEN** the DDC source is shown as not scanned and the command succeeds
