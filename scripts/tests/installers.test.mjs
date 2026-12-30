// Runs the real installers against a temporary HOME. No service manager is contacted.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import {
  chmodSync,
  cpSync,
  existsSync,
  mkdirSync,
  mkdtempSync,
  readdirSync,
  readFileSync,
  rmSync,
  statSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";

const root = dirname(dirname(dirname(fileURLToPath(import.meta.url))));

function executable(path, body) {
  writeFileSync(path, `#!/bin/sh\n${body}\n`);
  chmodSync(path, 0o755);
}
function sandbox(t) {
  const directory = mkdtempSync(join(tmpdir(), "mygear-installer-"));
  t.after(() => rmSync(directory, { recursive: true, force: true }));
  const home = join(directory, "home");
  const stubs = join(directory, "stubs");
  const calls = join(directory, "calls");
  mkdirSync(home);
  mkdirSync(stubs);
  // Record, and never perform, service or privilege changes.
  for (const name of ["systemctl", "launchctl", "sudo", "omarchy", "chown", "chgrp"])
    executable(join(stubs, name), `printf '%s\\n' "${name} $*" >> "${calls}"`);
  executable(join(stubs, "id"), 'case "$1" in -u) echo 501 ;; -un) echo fixture ;; *) exit 2 ;; esac');
  executable(
    join(stubs, "chmod"),
    `if [ "$#" -eq 2 ]; then
  case "$2" in "${directory}/"*) exec /bin/chmod "$@" ;; esac
fi
printf '%s\\n' "chmod $*" >> "${calls}"
exit 1`,
  );
  const run = (script, args = [], env = {}) =>
    spawnSync("/bin/sh", [script, ...args], {
      encoding: "utf8",
      env: { HOME: home, PATH: `${stubs}:/usr/bin:/bin:/usr/sbin:/sbin`, ...env },
    });
  return {
    directory,
    home,
    stubs,
    run,
    calls: () => (existsSync(calls) ? readFileSync(calls, "utf8").trim().split("\n") : []),
  };
}
function linux(t) {
  const box = sandbox(t);
  // The script is portable shell; only its platform check needs the Linux name on macOS.
  executable(join(box.stubs, "uname"), "echo Linux");
  const archive = join(box.directory, "archive");
  mkdirSync(join(archive, "bin"), { recursive: true });
  for (const name of ["mygeard", "gear"]) executable(join(archive, "bin", name), "exit 0");
  for (const name of ["deploy", "drivers"]) cpSync(join(root, name), join(archive, name), { recursive: true });
  cpSync(join(root, "apps/omarchy"), join(archive, "omarchy"), { recursive: true });
  return {
    ...box,
    drivers: join(box.home, ".local/share/mygear/drivers"),
    config: join(box.home, ".config/mygear/config.toml"),
    install: (args, env) => box.run(join(archive, "deploy/systemd/install.sh"), args, env),
  };
}
function succeeded(result) {
  assert.equal(result.status, 0, result.stderr);
  return result;
}
function preserveLegacyFiles(home, extraFiles) {
  const paths = [
    ".local/bin/synapsed",
    ".local/bin/synapsectl",
    ".config/synapsed/config.toml",
    ".local/share/synapsed/drivers/legacy-only/driver.lua",
    ".local/state/synapsed/node-id",
    ...extraFiles,
  ];
  const files = paths.map((path) => ({
    path: join(home, path),
    contents: `legacy ${path}\n`,
    mode: path.startsWith(".local/bin/") ? 0o755 : 0o600,
  }));
  for (const { path, contents, mode } of files) {
    mkdirSync(dirname(path), { recursive: true });
    writeFileSync(path, contents, { mode });
    chmodSync(path, mode);
  }
  return () => {
    for (const { path, contents, mode } of files) {
      assert.equal(readFileSync(path, "utf8"), contents);
      assert.equal(statSync(path).mode & 0o777, mode);
    }
  };
}

test("Linux: installs MyGear separately from Synapsed and does not start either service", (t) => {
  const box = linux(t);
  const assertLegacyPreserved = preserveLegacyFiles(box.home, [
    ".config/systemd/user/synapsed.service",
    ".config/systemd/user/synapsed.service.d/10-xdg-paths.conf",
  ]);
  const result = succeeded(box.install());
  assertLegacyPreserved();
  assert.deepEqual(readdirSync(box.drivers).sort(), ["benq-rd280u", "generic-ddc"]);
  assert.ok(!existsSync(join(box.home, ".local/state/mygear")));
  for (const name of ["mygeard", "gear"])
    assert.equal(statSync(join(box.home, ".local/bin", name)).mode & 0o777, 0o755);
  const unit = join(box.home, ".config/systemd/user/mygeard.service");
  assert.match(readFileSync(unit, "utf8"), /^ExecStart=%h\/\.local\/bin\/mygeard$/m);
  assert.match(result.stdout, /service not started/);
  assert.match(result.stdout, /systemctl --user enable --now mygeard\.service/);
  assert.match(result.stdout, /Omarchy not detected/);
  assert.deepEqual(box.calls(), ["systemctl --user daemon-reload"]);
  assert.equal(readFileSync(box.config, "utf8"), readFileSync(join(root, "deploy/config.example.toml"), "utf8"));
  assert.equal(statSync(box.config).mode & 0o777, 0o600);
});

