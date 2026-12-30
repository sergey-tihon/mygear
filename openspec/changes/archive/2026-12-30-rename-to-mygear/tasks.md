# Tasks

## 1. Rename the workspaces and runtime

- [x] 1.1 Coordinate the in-flight OpenSpec changes and local BLE edits before moving paths. Rename Cargo directories/packages, imports, dependency paths, binary targets, build-script variables, log targets and executable references in tests and scripts. Verify locked Cargo metadata resolves only the new packages, and `gear --help` and `mygeard --help` report the new command names.
- [x] 1.2 Rename npm workspaces, build orchestration, package imports and root lockfile entries. Update schema generator keys/errors and regenerate artifacts; verify `npm ci`, the workspace builds, `npm run api:check` and `npm run notices:check` with one root lockfile per tool. Do not change dependency versions or JSON wire shapes.
- [x] 1.3 Switch daemon/client defaults to `mygear/` XDG components and `MYGEAR_ENDPOINT` with the same precedence; align configuration examples and `CONTRIBUTE.md`. Test isolated XDG home/defaults, env/flag precedence, endpoint validation, retained `node-id`, and that old paths and the old endpoint variable are not read implicitly. Keep names and IDs used by the Lua contract unchanged and run the installed-driver fixtures.

## 2. Rename clients

- [x] 2.1 Update the Stream Deck bundle directory, manifest/category, action registrations, inspector settings/types, assets tooling and link/restart/watch scripts. Update user steps and verify Key/Dial registration, unbound Configure behavior, and manifest assets via the existing app tests and macOS `npm run validate`.
- [x] 2.2 Rename the macOS app and binary metadata, embedded daemon Info.plist identity, and user-facing tray text. Verify the tray build and staged `MyGear.app` bundle metadata, including `CFBundleExecutable` matching the actual file and the accessory/menu-bar settings remaining intact.
- [x] 2.3 Rename the Omarchy manifest and IPC target, references in the installer, and `gear` child invocations; change the widget docs and test the new fixed argument vectors and shortcut target. Rename the embedded dashboard title, labels, accessible names and source symbols; run web tests and verify the dashboard remains served by the daemon without a separate site/server.

- [x] 2.4 Design an original MyGear SVG mark with color and monochrome variants in `assets/brand/`. Review full-size and 16 px previews on light and dark backgrounds, then regenerate the app iconset, menu-bar template, Stream Deck icons and branded keys, browser/touch icons, and the Omarchy glyph with `npm run brand`. Verify `npm run brand:check`, the packaged app icon, and consistent silhouettes without obscuring functional indicators.

## 3. Rename installation and distribution

- [x] 3.1 Rename systemd unit and macOS LaunchAgent templates, installer destinations, XDG defaults and onboarding commands. Add isolated installer fixtures for the new service paths, XDG overrides and preservation of old files/config; verify no auto-enable, migration, or permissions changes to devices.
- [x] 3.2 Keep the README focused on installation: add the CLI PATH collision check and warnings against concurrent hardware writers and use of legacy Stream Deck actions. Verify it does not include a dedicated legacy upgrade or rollback section.
- [x] 3.3 Update pack/release scripts, CI artifact upload/download patterns, release title, checksum names and expected archive contents. Run release/installer tests and `npm run pack`; inspect archive names and contents, licenses, notices, templates, executables, platform-only clients, and absence of private data or old binaries. Keep versions/tag and unsigned-tray labels unchanged.
- [x] 3.4 Update repo links in source docs and package/widget metadata, `AGENTS.md`, canonical spec purpose/references and renamed architecture diagram. Keep generic folder names and archived or dated records unchanged. Verify links and ownership paths resolve against the intended tree, and audit tracked old names outside migration instructions/history for unintended leftovers.

## 4. Verify the cutover

- [x] 4.1 Hardware-free: run `openspec validate --all --strict`, `npm run format:check`, `npm run brand:check`, and `npm test` on supported CI platforms; report any unavailable target rather than claiming success there.
- [x] 4.2 No-device process: run `npm run smoke` and verify packaged `mygeard`/`gear` cooperate with temporary config/state, preserve loopback defaults (port 24816 in the default configuration) and serve the branded dashboard. Keep this evidence separate from native UI.
- [ ] 4.3 Native surfaces where available: check MyGear appears in the macOS menu bar, Stream Deck lists MyGear Key/Dial and a newly added action is unbound, and Omarchy can load the new plugin and toggle the popup by its new IPC name. Check the logo at native sizes on available surfaces. Report any platform or UI not exercised. Physical hardware: not required for this rename; do no physical writes and make no new compatibility claims.

## Workflow follow-up

- Coordinate the hosted GitHub repository rename to `Sergey-Tihon/mygear` with the maintainer, verify the release/code URLs once live, and update clones' `origin` if needed. No website/domain or automatic publication. A local checkout folder can be renamed manually with the checkout inactive.
