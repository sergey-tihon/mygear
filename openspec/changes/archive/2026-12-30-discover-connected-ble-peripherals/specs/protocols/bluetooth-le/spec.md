## ADDED Requirements

### Requirement: Optional connected Bluetooth discovery

A read-only package with at least one name prefix MAY declare one connected service UUID. On macOS, discovery SHALL also consider already-connected peripherals returned for that service whose names match the declaring scan's prefixes, without duplicating an endpoint. This selector MUST NOT widen GATT permissions or enable a write or notification permission.

#### Scenario: Connected device is not advertising

- **WHEN** a matching device is returned by macOS for the declared connected service but does not advertise
- **THEN** the driver can discover its opaque endpoint

#### Scenario: Another package scans without the connected selector

- **WHEN** another package's scan would match the name or service of a device found only by connected lookup
- **THEN** it does not receive the device without finding it through its own connected lookup or a real advertisement

#### Scenario: Unrelated connected device

- **WHEN** macOS returns a peripheral for the service but its name does not match the scan's name prefixes
- **THEN** connected lookup does not return it to the driver

### Requirement: Preserve existing Bluetooth links

On macOS the backend SHALL cancel only local attachments opened by the daemon. It MUST NOT cancel an existing local link it only borrowed. If a borrowed generation changes while the daemon is attaching, it SHALL release the resulting stale local attachment.

#### Scenario: Trial daemon shuts down

- **WHEN** the daemon shuts down after observing a peripheral
- **THEN** it requests cancellation only for an attachment made by this client, not for a link it used without calling connect