test("Linux: driver options", (t) => {
  const generic = linux(t);
  succeeded(generic.install(["--generic-only"]));
  assert.deepEqual(readdirSync(generic.drivers), ["generic-ddc"]);
  const desk = linux(t);
  succeeded(desk.install(["--idasen"]));
  assert.deepEqual(readdirSync(desk.drivers).sort(), ["benq-rd280u", "generic-ddc", "ikea-idasen"]);
  const unknown = linux(t);
  assert.equal(unknown.install(["--unknown"]).status, 2);
  assert.deepEqual(readdirSync(unknown.home), []);
});

test("Linux: upgrade keeps configuration and other drivers, and replaces selected ones", (t) => {
  const box = linux(t);
  mkdirSync(dirname(box.config), { recursive: true });
  writeFileSync(box.config, "# mine\n");
  for (const name of ["third-party", "benq-rd280u", "generic-ddc"]) {
    mkdirSync(join(box.drivers, name), { recursive: true });
    writeFileSync(join(box.drivers, name, "marker"), name);
  }
  const result = succeeded(box.install(["--generic-only"]));
  assert.match(result.stdout, /Kept existing/);
  assert.equal(readFileSync(box.config, "utf8"), "# mine\n");
  assert.equal(readFileSync(join(box.drivers, "third-party/marker"), "utf8"), "third-party");
  assert.deepEqual(readdirSync(join(box.drivers, "benq-rd280u")), ["marker"]);
  assert.ok(!existsSync(join(box.drivers, "generic-ddc/marker")));
  assert.ok(existsSync(join(box.drivers, "generic-ddc/driver.lua")));
});

test("Linux: custom XDG directories are used and persisted for the service", (t) => {
  const box = linux(t);
  const custom = (name) => join(box.directory, `custom ${name} 100%`);
  succeeded(
    box.install([], {
      XDG_CONFIG_HOME: custom("config"),
      XDG_DATA_HOME: custom("data"),
      XDG_STATE_HOME: custom("state"),
    }),
  );
  assert.ok(existsSync(join(custom("config"), "mygear/config.toml")));
  assert.ok(existsSync(join(custom("data"), "mygear/drivers/generic-ddc/plugin.json")));
  assert.ok(!existsSync(box.config));
  const units = join(box.home, ".config/systemd/user");
  assert.ok(existsSync(join(units, "mygeard.service")));
  const escaped = (name) => custom(name).replaceAll("%", "%%");
  assert.equal(
    readFileSync(join(units, "mygeard.service.d/10-xdg-paths.conf"), "utf8"),
    `[Service]\nEnvironment="XDG_CONFIG_HOME=${escaped("config")}"\nEnvironment="XDG_DATA_HOME=${escaped("data")}"\nEnvironment="XDG_STATE_HOME=${escaped("state")}"\n`,
  );
});

test("Linux: the Omarchy widget is installed only when detected and wanted, and is not enabled", (t) => {
  for (const [args, expected] of [
    [[], true],
    [["--no-omarchy"], false],
  ]) {
    const box = linux(t);
    const plugins = join(box.home, ".config/omarchy/plugins");
    const legacy = join(plugins, "sergey-tihon.synapsed/manifest.json");
    mkdirSync(dirname(legacy), { recursive: true });
    writeFileSync(legacy, "legacy widget");
    const result = succeeded(box.install(args));
    assert.equal(existsSync(join(plugins, "sergey-tihon.mygear/manifest.json")), expected);
    assert.equal(result.stdout.includes("omarchy plugin enable sergey-tihon.mygear"), expected);
    assert.equal(readFileSync(legacy, "utf8"), "legacy widget");
    assert.deepEqual(box.calls(), ["systemctl --user daemon-reload"]);
  }
});

test("Linux: root is refused before anything changes", (t) => {
  const box = linux(t);
  executable(join(box.stubs, "id"), "echo 0");
  const result = box.install();
  assert.equal(result.status, 1);
  assert.match(result.stderr, /not root/);
  assert.deepEqual(readdirSync(box.home), []);
  assert.deepEqual(box.calls(), []);
});

