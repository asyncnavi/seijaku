import { readFileSync } from "node:fs";
import { initSync, Player } from "@seijaku/audio-controller/wasm";
import { expect, test } from "vitest";
import { CATEGORIES, PRESETS } from "./index.ts";

test("the catalogue and the engine list the same soundscapes", () => {
  initSync({ module: readFileSync(new URL("../../audio-controller/pkg/seijaku_bg.wasm", import.meta.url)) });
  const engine = Array.from({ length: Player.preset_count() }, (_, i) => `${Player.preset_id(i)}: ${Player.variation_count(i)}`);
  expect(PRESETS.map((p) => `${p.id}: ${p.variations}`).sort()).toEqual(engine.sort());
});

test("categories match the specifications", () => {
  const targets = JSON.parse(readFileSync(new URL("../../../docs/soundscapes/targets.json", import.meta.url), "utf8"));
  for (const p of PRESETS) expect(targets[p.id].category).toBe(p.category.toLowerCase().replace(" ", "-"));
  expect(new Set(PRESETS.map((p) => p.category))).toEqual(new Set(CATEGORIES.filter((c) => PRESETS.some((p) => p.category === c))));
});
