# Hardware inventory Specification

## Purpose

Shows what hardware is attached to the machine as a sanitized, read-only tree, separately from controllable devices.

## Requirements

### Requirement: Passive collection

Inventory SHALL read existing operating-system records and the last completed DDC scan. It MUST NOT start DDC discovery, scan for Bluetooth devices or write hardware.

#### Scenario: DDC never started

- **WHEN** no driver has started DDC
- **THEN** the DDC source reports `not_scanned` and no scan starts

### Requirement: Independent sources

USB, Thunderbolt, DDC and Bluetooth SHALL each report `ok`, `not_scanned`, `unavailable`, `permission_denied`, `error` or `timeout`. Collection has a three-second deadline and results are cached for one second.

#### Scenario: One source is slow

- **WHEN** Bluetooth exceeds the deadline
- **THEN** it reports `timeout` and the other sources are returned

### Requirement: Bounded host tree

Inventory SHALL contain exactly one host root, at most 1024 nodes, valid parents and no cycles. Each parent edge MUST be marked `exact` or `inferred`, and an inferred edge MUST name its rule.

#### Scenario: Unplaced display

- **WHEN** a display has no known controller or connector
- **THEN** it appears under the host with `Display location unavailable` and no parent is fabricated

### Requirement: Inventory privacy

Responses SHALL use opaque node IDs and bounded labels. They MUST NOT contain native paths or keys, Bluetooth addresses, serial numbers or raw EDID. USB vendor and product IDs may be shown.

#### Scenario: Address in a device name

- **WHEN** a native label contains a Bluetooth address or device path
- **THEN** that part is redacted

### Requirement: Driver badges

A node SHALL be linked to a published device by its bound endpoint, or by a Bluetooth name that is unique on both sides where the platform has no exact key. Bindings take precedence over selectors, and the badge shows Generic or Specialized from the manifest.

#### Scenario: Duplicate names

- **WHEN** two paired devices share the bound device's name and no exact key exists
- **THEN** neither is linked

### Requirement: Monitor companion link

A `monitor-companion` USB device SHALL be placed under a display only when exactly one selector match and one DDC binding of that driver exist.

#### Scenario: Two matching hubs

- **WHEN** two USB devices match the selector
- **THEN** neither is moved under the monitor
