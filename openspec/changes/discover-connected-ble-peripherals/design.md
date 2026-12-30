# Design

## Context

A passive CoreBluetooth probe on Apple Silicon found the connected IK-1 via service `0x180F` without receiving a matching advertisement. The pinned btleplug already exposes that lookup.

## Decisions

- Add optional `scan.connectedService` for read-only manifests with name prefixes. In the native macOS backend, retrieve against that service and apply the existing name filter before adding endpoints. Linux uses normal discovery only.
- Poll bounded connected lookups alongside the owner loop's requests, link events and repeat timers rather than awaiting them inside a request handler. Poll lookups before repeat ticks so a constantly overdue timer cannot starve discovery. The native backend stages all matches before caching any, so timing out mid-lookup cannot strand handles. Merge native identity through the same bounded endpoint cache, but return connected-only results just to the lookup that found them. btleplug's synthetic discovery events from retrieval are not advertisements. Do not query by hardware address or add a device-specific native path.
- CoreBluetooth may still need a client attachment for GATT after retrieving a system-connected peripheral. If the local client is disconnected, repeat the service lookup and require the same peripheral and borrowed generation before attaching. Retry discovery rather than opening a new connection from a stale retrieval. A successful native connect opens a local attachment owned by Synapsed, even if the system link is shared. Roll back stale completions and retain failed cleanup for shutdown. [CoreBluetooth cancellation](<https://developer.apple.com/documentation/corebluetooth/cbcentralmanager/cancelperipheralconnection(_:)>) releases this client's attachment, not another app's. A link used without a native connect remains borrowed. Keep the IK-1's exact model-name check and its one Battery Level read permission.

## Verification

Verify filtered discovery with fixtures, then restart the isolated trial and request the battery through `synapsectl`. A battery observation does not establish that authentication or all companion app behavior is unaffected.
