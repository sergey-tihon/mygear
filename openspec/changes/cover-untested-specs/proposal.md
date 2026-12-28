# Proposal

## Why

Several specified safety behaviours were confirmed by reading the code but have no automated test, so a regression would go unnoticed. The desk driver and the installers matter most.

## What Changes

- Add hardware-free tests for existing requirements.
- No specified behaviour changes.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

None.

## Impact

`crates/synapsed-plugins/tests`, `crates/synapsed/tests`, `deploy`, `scripts`, CI.
