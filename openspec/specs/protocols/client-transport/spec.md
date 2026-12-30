# Client transport Specification

## Purpose

Gives every client the same endpoint rules, validation, ordering and reconnect behaviour when talking to the daemon.

## Requirements

### Requirement: Loopback endpoints only

Clients SHALL accept only an HTTP loopback origin without credentials, path, query or fragment, and MUST encode IDs in routes.

#### Scenario: Remote endpoint

- **WHEN** a client is configured with a LAN address
- **THEN** it is rejected and no request is sent

### Requirement: Endpoint configuration

The CLI SHALL use `--endpoint`, then `MYGEAR_ENDPOINT`, then `client.toml`, then the default. Stream Deck and tray skip the flag, the web uses its page origin and Omarchy uses its widget setting. The default client file is `$XDG_CONFIG_HOME/mygear/client.toml` or `~/.config/mygear/client.toml`; it MUST contain only `endpoint`.

#### Scenario: Token in client file

- **WHEN** `client.toml` contains another field
- **THEN** the client reports a configuration error

### Requirement: Validated responses

Clients SHALL validate responses and events before exposing them. An invalid protocol or denied policy MUST be shown as incompatible and stop reconnecting.

#### Scenario: Malformed snapshot

- **WHEN** the daemon sends an invalid snapshot
- **THEN** the client becomes incompatible without displaying the data

### Requirement: Connected means observed

A client SHALL report connected only after a valid first snapshot, which must arrive within five seconds. Requests time out after five seconds, except driver restart at 65 seconds.

#### Scenario: Socket opens silently

- **WHEN** the socket opens but no snapshot arrives
- **THEN** the client is not reported connected and the attempt times out

### Requirement: No state regression

Clients SHALL ignore older or equal revisions from the same instance and results from an obsolete instance or connection.

#### Scenario: Late command response

- **WHEN** an HTTP response arrives after a newer WebSocket snapshot
- **THEN** the newer state is kept

#### Scenario: Daemon restarted

- **WHEN** a new connection delivers another instance ID
- **THEN** cached state and log ordering are reset

### Requirement: Shared demand-driven subscription

The TypeScript client SHALL open one socket for all subscribers, give late subscribers the cached state and close it when the last one leaves.

#### Scenario: Last subscriber leaves

- **WHEN** no subscriber remains
- **THEN** the socket, timers and owned requests are cancelled and no callback fires

### Requirement: Reconnection

After an ordinary disconnect, clients SHALL keep values marked stale and retry after 1, 2, 4, 8 and then 10 seconds while still needed. Commands MUST NOT be replayed.

#### Scenario: Command times out

- **WHEN** a mutation times out
- **THEN** the client reports failure and does not resend it

### Requirement: Whole-value parsing

Clients SHALL parse complete finite numbers, exact `true` or `false`, exact enum values and literal strings, including an explicit empty string.

#### Scenario: Trailing text

- **WHEN** the user enters `12abc` for a number
- **THEN** it is rejected and not parsed as 12
