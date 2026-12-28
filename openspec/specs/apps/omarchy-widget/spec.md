# Omarchy widget Specification

## Purpose

Provides device controls in the Omarchy bar on Linux through the installed command-line client.

## Requirements

### Requirement: CLI-based client

The widget SHALL use the installed `synapsectl` with fixed arguments and no shell. It MUST NOT open its own daemon connection, start the daemon or access hardware.

#### Scenario: Widget starts

- **WHEN** a valid endpoint is configured
- **THEN** it follows snapshots from `synapsectl --json watch`

### Requirement: Connection states

The widget SHALL distinguish Connecting, Online, Offline with stale values, unavailable `synapsectl` and an invalid endpoint. Ambiguous, permission-denied and failed drivers MUST activate the bar indicator.

#### Scenario: CLI missing

- **WHEN** `synapsectl` is not installed
- **THEN** the widget says it is unavailable

#### Scenario: Offline

- **WHEN** the daemon disconnects
- **THEN** last values are marked stale and controls are disabled

### Requirement: Metadata-driven controls

Bounded numbers SHALL use a slider that sends `set` on release. Wheel and steppers send signed steps, booleans toggle, enums with up to four options show choices and larger ones a stepper, and actions invoke.

#### Scenario: Slider moved

- **WHEN** the user drags a slider
- **THEN** one command is sent on release

#### Scenario: Value unsuited to the bar

- **WHEN** a writable string is published
- **THEN** the widget links to its web editor

### Requirement: Opening and shortcuts

Left click SHALL toggle the popup and right click open the web UI. The IPC target `sergey-tihon.synapsed` accepts `open`, `close` and `toggle`.

#### Scenario: Keyboard binding

- **WHEN** the user runs `omarchy-shell sergey-tihon.synapsed toggle`
- **THEN** the popup opens or closes

## Reference

| Item                                   | Value                                                    |
| -------------------------------------- | -------------------------------------------------------- |
| Plugin ID                              | `sergey-tihon.synapsed`                                  |
| Setting                                | `endpoint`, default `http://127.0.0.1:24816`             |
| Accepted hosts                         | `127.0.0.1`, `localhost`, `[::1]`, with an explicit port |
| Restart delay after `synapsectl` exits | 5 seconds                                                |

The command-line client is used because the installed Quickshell does not provide WebSockets. Omarchy's own Display widget and brightness keys also write to the monitor and must not be used while Synapsed controls it.

## Evidence

`apps/omarchy/tests/model.test.mjs` covers endpoint checks, control selection, command arguments and formatting. The QML interface has no automated tests.
