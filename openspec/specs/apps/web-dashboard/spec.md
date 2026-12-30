# Web dashboard Specification

## Purpose

The MyGear dashboard is embedded in `mygeard` and provides a browser interface for state, controls, hardware topology, changes and logs.

## Requirements

### Requirement: Embedded dashboard

The daemon SHALL serve the built MyGear dashboard from its own binary, without Node, external files or a CDN. A missing asset MUST return 404 rather than the index page, and a build without web assets MUST fail.

#### Scenario: Relocated binary

- **WHEN** the binary runs from another directory without the repository
- **THEN** the dashboard loads

### Requirement: Pages

The dashboard SHALL provide Overview, Hardware, Devices, device controls, Events and Logs pages, using only the page's own origin.

#### Scenario: Loaded driver without a match

- **WHEN** a driver is online but published no device
- **THEN** the page says no matching device was discovered

### Requirement: Explicit editing

Controls SHALL follow metadata, and typed values are sent only on Apply. A slider MUST NOT send commands while dragged. Read-only characteristics have no editing control.

#### Scenario: Slider dragged

- **WHEN** the user moves a slider without applying
- **THEN** nothing is sent

#### Scenario: Invalid number

- **WHEN** the user applies text that is not a complete valid number
- **THEN** an error is shown and nothing is sent

### Requirement: Pending and stale state

A pending command SHALL disable only its characteristic. Offline or failed state MUST stay visible as stale and disable commands until a valid observation returns.

#### Scenario: Daemon goes offline

- **WHEN** the connection is lost
- **THEN** last values stay visible as stale and controls are disabled

### Requirement: Events and logs

Events SHALL list live characteristic changes and Logs SHALL list service logs with a level filter. Both are searchable and retain at most 200 entries.

#### Scenario: Filter logs

- **WHEN** the user selects Error on Logs
- **THEN** only error entries are shown and the choice is kept in the page address

### Requirement: Deep links

`#/devices/{device}?characteristic={characteristic}` SHALL open and focus that control with encoded IDs.

#### Scenario: Missing characteristic

- **WHEN** the linked characteristic does not exist
- **THEN** the page says so and selects no other one

### Requirement: Driver restart control

Overview SHALL let a connected user restart a driver and MUST show the resulting status or error.

#### Scenario: Restart fails

- **WHEN** the driver does not return online
- **THEN** the failure is displayed

### Requirement: Safe rendering

Values, labels and logs SHALL be rendered as text. The dashboard MUST NOT store credentials or offer a token form.

#### Scenario: Markup in a value

- **WHEN** a string value contains HTML
- **THEN** it is shown literally

## Reference

| Address                                              | Page                         |
| ---------------------------------------------------- | ---------------------------- |
| `#/`                                                 | Overview                     |
| `#/hardware?kind=&attach=&driver=&connected=&q=`     | Hardware, with filters       |
| `#/devices`                                          | Devices and driver discovery |
| `#/devices/{device}?characteristic={characteristic}` | Device controls              |
| `#/events`                                           | Characteristic changes       |
| `#/logs?level=`                                      | Service logs                 |

For development, Vite serves `http://localhost:3000` and proxies the API to `127.0.0.1:24816`. That origin must be listed in the development daemon's `allowed_origins`.
