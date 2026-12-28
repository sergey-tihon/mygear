# Driver packages Specification

## Purpose

Defines how installed Lua driver packages are discovered, validated, isolated, granted capabilities and restarted.

## Requirements

### Requirement: Drivers are external packages

All device behaviour, including generic brightness, SHALL come from installed packages. The host MUST NOT embed a driver, reserve a monitor slot or fall back to built-in brightness.

#### Scenario: BenQ package removed

- **WHEN** the specialized package is removed and the daemon restarted
- **THEN** installed generic Lua may claim the monitor and no host fallback is used

### Requirement: Startup catalog

The daemon SHALL load direct subdirectories of the driver directory at startup, except `plugins.disabled`, up to 16 packages, 1 MiB per package and 256 KiB per file. Sources and settings are frozen until the daemon restarts.

#### Scenario: Files edited while running

- **WHEN** a driver file changes on disk
- **THEN** behaviour is unchanged until the daemon restarts

#### Scenario: Disabled package

- **WHEN** a package is listed in `plugins.disabled`
- **THEN** it is reported `disabled` and its code does not run

### Requirement: Strict manifest

`plugin.json` SHALL contain exactly `apiVersion` (1), `id` (equal to the directory name), three-part `version`, relative `.lua` `entry`, `dependencies`, `supersedes`, `capabilities` and matching `permissions`, plus optional `inventory`. Unknown fields MUST be rejected.

#### Scenario: Mismatched ID

- **WHEN** the manifest ID differs from its directory name
- **THEN** the package is rejected and unrelated packages still load

### Requirement: Dependency resolution

Missing, disabled or cyclic dependencies and supersedes cycles SHALL disable the affected packages and their dependants only.

#### Scenario: Dependency disabled

- **WHEN** `generic-ddc` is disabled while `benq-rd280u` depends on it
- **THEN** `benq-rd280u` is not run and unrelated packages continue

### Requirement: Confined modules

`require` SHALL load only Lua modules in the package or a declared dependency. Absolute paths, `..`, symlinks, cycles, bytecode and native modules MUST be rejected.

#### Scenario: Path traversal

- **WHEN** a module name resolves outside its package
- **THEN** the load fails

### Requirement: Versioned capabilities

A package SHALL receive only the capabilities and permissions it declares. An unavailable capability, unsupported version or invalid permission MUST be a visible package error. No shell, filesystem, network or FFI capability exists.

#### Scenario: Unsupported version

- **WHEN** a package requests a capability version the host lacks
- **THEN** the package reports an error and gets no substitute

#### Scenario: Lazy native access

- **WHEN** no enabled package requests DDC
- **THEN** the DDC backend is not started

### Requirement: Inventory selectors

A manifest may declare `inventory.generic` and at most 16 USB (four lowercase hex digit vendor and product IDs) and Bluetooth (name prefix of at most 64 characters) selectors with role `monitor-companion` or `device`. Selectors SHALL only annotate inventory.

#### Scenario: Selector matches a device

- **WHEN** a USB selector matches connected hardware
- **THEN** inventory is annotated and discovery, ownership and write access are unaffected

### Requirement: Manual driver restart

A restart SHALL replace the driver and every package connected to it by dependencies, using the frozen sources and settings, only after their work has drained and runtimes stopped.

#### Scenario: Healthy restart

- **WHEN** a restarted driver returns online
- **THEN** the call returns the current snapshot

#### Scenario: Unsafe stop

- **WHEN** a runtime cannot be confirmed stopped
- **THEN** no replacement starts and further restarts of that set are refused until the daemon restarts

#### Scenario: Unknown driver

- **WHEN** the ID is not in the catalog
- **THEN** the result is `unknown_driver`

## Reference

### Manifest

```text
apiVersion: 1
id: string                 # ^[a-z][a-z0-9-]{0,63}$, equal to the directory name
version: string            # three numeric parts
entry: string              # relative .lua path
dependencies: string[]
supersedes: string[]
capabilities: { capabilityId: version }
permissions: { capabilityId: object }   # same keys as capabilities
inventory?: {
  generic?: boolean
  usb?: [{ vendorId, productId, role }]
  bluetooth?: [{ namePrefix, role }]
}
```

### Shipped packages

| Package       | Depends on and supersedes | Capability    | Spec                                                             |
| ------------- | ------------------------- | ------------- | ---------------------------------------------------------------- |
| `generic-ddc` | none                      | `ddc` 1       | [Generic DDC monitor](../../devices/generic-ddc-monitor/spec.md) |
| `benq-rd280u` | `generic-ddc`             | `ddc` 1       | [BenQ RD280U](../../devices/benq-rd280u/spec.md)                 |
| `ikea-idasen` | none                      | `bluetooth` 1 | [IKEA IDÅSEN](../../devices/ikea-idasen/spec.md)                 |

The manifests in `drivers/*/plugin.json` are the source of exact permissions.
