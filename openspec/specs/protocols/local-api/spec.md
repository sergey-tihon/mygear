# Local API Specification

## Purpose

Defines the version 1 HTTP and WebSocket contract that every local client uses to read state, send commands and follow events.

## Requirements

### Requirement: Versioned routes

The daemon SHALL serve, under `/api/v1`, GET `status`, `inventory`, `devices`, `devices/{deviceId}`, `logs` and `events`, POST `devices/{deviceId}/characteristics/{characteristicId}` and POST `drivers/{driverId}/restart`. It MUST NOT offer a raw VCP route.

#### Scenario: Device list

- **WHEN** a client gets `/api/v1/devices`
- **THEN** it receives the current snapshot with `apiVersion` 1, node, revision, drivers and devices

#### Scenario: Unknown API path

- **WHEN** a client requests an unknown path under `/api`
- **THEN** it receives 404 and never the dashboard HTML

### Requirement: Node identity and revisions

Snapshot, status and device responses SHALL carry `node`, with a persistent UUID-v4 `nodeId` and a per-start UUID-v4 `instanceId`, and a decimal-string `revision` that increases only when exposed state changes. Identity MUST NOT derive from hardware identifiers.

#### Scenario: Daemon restart

- **WHEN** the daemon restarts
- **THEN** `nodeId` is unchanged and `instanceId` is new

#### Scenario: Numeric ordering

- **WHEN** revisions `9` and `10` are compared within one instance
- **THEN** `10` is newer

### Requirement: Log and inventory envelopes

A logs response SHALL carry `node` and `entries` without a revision. An inventory response SHALL carry `apiVersion`, `instanceId`, `generatedAt`, `sources` and `nodes`, without `nodeId` or a revision.

#### Scenario: Inventory from an earlier daemon process

- **WHEN** an inventory response arrives after the daemon restarted
- **THEN** the client can detect it by comparing `instanceId`, without needing a revision

#### Scenario: Logs response

- **WHEN** a client gets `/api/v1/logs`
- **THEN** a response without a revision is valid

### Requirement: Driver status visibility

Status and snapshots SHALL list every installed package, including failed and disabled ones, with state `disabled`, `online`, `disconnected`, `ambiguous`, `permission_denied` or `error` and any safe error.

#### Scenario: Invalid package

- **WHEN** a package fails validation
- **THEN** it is listed with its error and version `unknown` when unreadable, and other packages keep working

### Requirement: Command confirmation

A characteristic POST SHALL return the current snapshot only after the write was confirmed by an observation. Commands MUST be `application/json` and at most 16 KiB.

#### Scenario: Hardware coerces the value

- **WHEN** the hardware reads back a different valid value than requested
- **THEN** the response contains the read-back value

#### Scenario: Oversized or non-JSON command

- **WHEN** the body exceeds 16 KiB or has another content type
- **THEN** the command is rejected with `invalid_request`

### Requirement: Error envelope

Failures SHALL return `{error:{code,message}}` with a safe English message of at most 256 characters. Codes map to 400 invalid request, 403 forbidden Host or Origin, 404 unknown ID, 409 ambiguity or conflict, 422 unsupported operation or invalid value, 503 unavailable, permission, transport, plugin or busy, and 504 timeout.

#### Scenario: Unknown device

- **WHEN** a command targets an ID that is not declared
- **THEN** the response is 404

#### Scenario: Declared but unavailable device

- **WHEN** a command targets a declared device that is offline
- **THEN** the response is 503 `device_unavailable`

#### Scenario: Private details in a failure

- **WHEN** a native, configuration or plugin error occurs
- **THEN** the message exposes no source, settings, EDID, secret or request body

### Requirement: Event stream

`events` SHALL be a WebSocket with no authentication frame. It MUST send the current snapshot immediately, then recent logs, then live `snapshot`, `log` and `characteristic_changed` events. Whole snapshots may coalesce.

#### Scenario: Connection without hardware

- **WHEN** a client connects while no driver is installed
- **THEN** it immediately receives a valid empty snapshot

#### Scenario: Client sends data

- **WHEN** a client sends a text or binary message
- **THEN** the stream closes with policy code 1008

### Requirement: Characteristic change events

A change event SHALL follow its snapshot and carry the device and characteristic IDs, new value, status, error, UTC timestamp and revision. It MUST be sent only for a characteristic that exists before and after and whose value, status or error changed.

#### Scenario: Characteristic added

- **WHEN** a device or characteristic appears or disappears
- **THEN** only the snapshot reports it

#### Scenario: Reconnect

- **WHEN** a client reconnects
- **THEN** earlier changes are not replayed

### Requirement: Stream health

Frames SHALL be capped at 1 MiB. The daemon MUST ping every 30 seconds and close when the previous pong is missing. A client that falls behind the log stream MUST be closed with 1013 rather than silently losing entries.

#### Scenario: Missing pong

- **WHEN** a client does not answer a ping before the next one is due
- **THEN** the connection is closed

### Requirement: Generated wire contract

Schemas, TypeScript types and validators SHALL be generated from the public API definitions, and a check MUST fail on drift. Validators MUST accept additional response fields and MUST NOT coerce, default or remove data.

#### Scenario: Drifted output

- **WHEN** checked-in generated files differ from regenerated output
- **THEN** `npm run api:check` fails and does not rewrite them

## Reference

### Routes

| Route                                                                | Response                                                      |
| -------------------------------------------------------------------- | ------------------------------------------------------------- |
| `GET /api/v1/status`                                                 | API version, node, revision, drivers, uptime in seconds       |
| `GET /api/v1/inventory`                                              | [Hardware inventory](../../daemon/hardware-inventory/spec.md) |
| `GET /api/v1/devices`                                                | Current snapshot                                              |
| `GET /api/v1/devices/{deviceId}`                                     | Node, revision and one device                                 |
| `POST /api/v1/devices/{deviceId}/characteristics/{characteristicId}` | Current snapshot after a confirmed command                    |
| `POST /api/v1/drivers/{driverId}/restart`                            | Current snapshot after the driver returns online              |
| `GET /api/v1/logs`                                                   | Node and recent log entries                                   |
| `GET /api/v1/events`                                                 | WebSocket event stream                                        |

### Error codes

| Status | Codes                                                                                                                       |
| ------ | --------------------------------------------------------------------------------------------------------------------------- |
| 400    | `invalid_request`                                                                                                           |
| 403    | `forbidden_origin`, `forbidden_host`                                                                                        |
| 404    | `unknown_device`, `unknown_driver`, `unknown_characteristic`                                                                |
| 409    | `ambiguous_device`, `driver_conflict`                                                                                       |
| 422    | `unsupported_operation`, `invalid_value`                                                                                    |
| 503    | `permission_denied`, `device_unavailable`, `ddc_error`, `bluetooth_error`, `plugin_error`, `unsupported_capability`, `busy` |
| 504    | `timeout`                                                                                                                   |

### Stream close codes

| Code | Meaning                                                    |
| ---- | ---------------------------------------------------------- |
| 1001 | Daemon shutdown or missing pong                            |
| 1008 | The client sent data on the read-only stream               |
| 1013 | The client fell behind the log stream and should reconnect |

The checked-in schemas are in `packages/client/schema`. `npm run api:generate` updates them.
