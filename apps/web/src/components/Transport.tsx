import type { State } from "@seijaku/audio-controller";
import { PRESETS, SILENCE } from "@seijaku/presets";
import type { CSSProperties } from "react";
import { type Plan, progress, type Timer } from "../audio/timer.ts";
import { Illustration } from "../illustrations/Illustration.tsx";
import { PauseIcon, PlayIcon, RetryIcon, VolumeIcon } from "./icons.tsx";
import { TimerMenu } from "./TimerMenu.tsx";

interface Props {
  readonly state: State;
  readonly timer: Timer;
  readonly presetId: string;
  readonly silent: boolean;
  readonly volume: number;
  readonly onToggle: () => void;
  readonly onVolume: (volume: number) => void;
  readonly onPlan: (plan: Plan) => void;
}

const LABELS = { stopped: "Play", loading: "Pause", playing: "Pause", failed: "Try again" } as const;
const ICONS = { stopped: PlayIcon, loading: PauseIcon, playing: PauseIcon, failed: RetryIcon } as const;

export function Transport({ state, timer, presetId, silent, volume, onToggle, onVolume, onPlan }: Props) {
  const preset = PRESETS.find((p) => p.id === presetId);
  const name = silent ? SILENCE.name : (preset?.name ?? "");
  const mode = silent ? SILENCE.category : preset?.category;
  const playing = state.status === "playing" && !silent;
  const error = state.status === "failed" && !silent ? (state.error ?? "Something went wrong") : undefined;
  const pause = timer.phase === "break" ? "Break" : timer.phase === "done" ? "Session complete" : undefined;

  let message = error ?? name;
  if (!silent && state.status === "loading") message = `Starting ${name}`;
  else if (playing) message = `Playing ${name}`;
  else if (!silent && !error && pause) message = pause;

  const Icon = ICONS[state.status];
  return (
    <footer className="sticky bottom-0 mx-auto w-full max-w-6xl px-2 pb-2 sm:px-5 sm:pb-4 xl:max-w-7xl">
      <div className={`player ${silent ? "silent" : ""}`} style={{ "--progress": silent ? 0 : progress(timer) } as CSSProperties}>
        <div className="flex min-w-0 items-center gap-3">
          {mode && (
            <div className={`cover ${playing ? "playing" : ""}`}>
              <Illustration mode={mode} className="size-11 rounded-xl sm:size-13" />
              <span className="bars" aria-hidden="true">
                <i />
                <i />
                <i />
              </span>
            </div>
          )}
          <div className="min-w-0">
            <p role="status" className="sr-only">
              {message}
            </p>
            <p aria-hidden="true" className="truncate font-serif text-lg leading-tight sm:text-xl">
              {name}
            </p>
            <p aria-hidden={!silent} className={`truncate text-sm ${error ? "text-alert" : "text-muted"}`}>
              {silent ? "Enjoy the silence." : (error ?? pause ?? mode)}
            </p>
          </div>
        </div>
        {!silent && (
          <>
            <button type="button" onClick={onToggle} aria-label={LABELS[state.status]} className="play">
              <Icon />
            </button>
            <div className="controls">
              <TimerMenu timer={timer} onPlan={onPlan} />
              <label className="flex min-w-0 flex-1 items-center gap-2 text-muted sm:flex-none">
                <span className="sr-only">Volume</span>
                <VolumeIcon level={volume} />
                <input
                  type="range"
                  min={0}
                  max={100}
                  value={Math.round(volume * 100)}
                  aria-valuetext={`${Math.round(volume * 100)} percent`}
                  onChange={(e) => onVolume(e.currentTarget.valueAsNumber / 100)}
                  className="slider sm:w-28"
                  style={{ "--fill": `${volume * 100}%` } as CSSProperties}
                />
              </label>
            </div>
          </>
        )}
      </div>
    </footer>
  );
}
