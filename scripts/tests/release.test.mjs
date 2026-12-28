import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";

const root = dirname(dirname(dirname(fileURLToPath(import.meta.url))));
const version = `${JSON.parse(readFileSync(join(root, "package.json"), "utf8")).version}.0`;
const names = [
  `Synapsed-${version}-aarch64-apple-darwin.tar.gz`,
  `Synapsed-${version}-x86_64-unknown-linux-gnu.tar.gz`,
  `Synapsed-${version}-macos-arm64.streamDeckPlugin`,
  `Synapsed-${version}-macos-arm64-tray.tar.gz`,
];
function verify(t, change = () => {}, tag = `v${version}`) {
  const directory = mkdtempSync(join(tmpdir(), "synapsed-release-"));
  t.after(() => rmSync(directory, { recursive: true, force: true }));
  const assets = join(directory, "release-assets");
  mkdirSync(assets);
  for (const name of names) {
    writeFileSync(join(assets, name), `content of ${name}`);
    const hash = createHash("sha256").update(`content of ${name}`).digest("hex");
    writeFileSync(join(assets, `${name}.sha256`), `${hash}  ${name}\n`);
  }
  change(assets);
  return spawnSync(process.execPath, [join(root, "scripts/release.mjs"), tag], { cwd: directory, encoding: "utf8" });
}
function rejected(result, reason) {
  assert.notEqual(result.status, 0);
  assert.match(result.stderr, reason);
}

test("a complete release with matching checksums is accepted", (t) => {
  const result = verify(t);
  assert.equal(result.status, 0, result.stderr);
});
test("each missing artifact or checksum is rejected", (t) => {
  for (const name of names.flatMap((name) => [name, `${name}.sha256`]))
    rejected(
      verify(t, (assets) => rmSync(join(assets, name))),
      /must contain exactly/,
    );
});
test("an extra asset is rejected", (t) => {
  rejected(
    verify(t, (assets) => writeFileSync(join(assets, "extra.txt"), "")),
    /must contain exactly/,
  );
});
test("each corrupted artifact is rejected", (t) => {
  for (const name of names)
    rejected(
      verify(t, (assets) => writeFileSync(join(assets, name), "corrupted")),
      /checksum failed/,
    );
});
test("a tag for another version is rejected", (t) => {
  rejected(verify(t, undefined, "v99.0.0.0"), /must match/);
});
