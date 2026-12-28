# Loopback only access Specification

## Purpose

Records why the service accepts loopback TCP only and why authentication and network access are deferred together (formerly ADR 0003).

## Requirements

### Requirement: No partial network mode

Network publication SHALL NOT be enabled by configuration, a plaintext token or a proxy option. It requires a new decision covering authentication, trust, confidentiality and discovery.

#### Scenario: Request for LAN access

- **WHEN** a user wants to reach the daemon from another machine
- **THEN** the current release offers no supported setting for it

### Requirement: Discovery grants no trust

Any future discovery mechanism SHALL advertise only non-secret data and MUST NOT authorize a caller by itself.

#### Scenario: Discovered node

- **WHEN** a future client discovers a node
- **THEN** it must still authenticate before reading or controlling devices

## Context

The local release needs a browser dashboard and several native clients. LAN exposure would add authentication, confidentiality, discovery and trust decisions that the local release does not need.

## Rationale

Loopback addresses keep remote machines out. Host and Origin checks separately stop hostile web pages from using the browser to reach the daemon.

### Alternatives rejected

- **Unix socket only:** browsers cannot connect to it, and standard `fetch` and `WebSocket` have no portable socket-path option.
- **Unix socket in addition to TCP:** TCP would stay open for the other clients, so this adds an access path without closing the gap.
- **Per-user token on TCP:** the release has no credential storage or login interface.

## Consequences

- Other users and processes on the same machine can reach the API. This is not OS-user authentication.
- Authentication must later cover local and remote callers together.
- Home Assistant waits for that work and must not get a parallel privileged endpoint.
