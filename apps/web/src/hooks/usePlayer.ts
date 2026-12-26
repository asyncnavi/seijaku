import { AudioController } from "@seijaku/audio-controller";
import wasmUrl from "@seijaku/audio-controller/wasm-binary?url";
import { PRESETS } from "@seijaku/presets";
import { useEffect, useState, useSyncExternalStore } from "react";
import { NowPlaying } from "../audio/nowPlaying.ts";
import { type Settings, saveSettings } from "../audio/settings.ts";
import type { Plan } from "../audio/timer.ts";
import workletUrl from "../worklets/seijaku.worklet.ts?worker&url";
import { useTimer } from "./useTimer.ts";

const variationOf = (settings: Settings, presetId: string) => settings.variations[presetId] ?? 0;

export function usePlayer(initial: Settings) {
  const [settings, setSettings] = useState(initial);
  const [controller] = useState(
    () => new AudioController({ workletUrl, wasmUrl }, { ...initial, variation: variationOf(initial, initial.presetId) }),
  );
  const [nowPlaying] = useState(() => new NowPlaying());
  const state = useSyncExternalStore(
    (listener) => controller.subscribe(listener),
    () => controller.state,
    () => controller.state,
  );
  const active = state.status === "playing" || state.status === "loading";

  const { timer, restart } = useTimer({
    plan: initial.timer,
    playing: state.status === "playing",
    onFade: (level) => controller.setVolume(settings.volume * level),
    onPhase: (phase) => (phase === "session" ? play() : controller.stop()),
  });

  useEffect(() => {
    const id = setTimeout(() => void saveSettings(settings), 250);
    return () => clearTimeout(id);
  }, [settings]);

  /** Undoes the fade of an earlier session. */
  function play() {
    controller.setVolume(settings.volume);
    nowPlaying.hold();
    void controller.play();
  }

  /** Play because the listener asked. This ends a break early. */
  function start() {
    if (timer.phase !== "session") restart(settings.timer);
    if (!active) play();
  }

  // A break keeps hold of the device, or a locked phone would not end it.
  const held = !settings.silent && (active || timer.phase === "break");
  useEffect(() => {
    if (!held) nowPlaying.release();
  }, [held, nowPlaying]);

  useEffect(() => {
    if (settings.silent) return nowPlaying.hide();
    nowPlaying.show({
      title: timer.phase === "break" ? "Break" : (PRESETS.find((p) => p.id === settings.presetId)?.name ?? "Seijaku"),
      playing: active,
      onPlay: start,
      onPause: () => controller.stop(),
    });
  });

  return {
    settings,
    state,
    timer,
    variation: variationOf(settings, settings.presetId),
    select(presetId: string, andPlay: boolean) {
      setSettings((s) => ({ ...s, presetId, silent: false }));
      if (presetId !== settings.presetId) controller.selectPreset(presetId, variationOf(settings, presetId));
      if (andPlay) start();
    },
    /** Choose a variation of the current soundscape, and play it. */
    vary(variation: number) {
      const { presetId } = settings;
      setSettings((s) => ({ ...s, variations: { ...s.variations, [presetId]: variation } }));
      controller.selectPreset(presetId, variation);
      start();
    },
    silence() {
      setSettings((s) => ({ ...s, silent: true }));
      if (timer.phase !== "session") restart(settings.timer);
      controller.stop();
    },
    setVolume(volume: number) {
      setSettings((s) => ({ ...s, volume }));
      controller.setVolume(volume);
    },
    setPlan(plan: Plan) {
      setSettings((s) => ({ ...s, timer: plan }));
      restart(plan);
      controller.setVolume(settings.volume);
    },
    toggle() {
      if (active) controller.stop();
      else start();
    },
  };
}
