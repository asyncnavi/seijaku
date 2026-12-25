import { readFileSync } from "node:fs";
import { initSync, Player } from "@flowctl/audio-controller/wasm";
import { expect, test } from "vitest";
import { CATEGORIES, PRESETS } from "./index.ts";

test("the catalogue and the engine list the same soundscapes", () => {
  initSync({ module: readFileSync(new URL("../../audio-controller/pkg/flowctl_bg.wasm", import.meta.url)) });
  const engine = Array.from({ length: Player.preset_count() }, (_, i) => Player.preset_id(i));
  expect(PRESETS.map((p) => p.id).sort()).toEqual(engine.sort());
});

test("categories match the specifications", () => {
  const targets = JSON.parse(readFileSync(new URL("../../../docs/soundscapes/targets.json", import.meta.url), "utf8"));
  for (const p of PRESETS) expect(targets[p.id].category).toBe(p.category.toLowerCase().replace(" ", "-"));
  expect(new Set(PRESETS.map((p) => p.category))).toEqual(new Set(CATEGORIES.filter((c) => PRESETS.some((p) => p.category === c))));
});
