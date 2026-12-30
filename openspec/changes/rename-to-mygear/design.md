# Design

## Context

Synapsed is currently named in workspace manifests, runtime paths, bundle identities, scripts, tests and docs. Several names are installation keys, not labels: changing a service label creates a different service, and changing a Stream Deck action UUID creates a different action. The rename must land coherently across producers and consumers.

## Goals / Non-Goals

- Use one product name, a short interactive command, and a distinct service executable. Keep generic folder names and existing architecture.
- Preserve the local HTTP/WebSocket routes, port, access checks, payload schemas, Lua APIs/capability names, driver folders/package IDs and device/characteristic identity rules. Keep release versions, tag format and platform support unchanged.
- No site/domain, new transport or integration, full UI restyle, automatic migration or compatibility shims.

## Decisions

### Naming map

| Surface                                           | Target                                                                                                                                                                                                   |
| ------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Product / hosted repo / suggested checkout folder | `MyGear` / `Sergey-Tihon/mygear` / `mygear/`                                                                                                                                                             |
| CLI / Cargo package and directory                 | `gear` / `crates/gear`                                                                                                                                                                                   |
| Daemon / Cargo package and directory              | `mygeard` / `crates/mygeard`                                                                                                                                                                             |
| Cargo libraries                                   | `mygear-{api,bluetooth,client,core,ddc,inventory,plugins}` for crate names and paths; corresponding `mygear_*` Rust imports                                                                              |
| npm root and packages                             | `mygear`, `@mygear/client`, `@mygear/web`, `@mygear/streamdeck`                                                                                                                                          |
| macOS menu bar                                    | Display name `MyGear`, refer to it in docs as the MyGear menu-bar app; `MyGear.app`, executable/package `mygear-macos-tray`, bundle ID `com.sergey-tihon.mygear.tray`                                    |
| macOS daemon                                      | Executable `mygeard`, embedded bundle ID `com.sergey-tihon.mygear.daemon`, LaunchAgent `com.sergey-tihon.mygear`                                                                                         |
| Linux user service                                | `mygeard.service`, including matching drop-in directory                                                                                                                                                  |
| Stream Deck                                       | `MyGear` plugin and category; `com.sergey-tihon.mygear.sdPlugin`, IDs `com.sergey-tihon.mygear`, `com.sergey-tihon.mygear.key`, `com.sergey-tihon.mygear.dial`; display action names remain Key and Dial |
| Omarchy                                           | `MyGear` widget; `sergey-tihon.mygear` for plugin ID, installed widget path's ID component and IPC target; invokes `gear` without a shell                                                                |
| Embedded web                                      | `MyGear` brand and page title; “MyGear dashboard” in prose, not a separately installed tool                                                                                                              |
| Config / data / state                             | `mygear/` under the resolved XDG roots; `config.toml`, `client.toml`, `drivers/` and `node-id` keep their leaf names                                                                                     |
| Environment                                       | `MYGEAR_ENDPOINT` for clients; `MYGEAR_WEB_DIR` for embedding the dashboard at build time                                                                                                                |
| Releases                                          | `MyGear-<version>-<target>.tar.gz`, `MyGear-<version>-macos-arm64.streamDeckPlugin`, `MyGear-<version>-macos-arm64-tray.tar.gz`, matching `.sha256` files, and `MyGear <tag>` release title              |

Keep `apps/macos-tray`, `apps/streamdeck`, `apps/omarchy`, `apps/web`, `packages/client`, `drivers`, `deploy`, `assets/brand` and the OpenSpec capability paths. Rename branded paths inside them where applicable, plus `openspec/specs/architecture/mygear-architecture.svg` and all links to it. Update name-bearing labels, accessible text and generated outputs. Preserve generic developer commands such as `npm run pack` and `npm run link`, and the `export-schema` tool name. Use `https://mygear.invalid/schema/…` for internal Ajv schema registration keys instead of `synapsed.local`; these are identifiers, not requests or a site. See the `decisions/product-identity` delta for the durable naming boundary.

