import { clock, LONGEST_MINUTES, OPEN, type Plan, type Timer } from "../audio/timer.ts";
import { ClockIcon } from "./icons.tsx";

interface Props {
  readonly timer: Timer;
  readonly onPlan: (plan: Plan) => void;
}

const MENU = "timer-menu";
const LENGTHS = [25, 50, 90];
const BREAKS = [
  [25, 5],
  [50, 10],
] as const;

export function TimerMenu({ timer, onPlan }: Props) {
  const { plan, phase, left } = timer;
  const text = plan.kind === "open" ? "Timer" : phase === "done" ? "Done" : clock(left);
  const label = plan.kind === "open" ? "Timer, off" : phase === "done" ? "Timer, done" : `Timer, ${clock(left)} left`;

  const choice = (name: string, next: Plan, chosen: boolean) => (
    <button key={name} type="button" aria-pressed={chosen} popoverTarget={MENU} popoverTargetAction="hide" onClick={() => onPlan(next)} className="choice">
      {name}
    </button>
  );
  return (
    <>
      <button type="button" popoverTarget={MENU} aria-label={label} className={`timer ${plan.kind === "open" ? "" : "on"}`}>
        <ClockIcon />
        <span className="tabular-nums">{text}</span>
      </button>
      <div id={MENU} popover="auto" className="menu" role="dialog" aria-label="Timer">
        <p className="menu-title">Play for</p>
        <div className="grid grid-cols-4 gap-2">
          {choice("No limit", OPEN, plan.kind === "open")}
          {LENGTHS.map((minutes) => choice(`${minutes} min`, { kind: "once", minutes }, plan.kind === "once" && plan.minutes === minutes))}
        </div>
        <form
          className="mt-2 flex items-center gap-2"
          onSubmit={(event) => {
            event.preventDefault();
            const minutes = event.currentTarget.minutes.valueAsNumber;
            onPlan({ kind: "once", minutes });
            document.getElementById(MENU)?.hidePopover();
          }}
        >
          <label className="flex flex-1 items-center gap-2 text-sm text-muted">
            Other
            <input
              key={plan.kind === "once" ? plan.minutes : 0}
              name="minutes"
              type="number"
              inputMode="numeric"
              required
              min={1}
              max={LONGEST_MINUTES}
              step={1}
              defaultValue={plan.kind === "once" && !LENGTHS.includes(plan.minutes) ? plan.minutes : ""}
              placeholder="40"
              className="minutes"
            />
            minutes
          </label>
          <button type="submit" className="choice px-4">
            Set
          </button>
        </form>
        <p className="menu-title mt-4">With breaks</p>
        <div className="grid grid-cols-2 gap-2">
          {BREAKS.map(([minutes, rest]) =>
            choice(`${minutes} min, ${rest} min break`, { kind: "breaks", minutes, rest }, plan.kind === "breaks" && plan.minutes === minutes),
          )}
        </div>
      </div>
    </>
  );
}
