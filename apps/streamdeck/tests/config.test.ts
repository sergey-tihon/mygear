import { afterEach, describe, expect, it } from "vitest";
import { mkdtemp, mkdir, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import path from "node:path";
import { loadEndpoint } from "../src/config.js";

const roots: string[] = [];
async function configHome(contents?: string | Uint8Array): Promise<string> {
  const root = await mkdtemp(path.join(tmpdir(), "mygear-streamdeck-config-"));
  roots.push(root);
  const directory = path.join(root, "mygear");
  await mkdir(directory);
  if (contents !== undefined) await writeFile(path.join(directory, "client.toml"), contents);
  return root;
}
afterEach(async () => {
  await Promise.all(roots.splice(0).map((root) => rm(root, { recursive: true, force: true })));
});

describe("loadEndpoint", () => {
  it("normalizes the MyGear config endpoint and gives MYGEAR_ENDPOINT precedence", async () => {
    const env = { XDG_CONFIG_HOME: await configHome('endpoint = "http://localhost:24817/"') } as NodeJS.ProcessEnv;
    expect(await loadEndpoint(env)).toBe("http://localhost:24817");
    expect(await loadEndpoint({ ...env, MYGEAR_ENDPOINT: "http://localhost:24818/" })).toBe("http://localhost:24818");
  });

  it("ignores legacy client config and endpoint environment overrides", async () => {
    const home = await configHome();
    const legacy = path.join(home, "synapsed");
    await mkdir(legacy);
    await writeFile(path.join(legacy, "client.toml"), 'endpoint = "http://localhost:24817"');
    const env = { XDG_CONFIG_HOME: home, SYNAPSED_ENDPOINT: "http://localhost:24818" } as NodeJS.ProcessEnv;
    expect(await loadEndpoint(env)).toBe("http://127.0.0.1:24816");
  });

  it("uses the default endpoint when the config file is missing", async () => {
    const home = await configHome();
    expect(await loadEndpoint({ XDG_CONFIG_HOME: home } as NodeJS.ProcessEnv)).toBe("http://127.0.0.1:24816");
  });

  it("rejects files larger than 64 KiB", async () => {
    const home = await configHome(Buffer.alloc(64 * 1024 + 1, 0x20));
    await expect(loadEndpoint({ XDG_CONFIG_HOME: home } as NodeJS.ProcessEnv)).rejects.toThrow("exceeds 64 KiB");
  });

  it("rejects invalid TOML without exposing parser input", async () => {
    const home = await configHome('endpoint = "');
    await expect(loadEndpoint({ XDG_CONFIG_HOME: home } as NodeJS.ProcessEnv)).rejects.toThrow("not valid TOML");
  });

  it("rejects unknown client configuration keys", async () => {
    const home = await configHome('endpoint = "http://localhost:24817"\nsecret = "no"\n');
    await expect(loadEndpoint({ XDG_CONFIG_HOME: home } as NodeJS.ProcessEnv)).rejects.toThrow(
      "only a string endpoint",
    );
  });
});
