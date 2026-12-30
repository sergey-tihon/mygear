# Proposal

## Why

Owners of an immurok IK-1 should be able to check its battery in Synapsed without moving pairing or authentication out of the official immurok companion app. Upstream documents a standard BLE Battery Level characteristic, so the existing BLE read capability is a candidate for this narrow integration.

## What Changes

- Add an experimental, manually installed Lua package for the immurok IK-1. It reports one read-only battery percentage through the existing characteristic API and refuses ambiguous matches.
- Keep pairing, login, fingerprint events, approvals, signing, secrets and firmware updates out of Synapsed. The existing reservation on security-login integrations remains unchanged.
- Keep the package out of release archives and default installers in this change. Trial it from source; verify that reading and releasing the BLE connection do not disrupt the companion app before proposing release distribution.

## Capabilities

### New Capabilities

- `devices/immurok-ik-1`: Opt-in, read-only battery telemetry for the immurok IK-1.

### Modified Capabilities

None.

## Impact

Adds `drivers/immurok-ik-1/`, fake-BLE driver coverage and contributor trial instructions. No daemon API, client, native transport, installer or dependency changes are planned. On-device access and companion coexistence are unverified on Apple Silicon macOS and Linux x86_64.
