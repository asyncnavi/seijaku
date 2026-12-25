import { useEffect, useRef, useState } from "react";
import { advance, begin, fade, type Phase, type Plan, type Timer } from "../audio/timer.ts";

/** Often enough for a smooth fade. */
const TICK_MS = 200;
/** Browsers slow a hidden page to one tick a minute. A longer gap means that the computer slept. */
const LONGEST_GAP_SECONDS = 90;

interface Options {
  readonly plan: Plan;
  /** Whether sound is playing. A session only counts while it is. */
  readonly playing: boolean;
  readonly onPhase: (phase: Phase) => void;
  readonly onFade: (level: number) => void;
}

/** Counts sessions and breaks. Renders once a second. */
export function useTimer({ plan, playing, onPhase, onFade }: Options) {
  const [shown, setShown] = useState<Timer>(() => begin(plan));
  const exact = useRef(shown);
  const latest = useRef({ onPhase, onFade });
  latest.current = { onPhase, onFade };

  const set = (next: Timer) => {
    const before = exact.current;
    exact.current = next;
    if (next.phase !== before.phase || next.plan !== before.plan || Math.ceil(next.left) !== Math.ceil(before.left)) setShown(next);
  };
  const setRef = useRef(set);
  setRef.current = set;

  const counting = shown.plan.kind !== "open" && (shown.phase === "break" || (shown.phase === "session" && playing));
  useEffect(() => {
    if (!counting) return;
    let last = Date.now();
    const id = setInterval(() => {
      const now = Date.now();
      const gap = (now - last) / 1000;
      last = now;
      if (gap <= 0 || gap > LONGEST_GAP_SECONDS) return;
      const before = exact.current;
      const next = advance(before, gap);
      setRef.current(next);
      if (next.phase !== before.phase) latest.current.onPhase(next.phase);
      else if (fade(next) < 1) latest.current.onFade(fade(next));
    }, TICK_MS);
    return () => clearInterval(id);
  }, [counting]);

  return { timer: shown, restart: (next: Plan) => set(begin(next)), exact };
}
