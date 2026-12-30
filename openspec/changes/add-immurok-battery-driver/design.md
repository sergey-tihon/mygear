# Design

## Context

The installed IDÅSEN package demonstrates the `bluetooth` v1 discovery, non-blocking connect and GATT read flow. No new capability is needed for Battery Level. The native backend calls connect and discovers services, and the Bluetooth owner disconnects tracked links on daemon shutdown. Absence of GATT writes does not prove that the official companion app will keep its link.

## Goals / Non-Goals

**Goals:** Use one manifest-scoped, read-only GATT characteristic and the existing observation and identity contracts.

**Non-Goals:** No new permissions or transports, no model-specific client code, and no fallback to proprietary status queries, pairing or companion IPC.

## Decisions

- **Narrow the scan by name.** Declare the upstream model name as the scan prefix, then compare the sanitized endpoint name exactly in Lua. The host combines service and prefix filters with OR, so listing the generic Battery Service as a scan filter would admit unrelated devices. The name is a telemetry selector, not authentication. Reject scan uncertainty and ambiguity before connecting.
- **Retain endpoint identity.** Select one endpoint and use the existing `same` identity policy instead of treating the public device ID as a slot that follows whichever unit is visible. A pending connection is not a successful observation; do not turn a transient reconnect into a fresh binding. A successful scan with no matches follows normal driver removal semantics.
- **Poll only Battery Level.** Use a 60-second refresh interval in addition to the initial observation. Validate the single-byte 0–100 sample and use normal failed-observation handling. Polling avoids a notification subscription; reading the custom status service would broaden access beyond battery telemetry.

### Bluetooth reference

| Attribute       | UUID     | Driver access  |
| --------------- | -------- | -------------- |
| Battery Service | `0x180F` | Container only |
| Battery Level   | `0x2A19` | Read only      |

Source: [upstream immurok protocol](https://github.com/immurok/immurok/blob/main/docs/protocol.md), which also documents the advertised name. Native read availability and companion coexistence are unverified on both target platforms.

## Risks / Trade-offs

- The platform may hide Battery Level, require pairing, or share a link that Synapsed can inadvertently drop. Fail without requesting pairing or using a fallback. Keep the driver source-only and stop the trial at the first sign of interference.
- Firmware may advertise a different name. Ignore it unless a later change documents and verifies that variant; do not broaden matching based on the Battery Service alone.

## Migration Plan

No migration or default installation. For a controlled trial, use an isolated config and driver directory with only this package, avoid running a second Synapsed hardware owner, and have a working alternate login before connecting. To roll back, stop the trial daemon and remove the manually installed package before restarting Synapsed. Do not edit the existing immurok pairing or login setup.
