# Release packaging Specification

## Purpose

Produces consistent, checksummed and honestly labelled MyGear release artifacts for the supported platforms.

## Requirements

### Requirement: Aligned versions

Packaging and release SHALL fail unless the npm, Rust, tray and Omarchy versions match and the Stream Deck version is the same value with `.0` appended.

#### Scenario: One version is stale

- **WHEN** the tray version differs from the npm version
- **THEN** packaging fails

### Requirement: Release tag

A release SHALL require a pushed tag equal to `v` plus the four-part version. Builds MUST NOT create or push tags.

#### Scenario: Tag mismatch

- **WHEN** tag `v0.2.0.0` is pushed while the version is 0.1.0
- **THEN** the release fails before publishing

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

### Requirement: Verified before publishing

Tests, no-device smoke checks and packaging SHALL succeed on both platforms before a release is published.

#### Scenario: Linux tests fail

- **WHEN** the Linux job fails
- **THEN** no release is published

### Requirement: Third-party notices

Notices SHALL list exactly the locked third-party dependencies, and an offline check MUST fail on drift.

#### Scenario: Dependency updated

- **WHEN** a lockfile changes without regenerating notices
- **THEN** `npm test` fails

### Requirement: Private data exclusion

Artifacts SHALL NOT contain home configuration, plugin logs, credentials or raw hardware dumps.

#### Scenario: Local plugin logs exist

- **WHEN** the Stream Deck plugin is packaged on a developer machine
- **THEN** its logs are not included

## Reference

For version 0.1.0 the tag is `v0.1.0.0` and the artifacts are:

- `MyGear-0.1.0.0-aarch64-apple-darwin.tar.gz`
- `MyGear-0.1.0.0-x86_64-unknown-linux-gnu.tar.gz`
- `MyGear-0.1.0.0-macos-arm64.streamDeckPlugin`
- `MyGear-0.1.0.0-macos-arm64-tray.tar.gz`

GitHub generates the release notes, so there is no maintained changelog.
