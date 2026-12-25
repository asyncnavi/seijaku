import { AudioController, newSeed } from "@flowctl/audio-controller";
import wasmUrl from "@flowctl/audio-controller/wasm-binary?url";
import { useEffect, useState, useSyncExternalStore } from "react";
import { type Settings, saveSettings } from "../audio/settings.ts";
import workletUrl from "../worklets/flowctl.worklet.ts?worker&url";

export function usePlayer(initial: Settings) {
  const [settings, setSettings] = useState(initial);
  const [controller] = useState(
    () => new AudioController({ workletUrl, wasmUrl }, { ...initial, presetId: initial.presetId ?? "" }),
  );
  const state = useSyncExternalStore(
    (listener) => controller.subscribe(listener),
    () => controller.state,
  );

  useEffect(() => {
    const timer = setTimeout(() => void saveSettings(settings), 250);
    return () => clearTimeout(timer);
  }, [settings]);

  return {
    settings,
    state,
    select(presetId: string | undefined) {
      setSettings((s) => ({ ...s, presetId }));
      if (presetId === undefined) controller.stop();
      else controller.selectPreset(presetId);
    },
    setVolume(volume: number) {
      setSettings((s) => ({ ...s, volume }));
      controller.setVolume(volume);
    },
    newVariation() {
      const seed = newSeed();
      setSettings((s) => ({ ...s, seed }));
      controller.setSeed(seed);
    },
    toggle() {
      if (state.status === "playing" || state.status === "loading") controller.stop();
      else void controller.play();
    },
  };
}