// The macOS installer needs plutil, so these run only on a real macOS host.
const macos = { skip: process.platform !== "darwin" && "requires macOS plutil" };
function mac(t) {
  const box = sandbox(t);
  const binary = join(box.directory, "mygeard");
  const config = join(box.directory, "config.toml");
  executable(binary, "exit 0");
  writeFileSync(config, "");
  const state = join(box.directory, "state");
  const output = join(box.directory, "agents/com.sergey-tihon.mygear.plist");
  return {
    ...box,
    binary,
    config,
    state,
    output,
    install: (args = [binary, config, state, output], env) =>
      box.run(join(root, "deploy/launchd/install.sh"), args, env),
  };
}

function launchAgent(path) {
  const json = succeeded(spawnSync("/usr/bin/plutil", ["-convert", "json", "-o", "-", path], { encoding: "utf8" }));
  return JSON.parse(json.stdout);
}

test("macOS: defaults to MyGear paths and leaves the Synapsed installation untouched", macos, (t) => {
  const box = sandbox(t);
  const assertLegacyPreserved = preserveLegacyFiles(box.home, ["Library/LaunchAgents/com.sergey-tihon.synapsed.plist"]);
  const binary = join(box.home, ".local/bin/mygeard");
  const config = join(box.home, ".config/mygear/config.toml");
  const state = join(box.home, ".local/state/mygear");
  const output = join(box.home, "Library/LaunchAgents/com.sergey-tihon.mygear.plist");
  const install = () => box.run(join(root, "deploy/launchd/install.sh"));
  executable(binary, "exit 0");
  assert.equal(install().status, 1);
  assert.ok(!existsSync(output));
  mkdirSync(dirname(config), { recursive: true });
  writeFileSync(config, "# MyGear config\n");
  assert.match(succeeded(install()).stdout, /service not started/);
  assertLegacyPreserved();
  assert.deepEqual(box.calls(), []);
  assert.equal(readFileSync(config, "utf8"), "# MyGear config\n");
  const agent = launchAgent(output);
  assert.equal(agent.Label, "com.sergey-tihon.mygear");
  assert.deepEqual(agent.ProgramArguments, [binary, "--config", config]);
  assert.deepEqual(agent.EnvironmentVariables, {
    XDG_CONFIG_HOME: join(box.home, ".config"),
    XDG_DATA_HOME: join(box.home, ".local/share"),
    XDG_STATE_HOME: join(box.home, ".local/state"),
  });
  assert.equal(agent.StandardOutPath, join(state, "daemon.stdout.log"));
  assert.equal(agent.StandardErrorPath, join(state, "daemon.stderr.log"));
  assert.equal(statSync(state).mode & 0o777, 0o700);
  assert.deepEqual(readdirSync(state), []);
});

test("macOS: persists XDG overrides and respects explicit paths without loading the LaunchAgent", macos, (t) => {
  const box = mac(t);
  const xdg = {
    XDG_CONFIG_HOME: join(box.directory, "custom config"),
    XDG_DATA_HOME: join(box.directory, "custom data"),
    XDG_STATE_HOME: join(box.directory, "custom state"),
  };
  assert.match(succeeded(box.install(undefined, xdg)).stdout, /service not started/);
  assert.deepEqual(box.calls(), []);
  const agent = launchAgent(box.output);
  assert.deepEqual(agent.ProgramArguments, [box.binary, "--config", box.config]);
  assert.deepEqual(agent.EnvironmentVariables, xdg);
  assert.equal(agent.StandardOutPath, join(box.state, "daemon.stdout.log"));
  assert.equal(agent.StandardErrorPath, join(box.state, "daemon.stderr.log"));
});

test("macOS: every relative path is rejected without writing", macos, (t) => {
  for (let index = 0; index < 4; index++) {
    const box = mac(t);
    const args = [box.binary, box.config, box.state, box.output];
    args[index] = "relative/path";
    const result = box.install(args);
    assert.equal(result.status, 2);
    assert.match(result.stderr, /must be absolute/);
    assert.ok(!existsSync(box.output));
    assert.ok(!existsSync(box.state));
  }
});

test("macOS: an existing LaunchAgent and missing prerequisites are refused", macos, (t) => {
  const existing = mac(t);
  mkdirSync(dirname(existing.output));
  writeFileSync(existing.output, "mine");
  const result = existing.install();
  assert.equal(result.status, 1);
  assert.match(result.stderr, /already exists/);
  assert.equal(readFileSync(existing.output, "utf8"), "mine");
  for (const missing of ["binary", "config"]) {
    const box = mac(t);
    rmSync(box[missing]);
    assert.equal(box.install().status, 1);
    assert.ok(!existsSync(box.output));
  }
});
