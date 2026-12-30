# Spec Delta

## MODIFIED Requirements

### Requirement: Daemon archive

Each daemon archive SHALL contain `bin/mygeard`, `bin/gear`, all shipped driver folders, service templates, example configuration, README, contributor guide and specs, both licences and third-party notices. Linux archives also contain the Omarchy widget.

#### Scenario: Linux archive extracted

- **WHEN** a user extracts it on Linux
- **THEN** the included installer has everything it needs

### Requirement: Platform artifacts

Release artifact basenames SHALL begin with `MyGear-` and retain the version and platform suffixes. A release SHALL contain exactly the macOS arm64 and Linux x86_64 daemon archives, the macOS Stream Deck plugin and the macOS tray archive, each with a SHA-256 file.

#### Scenario: Extra or missing asset

- **WHEN** the collected files differ from that set
- **THEN** publication stops

#### Scenario: Checksum mismatch

- **WHEN** an artifact does not match its checksum
- **THEN** publication stops
