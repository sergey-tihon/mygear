# Tasks

## 1. Driver and hardware-free checks

- [x] 1.1 Add `drivers/immurok-ik-1/{plugin.json,driver.lua}` with only the Battery Level read permission. Use the existing fake-BLE plugin harness to verify no connect for an unrelated name or ambiguous matches, rejection of nonempty settings, pending/reconnect behavior, the public read-only characteristic, boundary values 0 and 100, rejection of malformed samples, and stale values on read failure. Assert the fixture records no writes or subscriptions.
- [x] 1.2 Add source-only trial and rollback instructions to `CONTRIBUTE.md`, including the connection risk and unverified platforms. Confirm that the archive driver allowlist and default installers exclude this package, and that no installer flag or shipped config enables it.
- [x] 1.3 Run `npm run format:check`, `npm test` and `openspec validate --all --strict`; record platform and results without treating fake-BLE tests as physical evidence.

## 2. No-device process check

- [x] 2.1 Run `npm run smoke` and verify normal daemon startup and operation with no immurok package installed. This does not exercise native BLE access.

## Native surfaces

- No app changes or native UI claims are planned. The fake-BLE snapshot is evidence only for the existing API contract.

## Physical hardware follow-up

- Before proposing release distribution, use a physical IK-1 on each target platform. With a working alternate login and the official app already connected, observe whether the standard Battery Level read succeeds and whether the companion app stays connected and functional during driver startup, polling, daemon shutdown and a subsequent restart. Stop on any interference; do not pair again, change credentials or write to the device from Synapsed. Record the platform, firmware version and outcome without private data. If hardware is unavailable, keep that platform unverified and the package source-only.
