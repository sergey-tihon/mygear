# Proposal

## Why

Use **MyGear** as the product name and **`gear`** as the command users type. Make the rename consistent from source checkout through installed apps and release archives, without changing how drivers, devices or clients work.

## What Changes

- Brand the app surfaces and releases MyGear. Name the macOS menu-bar app `MyGear.app`, the background daemon `mygeard`, and the CLI `gear`.
- Replace the Synapsed logo with an original MyGear mark shared by the macOS app and menu bar, Stream Deck, dashboard icons, and Omarchy.
- Rename the repository slug, product-specific source paths, workspace packages, generated names, install and release tooling, active specs and contributor/user instructions. Keep generic folder and capability names.
- **BREAKING:** Switch CLI/daemon names, environment variables, default XDG paths, service definitions, macOS identifiers, Stream Deck bundle/action IDs and Omarchy plugin/IPC IDs to the MyGear namespace. No runtime aliases or automatic migration.
- Keep the README focused on installation and use, with a warning against concurrent hardware writers. Leave legacy files untouched; there is no automatic migration or legacy settings import.
- No website or domain, network publication/discovery, network-device support, Home Assistant integration, or changes to the loopback API or Lua driver contract.

## Capabilities

### New Capabilities

- `decisions/product-identity`: Define the names users, integrators and packagers can rely on, separately from stable protocol and driver identifiers.

### Modified Capabilities

- `apps/cli`: Ship the command as `gear`.
- `apps/macos-tray`: Use the MyGear app bundle and identifier.
- `apps/omarchy-widget`: Use `gear` and the new widget/IPC identity.
- `apps/stream-deck`: Use the MyGear plugin and action IDs and require an explicit rebind.
- `apps/web-dashboard`: Brand the embedded dashboard MyGear.
- `daemon/configuration-and-lifecycle`: Adopt `mygeard` and MyGear default directories.
- `distribution/release-packaging`: Use MyGear archive names and executable names.
- `distribution/service-installation`: Use new user service IDs and leave legacy installations untouched.
- `protocols/client-transport`: Adopt the MyGear endpoint environment variable and default client config path.

## Impact

Cargo and npm workspaces/lockfiles, shared clients and generated schema artifacts, all app surfaces, build/test/release scripts, Linux and macOS installers, GitHub links and release assets, active specs, and migration instructions. The hosted repository rename is a maintainer-coordinated operation, not a build action. The existing hardware/runtime behavior, local wire contract, driver package IDs, port and versions remain unchanged.
