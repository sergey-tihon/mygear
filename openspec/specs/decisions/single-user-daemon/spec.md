# Single user daemon Specification

## Purpose

Records why one user-level daemon owns the hardware while every interface is a separate client (formerly ADR 0001).

## Requirements

### Requirement: One shared service

One daemon per user SHALL own hardware access and state for all clients. Clients MUST NOT start the daemon or acquire hardware themselves.

#### Scenario: Client closes

- **WHEN** any client exits
- **THEN** the daemon and other clients continue

#### Scenario: Daemon not running

- **WHEN** a client starts without the daemon
- **THEN** it shows an offline state and does not start the daemon

### Requirement: Explicit deployment

Driver packages and the user service SHALL be installed by explicit user action. Builds MUST NOT install drivers or enable services.

#### Scenario: Local build

- **WHEN** a developer runs a build
- **THEN** nothing is written to the user's driver or service directories

## Context

Several local interfaces need the same confirmed device state. If each one accessed the monitor, they would compete as hardware writers and disagree about its state.

## Rationale

- One process can serialize writes, confirm them by readback and share the result with every client.
- A user service has the permissions the user already has. It needs no root process.
- The dashboard is static content embedded in the daemon, so there is no second Node service to install or secure.
- Drivers are deployed beside the binary rather than embedded, so removing a driver really removes its behaviour.

## Consequences

- Users install drivers and start the service themselves. No drivers means no devices.
- Other tools that write to the same monitor, such as `ddcutil` or vendor software, still conflict and must not be used at the same time.
- The Stream Deck plugin replaced an older plugin that wrote to hardware directly. The change is deliberately incompatible.
