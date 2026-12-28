# Device neutral contract Specification

## Purpose

Records why clients share one metadata-driven characteristic contract instead of monitor-specific APIs (formerly ADR 0002).

## Requirements

### Requirement: Metadata over models

The public contract SHALL describe values and commands generically. It MUST NOT contain model-specific types, raw register access or driver-private bindings.

#### Scenario: Model-specific feature

- **WHEN** a driver supports a feature unique to one monitor
- **THEN** it is published as ordinary characteristics

### Requirement: Observation over intent

Every interface SHALL distinguish what was observed from what was requested and MUST NOT show a request as current state.

#### Scenario: Pending command

- **WHEN** a command is in progress
- **THEN** the interface shows it as pending beside the last observed value

### Requirement: Server-side relative commands

Relative changes SHALL be sent as signed steps and calculated from a fresh hardware reading, not by clients.

#### Scenario: Stale client

- **WHEN** a client with an outdated value sends step +1
- **THEN** the step applies to the fresh hardware value

## Context

Monitor-specific actions with integer values could not describe read-only sensors, fractional heights, text or actions, and each new device would have needed changes in every client.

## Rationale

- Typed metadata lets one client implementation render any device.
- Driver authors can ship new devices without coordinating client releases.
- Revisions and instance IDs let clients discard late responses instead of moving displayed state backwards.
- Generating schemas, types and validators from one definition prevents the Rust and TypeScript clients from drifting apart.

### Alternatives rejected

- **Raw register endpoint:** it would move hardware safety into every client.
- **Optimistic updates:** monitors coerce or ignore values, so a requested value is not evidence.
- **Automatic retries:** a timed-out write may already have changed the hardware.

## Consequences

- A command can fail after the hardware changed. Clients must wait for the next observation and not retry.
- Retained values are only useful when visibly marked stale.
