import "fake-indexeddb/auto";
import { IDBFactory } from "fake-indexeddb";
import { beforeEach, expect, test, vi } from "vitest";
import { OPEN } from "./timer.ts";
import { loadSettings, parseSettings, type Settings, saveSettings } from "./settings.ts";

const defaults: Settings = { presetId: "a", variations: {}, silent: false, volume: 0.5, seed: [1, 2], timer: OPEN };
const ids = [
  { id: "a", variations: 1 },
  { id: "b", variations: 3 },
];

beforeEach(() => {
  globalThis.indexedDB = new IDBFactory();
});

test("settings survive a reload", async () => {
  expect(await loadSettings(defaults, ids)).toEqual(defaults);
  const saved: Settings = { presetId: "b", variations: { b: 2 }, silent: false, volume: 0.25, seed: [4294967295, 0], timer: { kind: "breaks", minutes: 50, rest: 10 } };
  await saveSettings(saved);
  expect(await loadSettings(defaults, ids)).toEqual(saved);
});

test("silence keeps the soundscape and its seed", async () => {
  const saved: Settings = { presetId: "b", variations: {}, silent: true, volume: 0.25, seed: [3, 4], timer: OPEN };
  await saveSettings(saved);
  expect(await loadSettings(defaults, ids)).toEqual(saved);
});

test("silence saved by the first version is understood", () => {
  expect(parseSettings({ presetId: undefined, volume: 0.5, seed: [1, 2] }, defaults, ids)).toEqual({ ...defaults, silent: true });
});

test.each([
  [null, defaults],
  ["text", defaults],
  [{ presetId: "removed", volume: 7, seed: [1] }, defaults],
  [{ variations: { a: 1, b: 3, removed: 1 } }, { ...defaults, silent: true }],
  [{ silent: false, variations: { a: "1", b: 1 } }, { ...defaults, variations: { b: 1 } }],
  [{ presetId: "b", volume: Number.NaN, seed: [-1, 2] }, { ...defaults, presetId: "b" }],
])("damaged data %j falls back field by field", (value, want) => {
  expect(parseSettings(value, defaults, ids)).toEqual(want);
});

test("settings saved under the old product name move once", async () => {
  const saved: Settings = { presetId: "b", variations: {}, silent: true, volume: 0.25, seed: [3, 4], timer: OPEN };
  await new Promise<void>((resolve) => {
    const open = indexedDB.open("flowctl", 1);
    open.onupgradeneeded = () => open.result.createObjectStore("settings").put(saved, "current");
    open.onsuccess = () => {
      open.result.close();
      resolve();
    };
  });
  expect(await loadSettings(defaults, ids)).toEqual(saved);
  await vi.waitFor(async () => expect((await indexedDB.databases()).map((d) => d.name)).toEqual(["seijaku"]));
  expect(await loadSettings(defaults, ids)).toEqual(saved);
});

test("a first visit leaves no trace of the old name", async () => {
  expect(await loadSettings(defaults, ids)).toEqual(defaults);
  expect((await indexedDB.databases()).map((d) => d.name)).toEqual(["seijaku"]);
});
