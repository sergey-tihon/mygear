# Tasks

## 1. Desk driver

- [x] 1.1 Test out-of-range set, step clamping, unknown settings and out-of-range readings; verify with `cargo test -p synapsed-plugins --test ikea_idasen`
- [x] 1.2 Test the 45-second movement limit, or record why the transport expiry test is sufficient

## 2. Installers

- [ ] 2.1 Test the Linux installer with a temporary HOME: preserved configuration, driver selection, unrelated drivers and custom XDG paths; verify it passes in CI
- [ ] 2.2 Test that the macOS installer rejects relative paths and an existing LaunchAgent; verify it passes in CI

## 3. Release and logging

- [x] 3.1 Test that `scripts/release.mjs` rejects missing, extra and corrupted assets
- [x] 3.2 Test that a rejected unknown target does not appear in the logs; verify with `cargo test -p synapsed`
