import { AudioController, newSeed } from "@seijaku/audio-controller";
import wasmUrl from "@seijaku/audio-controller/wasm-binary?url";
import { useEffect, useRef, useState, useSyncExternalStore } from "react";
import { type Settings, saveSettings } from "../audio/settings.ts";
import workletUrl from "../worklets/seijaku.worklet.ts?worker&url";

export function usePlayer(initial: Settings) {
  const [settings, setSettings] = useState(initial);
  const [controller] = useState(
    () => new AudioController({ workletUrl, wasmUrl }, initial),
  );
  const state = useSyncExternalStore(
    (listener) => controller.subscribe(listener),
    () => controller.state,
    () => controller.state,
  );

  /** Whether sound was on when silence was chosen. */
  const resume = useRef(false);

  useEffect(() => {
    const timer = setTimeout(() => void saveSettings(settings), 250);
    return () => clearTimeout(timer);
  }, [settings]);

  return {
    settings,
    state,
    select(presetId: string) {
      setSettings((s) => ({ ...s, presetId, silent: false }));
      controller.selectPreset(presetId);
      if (resume.current) void controller.play();
      resume.current = false;
    },
    silence() {
      setSettings((s) => ({ ...s, silent: true }));
      resume.current = state.status === "playing" || state.status === "loading";
      controller.stop();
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
