import { expect, test } from "vitest";
import { advance, begin, clock, fade, OPEN, parsePlan, progress, type Timer } from "./timer.ts";

const run = (timer: Timer, seconds: number) => Array.from({ length: seconds }).reduce<Timer>((t) => advance(t, 1), timer);

test("an open session never ends", () => {
  const timer = run(begin(OPEN), 100_000);
  expect([timer.phase, fade(timer), progress(timer)]).toEqual(["session", 1, 0]);
});

test("a single session fades, ends once and stays ended", () => {
  const start = begin({ kind: "once", minutes: 25 });
  expect(fade(run(start, 25 * 60 - 60))).toBe(1);
  expect(fade(run(start, 25 * 60 - 4))).toBe(0.5);
  expect(progress(run(start, 750))).toBe(0.5);
  expect(run(start, 25 * 60)).toMatchObject({ phase: "done", left: 0 });
  expect(run(start, 5_000).phase).toBe("done");
});

test("sessions and breaks take turns", () => {
  const start = begin({ kind: "breaks", minutes: 25, rest: 5 });
  expect(run(start, 25 * 60)).toMatchObject({ phase: "break", left: 300 });
  expect(run(start, 30 * 60)).toMatchObject({ phase: "session", left: 1500 });
  expect(advance(start, 90_000).phase).toBe("break");
});

test.each([[1500, "25:00"], [59.2, "1:00"], [5400, "1:30:00"], [0, "0:00"]])("%d seconds read as %s", (seconds, text) => {
  expect(clock(seconds)).toBe(text);
});

test.each([[undefined], [{ kind: "once", minutes: 0 }], [{ kind: "once", minutes: 9999 }], [{ kind: "breaks", minutes: 25 }], [{ kind: "new" }]])(
  "a damaged plan %j becomes an open session",
  (value) => expect(parsePlan(value)).toEqual(OPEN),
);
