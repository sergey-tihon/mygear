import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import {
  DIAL_ACTION_UUID,
  KEY_ACTION_UUID,
  actionKind,
  customTitle,
  dialSettingsConform,
  isBinding,
  keyBinding,
  keySettingsConform,
  pressBinding,
  rotateBinding,
} from "../src/settings.js";

const binding = { deviceId: "monitor", characteristicId: "brightness" };

describe("action settings", () => {
  it("validates IDs, commands and title length while ignoring unknown settings", () => {
    expect(keySettingsConform({ deviceId: "monitor", command: { op: "set", value: 42 } })).toBe(true);
    expect(keySettingsConform({ deviceId: "Bad ID" })).toBe(false);
    expect(keySettingsConform({ title: "x".repeat(65) })).toBe(false);
    expect(keySettingsConform({ title: 7 } as never)).toBe(false);
    expect(dialSettingsConform({ title: "x".repeat(64), extra: true } as never)).toBe(true);
    expect(keySettingsConform({ command: { op: "unknown" } as never })).toBe(false);
  });

  it("creates bindings only when their required device and characteristic IDs exist", () => {
    expect(isBinding(binding)).toBe(true);
    expect(isBinding({ ...binding, extra: true })).toBe(false);
    expect(isBinding({ deviceId: "../monitor", characteristicId: "brightness" })).toBe(false);
    expect(isBinding(null)).toBe(false);
    expect(keyBinding({ deviceId: "monitor" })).toBeUndefined();
    expect(keyBinding(binding)).toEqual(binding);
    expect(rotateBinding({ deviceId: "monitor" })).toBeUndefined();
    expect(pressBinding({ pressCharacteristicId: "power" })).toBeUndefined();
    expect(pressBinding({ deviceId: "monitor", pressCharacteristicId: "power" })).toEqual({
      deviceId: "monitor",
      characteristicId: "power",
    });
  });

  it("matches the MyGear manifest action registrations without aliasing legacy IDs", () => {
    const manifest = JSON.parse(
      readFileSync(new URL("../com.sergey-tihon.mygear.sdPlugin/manifest.json", import.meta.url), "utf8"),
    );
    expect(manifest.UUID).toBe("com.sergey-tihon.mygear");
    expect(manifest.Actions).toMatchObject([
      { Name: "Key", UUID: KEY_ACTION_UUID, Controllers: ["Keypad"] },
      { Name: "Dial", UUID: DIAL_ACTION_UUID, Controllers: ["Encoder"] },
    ]);
    expect(actionKind(KEY_ACTION_UUID)).toBe("key");
    expect(actionKind(DIAL_ACTION_UUID)).toBe("dial");
    for (const action of ["key", "dial", "characteristic"]) {
      expect(actionKind(`com.sergey-tihon.synapsed.${action}`)).toBeUndefined();
    }
  });

  it("trims optional titles", () => {
    expect(customTitle({ title: "  Desk up  " })).toBe("Desk up");
    expect(customTitle({ title: "   " })).toBeUndefined();
  });
});
