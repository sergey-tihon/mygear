## ADDED Requirements

### Requirement: Optional connected Bluetooth discovery

A read-only package with at least one name prefix MAY declare one connected service UUID. On macOS, discovery SHALL also consider already-connected peripherals returned for that service whose names match the declaring scan's prefixes, without duplicating an endpoint. This selector MUST NOT widen GATT permissions or enable a write or notification permission.

#### Scenario: Connected device is not advertising

- **WHEN** a matching device is returned by macOS for the declared connected service but does not advertise
- **THEN** the driver can discover its opaque endpoint

#### Scenario: Unrelated connected device

- **WHEN** macOS returns a peripheral for the service but its name does not match the scan's name prefixes
- **THEN** connected lookup does not return it to the driver

### Requirement: Preserve existing Bluetooth links

On macOS the backend MUST NOT explicitly disconnect a pre-existing link retrieved for a read-only scan unless Synapsed opened and owns that link.

#### Scenario: Trial daemon shuts down

- **WHEN** the daemon shuts down after observing a peripheral on a retrieved link it did not open
- **THEN** the backend does not explicitly disconnect that link
