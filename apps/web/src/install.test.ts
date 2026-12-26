import { expect, test } from "vitest";
import { stepsFor } from "./install.ts";

const MAC = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko)";

test.each([
  ["Safari on an iPhone", "Mozilla/5.0 (iPhone; CPU iPhone OS 18_5 like Mac OS X) AppleWebKit/605.1.15 Version/18.5 Mobile/15E148 Safari/604.1", 5, "phone"],
  ["Safari on an iPad", `${MAC} Version/18.5 Safari/605.1.15`, 5, "phone"],
  ["Safari on a Mac", `${MAC} Version/18.5 Safari/605.1.15`, 0, "mac"],
  ["Safari before Add to Dock", `${MAC} Version/16.6 Safari/605.1.15`, 0, undefined],
  ["Chrome on a Mac", `${MAC.replace("605.1.15", "537.36")} Chrome/143.0.0.0 Safari/537.36`, 0, undefined],
  ["Firefox on a Mac", "Mozilla/5.0 (Macintosh; Intel Mac OS X 10.15; rv:146.0) Gecko/20100101 Firefox/146.0", 0, undefined],
])("install steps for %s", (_, agent, touchPoints, steps) => {
  expect(stepsFor(agent, touchPoints)).toBe(steps);
});
