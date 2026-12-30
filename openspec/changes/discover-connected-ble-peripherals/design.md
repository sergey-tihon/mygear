# Design

## Context

A passive CoreBluetooth probe on Apple Silicon found the connected IK-1 via service `0x180F` without receiving a matching advertisement. The pinned btleplug already exposes that lookup.

## Decisions

- Add optional `scan.connectedService` for read-only manifests with name prefixes. In the native macOS backend, retrieve against that service and apply the existing name filter before adding endpoints. Linux uses normal discovery only.
- Merge matching results by native identity through the same bounded endpoint cache. Do not query by hardware address or add a device-specific native path.
- CoreBluetooth may still need a client attachment for GATT after retrieving a system-connected peripheral. Attach only if the local state requires it, and suppress explicit disconnect of a retrieved connection that Synapsed does not own. Keep the IK-1's exact model-name check and its one Battery Level read permission.

## Verification

Verify filtered discovery with fixtures, then restart the isolated trial and request the battery through `synapsectl`. A battery observation does not establish that authentication or all companion app behavior is unaffected.
