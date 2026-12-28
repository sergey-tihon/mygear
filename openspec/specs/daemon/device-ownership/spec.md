# Device ownership Specification

## Purpose

Decides which driver may control each physical endpoint and prevents writes when ownership or hardware identity is uncertain.

## Requirements

### Requirement: Explicit arbitration

On an overlapping endpoint, the owner SHALL be the one candidate whose manifest transitively supersedes every competitor. Load order, directory order and scores MUST NOT decide ownership.

#### Scenario: Specialized driver matches

- **WHEN** generic and BenQ drivers claim one monitor and BenQ supersedes generic
- **THEN** BenQ is the only driver given write access

#### Scenario: No single winner

- **WHEN** competing candidates do not supersede each other
- **THEN** the devices are unavailable with `driver_conflict` and nothing is written

### Requirement: All-or-nothing claims

A device using several endpoints SHALL own all of them or none.

#### Scenario: Partial win

- **WHEN** a device wins only one of its two endpoints
- **THEN** it receives no grant

### Requirement: Duplicate device IDs

Declarations with the same public ID on different endpoints SHALL conflict. One unavailable representative is published for diagnosis and no driver is granted ownership.

#### Scenario: Two drivers declare `monitor`

- **WHEN** the declarations refer to distinct endpoints
- **THEN** the published `monitor` is unavailable and both drivers report the conflict

### Requirement: Identity-bound reconnection

A `same` device SHALL be restored after reconnection only when the old and new hardware identities are present and equal. A `slot` device may rebind to a different unit after fresh discovery and observation.

#### Scenario: Changed or missing identity

- **WHEN** a `same` device reconnects with another or no identity
- **THEN** control is refused until the daemon restarts

### Requirement: Retire before transfer

Ownership SHALL move only after the previous owner's work has drained and its endpoint generation is retired. Stale endpoint references MUST be rejected.

#### Scenario: Recovery after quarantine

- **WHEN** another installed driver can handle a quarantined driver's device
- **THEN** it takes over only after drain, fresh discovery, arbitration and observation

### Requirement: Private hardware identifiers

Drivers and clients SHALL NOT receive native paths, pointers, addresses, serial numbers or raw EDID. A driver may receive an opaque identity digest.

#### Scenario: Endpoint enumeration

- **WHEN** a driver lists endpoints
- **THEN** it receives opaque tokens and sanitized descriptors
