# Driver runtime Specification

## Purpose

Defines the contract between Lua drivers and the host: discovery, device definitions, callbacks, observations, execution limits and fault isolation.

## Requirements

### Requirement: Configure and discover

A package entry SHALL return `configure`, which validates private settings and returns `discover` and optional `stop`. Configuration runs without hardware access. Discovery is read-only and returns devices or an error.

#### Scenario: Write during discovery

- **WHEN** discovery attempts a hardware write
- **THEN** the write is denied

#### Scenario: Discovery fails

- **WHEN** discovery returns an error
- **THEN** earlier declarations are retained as unavailable

#### Scenario: Nothing found

- **WHEN** discovery succeeds with no devices
- **THEN** only that driver's devices are removed

### Requirement: Device definitions

A definition SHALL contain `id`, `kind`, `label`, `endpoints`, `identityPolicy` (`slot` or `same`), `characteristics` and `onRefresh`, with optional `groups`, `pollIntervalMs`, `onStart`, `onWrite` and `onStop`. Each writable characteristic MUST bind its writes within package permissions.

#### Scenario: Binding outside permissions

- **WHEN** a characteristic binds a register the package may not write
- **THEN** the definition is rejected

### Requirement: Discovery and polling intervals

Discovery SHALL repeat every `plugins.discovery_interval_ms` (default 5000, minimum 1000) without overlap or catch-up bursts. A device poll interval MUST be at least 500 ms, and polling MUST run without connected clients.

#### Scenario: External change

- **WHEN** a monitor setting changes through its own menu while no client is connected
- **THEN** a later poll observes and publishes it

### Requirement: Complete observations

Activation and poll refreshes SHALL report every readable characteristic. A confirmation refresh receives the affected ID in `ctx.confirm` and MUST report it if readable; unreported characteristics then keep their state.

#### Scenario: One register fails

- **WHEN** one characteristic cannot be read during a poll
- **THEN** it is reported failed and the others stay current

### Requirement: Scoped timers and events

Timers (at least 500 ms, at most 32 per device), subscriptions and staged publications SHALL end when the device is retired. Publishing is allowed from start, refresh, timer and event callbacks and MUST be denied during a write.

#### Scenario: Device removed

- **WHEN** a device with a timer is retired
- **THEN** the timer no longer fires

#### Scenario: Unsupported event

- **WHEN** a driver subscribes to an event its capability does not provide
- **THEN** it receives `unsupported_operation`

### Requirement: Restricted environment

Drivers SHALL run in an allowlisted environment without `os`, `io`, `package`, `debug`, `load`, `dofile`, `loadfile`, `string.dump`, FFI or raw coroutine creation.

#### Scenario: Hidden library

- **WHEN** a driver accesses `os`
- **THEN** it is not available

### Requirement: Execution limits

Each runtime SHALL be limited to 16 MiB of memory and each callback to 1,000,000 sampled instructions, 100 ms of active Lua time and five seconds overall. After a violation, later capability calls and results MUST be refused even if Lua catches the error.

#### Scenario: Endless loop

- **WHEN** a callback loops without returning
- **THEN** it is stopped by a limit and the API stays responsive

### Requirement: Fault quarantine

An uncaught exception, exceeded limit or malformed result SHALL quarantine that package: grants are revoked, its observations become unavailable and it is not restarted automatically. Packages that depend on it, directly or indirectly, MUST be disabled no later than the next discovery. Unrelated packages MUST NOT be affected.

#### Scenario: One driver faults

- **WHEN** one package is quarantined
- **THEN** packages that do not depend on it keep publishing

#### Scenario: A dependency faults

- **WHEN** `generic-ddc` is quarantined while `benq-rd280u` depends on it
- **THEN** `benq-rd280u` is reported `disabled` with a dependency error and its device becomes unavailable

### Requirement: Trusted code boundary

Installed Lua SHALL be documented as trusted local code. Limits and quarantine MUST NOT be presented as isolation from hostile code.

#### Scenario: Non-yielding native execution

- **WHEN** code cannot be interrupted by the limits
- **THEN** documentation states that termination is not guaranteed

## Reference

### Entry point

```text
entry           -> { configure }
configure(settings) -> { discover, stop? }
discover(ctx)   -> { devices: DeviceDefinition[] } | { error }
```

### Device definition

```text
id, kind, label
endpoints: Endpoint[]
identityPolicy: "slot" | "same"
groups?: [{ id, label }]
characteristics: [{ id, label, group?, spec, access, writes }]
pollIntervalMs?: integer
onStart?(ctx)
onRefresh(ctx)                     -> { updates } | { error }
onWrite?(ctx, characteristicId, command) -> nil | { error }
onStop?(ctx)
```

`writes` maps a capability to its bindings: `{ ddc = { { code, changeMask } } }` or `{ bluetooth = { { characteristic } } }`. Read-only characteristics use an empty table.

An update is `{ id, status, value, error }`. `ctx.confirm` holds the affected characteristic ID for set, step and toggle, and is nil for invoke, activation and polling.

### Context

| Member                                                 | Use                                                             |
| ------------------------------------------------------ | --------------------------------------------------------------- |
| `ctx.capabilities.<id>`                                | Permitted native operations. They return `value, error`.        |
| `ctx.every(intervalMs, callback)`                      | Device-scoped timer                                             |
| `ctx.publish(updates)`                                 | Stages observations until the callback succeeds                 |
| `ctx.subscribe(capability, endpoint, event, callback)` | Capability events. DDC version 1 has none, so DDC drivers poll. |

Exchanged data is plain, at most 8 levels deep and without cycles or metatables.

Runtime faults are isolated by running each package in its own Lua state and thread. Instruction counting is sampled every 1000 instructions, so limits are approximate.
