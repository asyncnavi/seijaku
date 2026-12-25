/** What the listener asked for. `open` plays until it is stopped. */
export type Plan =
  | { readonly kind: "open" }
  | { readonly kind: "once"; readonly minutes: number }
  | { readonly kind: "breaks"; readonly minutes: number; readonly rest: number };

export type Phase = "session" | "break" | "done";

export interface Timer {
  readonly plan: Plan;
  readonly phase: Phase;
  /** Seconds until the phase ends. */
  readonly left: number;
}

export const OPEN: Plan = { kind: "open" };
export const LONGEST_MINUTES = 240;
/** Sound fades over the last seconds of a session, so that it never just stops. */
const FADE_SECONDS = 8;

export function begin(plan: Plan): Timer {
  return { plan, phase: "session", left: plan.kind === "open" ? Number.POSITIVE_INFINITY : plan.minutes * 60 };
}

export function advance(timer: Timer, seconds: number): Timer {
  const { plan, phase } = timer;
  if (plan.kind === "open" || phase === "done") return timer;
  const left = timer.left - seconds;
  if (left > 0) return { ...timer, left };
  if (plan.kind === "once") return { plan, phase: "done", left: 0 };
  // A late tick may end one phase, never two.
  return phase === "session" ? { plan, phase: "break", left: plan.rest * 60 } : begin(plan);
}

/** 1 for most of a session, then down to 0 at its end. */
export function fade({ phase, left }: Timer): number {
  return phase === "session" ? Math.min(1, left / FADE_SECONDS) : 1;
}

/** How much of the phase has passed, from 0 to 1. */
export function progress({ plan, phase, left }: Timer): number {
  if (plan.kind === "open") return 0;
  if (phase === "done") return 1;
  const minutes = phase === "break" && plan.kind === "breaks" ? plan.rest : plan.minutes;
  return 1 - left / (minutes * 60);
}

export function clock(seconds: number): string {
  const whole = Math.ceil(seconds);
  const [h, m, s] = [Math.floor(whole / 3600), Math.floor(whole / 60) % 60, whole % 60];
  const pad = (n: number) => String(n).padStart(2, "0");
  return h > 0 ? `${h}:${pad(m)}:${pad(s)}` : `${m}:${pad(s)}`;
}

const isMinutes = (x: unknown): x is number => Number.isInteger(x) && (x as number) >= 1 && (x as number) <= LONGEST_MINUTES;

/** Saved data may come from an older version. */
export function parsePlan(value: unknown): Plan {
  if (typeof value !== "object" || value === null) return OPEN;
  const { kind, minutes, rest } = value as Record<string, unknown>;
  if (kind === "once" && isMinutes(minutes)) return { kind, minutes };
  if (kind === "breaks" && isMinutes(minutes) && isMinutes(rest)) return { kind, minutes, rest };
  return OPEN;
}
