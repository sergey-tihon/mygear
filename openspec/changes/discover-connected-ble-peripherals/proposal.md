# Proposal

## Why

On macOS, CoreBluetooth finds the already-connected immurok IK-1 via its Battery Service but did not see it in a passive scan. Synapsed currently depends on advertisements, so the trial driver never sees the device.

## What Changes

Allow read-only packages to opt into macOS connected-peripheral discovery by service and name. Enable it for the immurok IK-1 trial without expanding its characteristic permissions.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `protocols/bluetooth-le`: Optional connected discovery and preservation of pre-existing links.

## Impact

Bluetooth transport, Lua manifest parsing, and the source-only immurok package. No new dependencies, public client API changes or release packaging changes.
