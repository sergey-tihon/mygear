# Lua drivers over native capabilities Specification

## Purpose

Records why device behaviour is trusted Lua while Rust keeps native transports and safety enforcement (formerly ADR 0004).

## Requirements

### Requirement: Split of responsibility

Lua SHALL own discovery, declarations, polling and device semantics. Rust MUST own native handles, permissions, leases, validation, limits and publication.

#### Scenario: New register meaning

- **WHEN** a monitor needs a packed register interpreted
- **THEN** the change is made in its Lua driver

#### Scenario: New transport

- **WHEN** a device needs a transport the host lacks
- **THEN** a versioned Rust capability is added

### Requirement: No built-in fallback

When no driver claims a device, the host SHALL leave it uncontrolled.

#### Scenario: Driver quarantined

- **WHEN** the only driver for a monitor is quarantined
- **THEN** the monitor becomes unavailable and is not controlled by the host

### Requirement: Trust statement

Drivers SHALL be treated as trusted code. Running untrusted drivers MUST require a new decision that introduces supervised processes.

#### Scenario: Third-party driver

- **WHEN** a user considers a driver from an unknown source
- **THEN** documentation says it is trusted local code and not sandboxed

## Context

Device semantics change more often than transports and must not require rebuilding the host or clients. Native handles need strict ownership and ordering, and driver code can fail or hang.

## Rationale

- Lua keeps device policy readable, replaceable and deployable on its own.
- Rust enforces what a driver declared, so ordinary driver mistakes cannot write arbitrary registers.
- One runtime per package means a fault in one driver does not stop unrelated drivers. Drivers that depend on it are disabled.
- `supersedes` makes specialization explicit. Scores and load order would be guesses.

### Alternatives rejected

- **Device models in Rust:** every device would need a host release.
- **Built-in brightness fallback:** it would control hardware that no installed driver claimed.
- **Automatic restart after a fault:** a stuck driver could be respawned repeatedly.

## Consequences

- Memory, instruction and time limits contain ordinary faults but cannot stop hostile or non-yielding native execution.
- Adding a transport requires a real Rust implementation for each supported platform.