### One mark, adapted to each surface

Replace the Synapsed mark with a new original MyGear symbol. Start with a simple gear-inspired silhouette or geometric G; select the artwork at implementation after reviewing it at real sizes. Use one recognizable shape with a color app tile and a simplified monochrome variant. The monochrome mark must work without text or color, with no fine detail that disappears in menu bars, favicons or widget icons. Keep functional indicators (for example power and stale state) distinct; no unrelated UI restyle.

Keep the vector sources in `assets/brand/` and use `scripts/brand.mjs` and the existing packaging flow to regenerate the macOS iconset and menu-bar template, Stream Deck marketplace/category/action images and branded Configure/Offline keys, dashboard favicon SVG/ICO and touch icon, and Omarchy `BrandGlyph.qml`. Make only the generator changes needed for the new mark and confirm the packaged `.app` includes the generated icon. Update any current documentation or diagram that displays the old mark. Check a 16 px preview, monochrome light/dark backgrounds, and packaged/native surfaces where available; `npm run brand:check` detects stale outputs, not visual legibility.

### Cut over rather than alias

Keeping old app/service identities would make the source rename easier but leave old namespaces in installs. Use a clean identity cutover: installers leave old data and services alone, and the README warns against starting a second hardware writer without providing an upgrade or rollback guide. Update tests and scripts with their targets; generate lockfiles, client artifacts and notices from their sources rather than patching built output. Update the primary specs' purpose/reference text and diagrams alongside the deltas without rewriting archived changes or dated evidence. Coordinate the in-flight BLE/driver/spec-coverage changes before renaming their source paths; preserve uncommitted work and never rewrite Git history.

## Risks / Trade-offs

- **Two hardware writers** → Warn users to stop other hardware writers and disable their automatic startup before starting `mygeard`, even if the processes use different ports. Remove obsolete Stream Deck plugins before using the new one; do not rely on port conflicts or state locks across differently named installs.
- **Lost identity, paths or bindings** → Back up and selectively copy config, installed custom drivers and only the persistent `node-id`; preserve permissions and old data, review relative/absolute paths and XDG overrides, and never copy lock/PID/log files. Stream Deck bindings and Omarchy settings/shortcuts need explicit reconfiguration. macOS may prompt again for Bluetooth access after the ID change; verify on the native surface rather than assuming old permission carries over.
- **`gear` may already exist on PATH** → Document checking `command -v gear` before installing and using a distinct install location or explicit path if necessary; do not overwrite unrelated executables.
- **Stale paths look like successful builds** → Verify clean staged archives, use locked builds and artifact-specific tests, and audit tracked old names. Treat migration examples, history and attributed upstream names as intentional exceptions, not as rename targets.

## Migration Plan

1. Prepare and validate the source rename together. Coordinate the hosted GitHub rename and clone URL updates as an explicit maintainer operation; update origin/workspaces as needed, and only move an inactive local checkout folder if desired. No automation changes the remote, moves a live checkout, publishes a release or enables a service.
2. Stop and disable any old service, stop any foreground daemon, and verify it has exited before using the new service. Close the old tray, remove old Stream Deck plugins and disable the old Omarchy widget where installed.
3. Back up old roots (respect actual XDG/custom paths). Copy only the needed parts into unused MyGear destinations: private daemon and endpoint config, compatible custom driver packages, and the original `node-id` if keeping the same installation identity. Review path overrides, change shell/app environment to `MYGEAR_ENDPOINT`, and update scripts using the old CLI. Leave old files untouched; do not copy credentials or logs into release artifacts.
4. Install and explicitly start MyGear. Verify `gear status` and the intended driver catalog. Re-add and bind Stream Deck actions, enable the new Omarchy ID and update its settings/shortcuts, and open `MyGear.app` if desired.
5. To roll back, stop and disable/unload MyGear, then restore the old app/plugin setup and start only the old service with its untouched config/state. Never run both daemons against the same hardware.
