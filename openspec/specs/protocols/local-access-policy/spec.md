# Local access policy Specification

## Purpose

Restricts the daemon to loopback callers and protects local clients against hostile browser origins, without claiming OS-user authentication.

## Requirements

### Requirement: Loopback listener only

The daemon SHALL listen only on a literal loopback IP, by default `127.0.0.1:24816`. Wildcard and other addresses MUST be rejected at startup, and a failed bind MUST NOT switch ports.

#### Scenario: Wildcard address

- **WHEN** configuration sets `listen` to `0.0.0.0:24816`
- **THEN** startup fails

### Requirement: Host validation

Every request, including a WebSocket upgrade, SHALL carry exactly one Host naming the bound loopback address or `localhost` with the bound port.

#### Scenario: Foreign Host

- **WHEN** a request carries `Host: untrusted.example`
- **THEN** it is rejected with 403 before the route runs

### Requirement: Origin validation

A supplied Origin SHALL be the exact same origin or an entry in `server.allowed_origins`. `null`, wildcard and other origins MUST be rejected. An absent Origin is accepted for native clients.

#### Scenario: Hostile page

- **WHEN** a browser sends `Origin: https://untrusted.example` or `Origin: null`
- **THEN** the request or upgrade is rejected with 403

#### Scenario: Native client

- **WHEN** a request has a valid Host and no Origin
- **THEN** it is accepted

### Requirement: Allowed origins

Configuration SHALL accept at most 32 exact loopback HTTP or HTTPS origins. Listing an HTTPS origin MUST NOT enable TLS or network access.

#### Scenario: Non-loopback origin

- **WHEN** configuration lists a non-loopback or wildcard origin
- **THEN** startup fails

### Requirement: Local-only scope

The daemon SHALL NOT provide tokens, login, LAN discovery, remote endpoints or Home Assistant publication. Loopback access MUST be described as unauthenticated for other local users and processes.

#### Scenario: Token configured

- **WHEN** configuration contains a token or authentication field
- **THEN** startup fails because the field is unknown
