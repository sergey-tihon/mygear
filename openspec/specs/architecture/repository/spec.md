# Repository Specification

## Purpose

Fixes who owns what in the MyGear repository, which way dependencies point, what is supported and what counts as evidence.

## Requirements

### Requirement: One hardware owner

Only the daemon's native transports SHALL access controllable hardware. Clients MUST use the local API, and device policy MUST live in installed Lua drivers.

#### Scenario: New client

- **WHEN** a new user interface is added
- **THEN** it uses the shared client contract and contains no transport, register or device-specific code

#### Scenario: New device on an existing transport

- **WHEN** support for a device is added
- **THEN** it ships as a driver package without host or client changes

### Requirement: Dependency direction

Public API types SHALL NOT depend on native or driver code. Transports MUST NOT publish devices or know models, and clients MUST NOT depend on core, plugin or transport crates.

#### Scenario: Client build

- **WHEN** a client is built on a machine without native hardware libraries
- **THEN** the build does not need them, apart from the client's own UI platform

### Requirement: Reproducible workspaces

The repository SHALL have one root `Cargo.lock` and one root `package-lock.json`, both committed, with no nested lockfiles or alternative package managers. Only real, implemented components are workspace members.

#### Scenario: Dependency added

- **WHEN** a component gains a dependency
- **THEN** only the matching root lockfile changes

### Requirement: Supported platforms

The project SHALL claim support only for Apple Silicon macOS 12 or later and Linux x86_64. Stream Deck and tray are macOS-only and the Omarchy widget is Linux-only.

#### Scenario: Linux test run

- **WHEN** the workspace is tested on Linux
- **THEN** the macOS-only tray is excluded rather than replaced by a stub

### Requirement: Honest evidence

Reports SHALL distinguish hardware-free tests, no-device process checks, native UI checks and physical hardware checks. One class MUST NOT be presented as proof of another.

#### Scenario: Fixture passes

- **WHEN** a driver test passes against a fake transport
- **THEN** physical behaviour is still described as unverified

### Requirement: Reserved features

LAN access and discovery, Home Assistant, system metrics, agent integrations and security-login devices SHALL be described as unsupported until specified and implemented.

#### Scenario: Reader checks Home Assistant support

- **WHEN** the documentation mentions Home Assistant
- **THEN** it says the integration is not shipped

## Reference

![MyGear architecture](../mygear-architecture.svg)

### Ownership map

| Location                                                         | Responsibility                                                   | Spec                                                                                                                            |
| ---------------------------------------------------------------- | ---------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------- |
| `crates/mygear-api`                                              | Public data types and JSON Schema export                         | [characteristic model](../../protocols/characteristic-model/spec.md)                                                            |
| `crates/mygear-core`                                             | Registry, state publication, operation leases                    | [command transactions](../../daemon/command-transactions/spec.md)                                                               |
| `crates/mygear-ddc`                                              | macOS and Linux DDC/CI transport                                 | [DDC/CI](../../protocols/ddc-ci/spec.md)                                                                                        |
| `crates/mygear-bluetooth`                                        | macOS and Linux Bluetooth LE transport                           | [Bluetooth LE](../../protocols/bluetooth-le/spec.md)                                                                            |
| `crates/mygear-inventory`                                        | Passive hardware collectors and topology                         | [hardware inventory](../../daemon/hardware-inventory/spec.md)                                                                   |
| `crates/mygear-plugins`                                          | Package catalog, Lua runtimes, arbitration, capabilities         | [driver packages](../../daemon/driver-packages/spec.md), [driver runtime](../../daemon/driver-runtime/spec.md)                  |
| `crates/mygeard`                                                 | Daemon: configuration, HTTP/WebSocket server, logs, embedded web | [configuration and lifecycle](../../daemon/configuration-and-lifecycle/spec.md), [local API](../../protocols/local-api/spec.md) |
| `crates/mygear-client`, `packages/client`                        | Shared Rust and TypeScript clients                               | [client transport](../../protocols/client-transport/spec.md)                                                                    |
| `crates/gear`                                                    | Command-line client                                              | [CLI](../../apps/cli/spec.md)                                                                                                   |
| `apps/web`, `apps/streamdeck`, `apps/macos-tray`, `apps/omarchy` | User interfaces                                                  | [apps](../../apps)                                                                                                              |
| `drivers/*`                                                      | Installed Lua device policy                                      | [devices](../../devices)                                                                                                        |
| `deploy`, `scripts`                                              | Installers, service templates, build and release tooling         | [distribution](../../distribution)                                                                                              |

Dependencies point towards the API: core uses API; transports use core; plugins use API, core and the transport clients; the daemon composes them. Clients use only the API types and the shared clients.

The root npm workspaces are `packages/client`, `apps/web` and `apps/streamdeck`. `apps/omarchy` is outside the npm and Cargo workspaces, and its model tests run from the root `npm test`.

### Reserved features

| Area                     | Boundary for a future proposal                                                                                                                   |
| ------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------ |
| LAN access and discovery | Opt-in authenticated API with non-secret mDNS advertisements. No replication or federation.                                                      |
| Home Assistant           | `integrations/home-assistant`, using the same API after authenticated network access exists. No HAP bridge or MQTT adapter in the local release. |
| System metrics           | Read-only Rust capabilities with Lua drivers that declare metric characteristics.                                                                |
| Agents                   | `integrations/agents` skills that call the CLI, later possibly a stdio `gear mcp`. No separate privileged API.                                   |
| Security-login devices   | A driver only after a supported transport and exact model are verified. No credential extraction.                                                |
