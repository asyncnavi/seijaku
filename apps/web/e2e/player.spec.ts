import { CATEGORIES, PRESETS } from "@seijaku/presets";
import { expect, type Page, test } from "@playwright/test";

/** Record what reaches the speakers by tapping the real worklet's output. */
async function tapOutput(page: Page) {
  await page.addInitScript(() => {
    const connect = AudioNode.prototype.connect as (...args: unknown[]) => unknown;
    AudioNode.prototype.connect = function (this: AudioNode, ...args: unknown[]) {
      if (this instanceof AudioWorkletNode) {
        const tap = new AnalyserNode(this.context, { fftSize: 32768 });
        connect.call(this, tap);
        Object.assign(window, { tap, audioContext: this.context, engines: ((window as { engines?: number }).engines ?? 0) + 1 });
      }
      return connect.apply(this, args);
    } as typeof AudioNode.prototype.connect;
  });
}

const level = (page: Page) =>
  page.evaluate(() => {
    const { tap } = window as unknown as { tap?: AnalyserNode };
    if (!tap) return 0;
    const x = new Float32Array(tap.fftSize);
    tap.getFloatTimeDomainData(x);
    return Math.sqrt(x.reduce((sum, v) => sum + v * v, 0) / x.length);
  });

const contextState = (page: Page) => page.evaluate(() => (window as unknown as { audioContext: AudioContext }).audioContext.state);

test("the page carries the product name", async ({ page }) => {
  await page.goto("/");
  await expect(page).toHaveTitle("Seijaku — Generative Soundscapes for Programmers");
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Seijaku 静寂");
});

test("crawlers find the content without running JavaScript", async ({ request, baseURL }) => {
  const html = await (await request.get("/")).text();
  for (const { name, description } of PRESETS) {
    expect(html).toContain(name);
    expect(html).toContain(description);
  }
  const data = /<script type="application\/ld\+json">(.*?)<\/script>/s.exec(html)?.[1];
  expect(JSON.parse(data ?? "")["@graph"]).toHaveLength(2);
  const image = /property="og:image" content="https:\/\/seijaku\.space(.*?)"/.exec(html)?.[1];
  for (const [path, type] of [[image, "image/jpeg"], ["/robots.txt", "text/plain"], ["/sitemap.xml", "xml"]] as const) {
    const response = await request.get(new URL(path ?? "missing", baseURL).href);
    expect(response.headers()["content-type"]).toContain(type);
  }
});

test("plays, changes volume, pauses and releases the device", async ({ page }) => {
  await tapOutput(page);
  await page.goto("/");
  await page.getByRole("button", { name: "Play" }).click();
  await expect(page.getByRole("status")).toHaveText("Playing Midnight Kernel");
  await expect.poll(() => level(page), { timeout: 10_000 }).toBeGreaterThan(0.005);
  await page.getByLabel("Volume").fill("0");
  await expect.poll(() => level(page), { timeout: 10_000 }).toBe(0);
  await page.getByRole("button", { name: "Pause" }).click();
  await expect(page.getByRole("status")).toHaveText("Midnight Kernel");
  await expect.poll(() => contextState(page)).toBe("suspended");
});

test("silence is a mode of its own and is remembered", async ({ page }) => {
  await page.goto("/");
  await page.getByRole("radio", { name: /^\/dev\/null/ }).check();
  await expect(page.getByRole("status")).toHaveText("/dev/null");
  await expect(page.getByText("Enjoy the silence.")).toBeVisible();
  await expect(page.getByRole("button")).toHaveCount(0);
  await expect(page.getByLabel("Volume")).toHaveCount(0);
  await page.waitForTimeout(500);
  await page.reload();
  await expect(page.getByRole("radio", { name: /^\/dev\/null/ })).toBeChecked();
});

test("silence stops the engine, and sound returns without a second one", async ({ page }) => {
  await tapOutput(page);
  const silence = page.getByRole("radio", { name: /^\/dev\/null/ });
  const time = () => page.evaluate(() => (window as unknown as { audioContext: AudioContext }).audioContext.currentTime);
  await page.goto("/");
  await page.getByRole("button", { name: "Play" }).click();
  await expect.poll(() => level(page), { timeout: 10_000 }).toBeGreaterThan(0.004);
  for (const name of ["Rain on Slate", "Side Project", "Rain on Slate"]) {
    await silence.check();
    await expect.poll(() => contextState(page)).toBe("suspended");
    const stopped = await time();
    await page.waitForTimeout(300);
    expect(await time()).toBe(stopped);
    await page.getByRole("radio", { name: new RegExp(`^${name}`) }).check();
    await expect(page.getByRole("status")).toHaveText(`Playing ${name}`);
    await expect.poll(() => level(page), { timeout: 10_000 }).toBeGreaterThan(0.004);
  }
  // Changing back during the fade must not leave the device suspended.
  await silence.check();
  await page.getByRole("radio", { name: /^Undertow/ }).check();
  await page.waitForTimeout(1_000);
  expect(await contextState(page)).toBe("running");
  expect(await page.evaluate(() => (window as unknown as { engines: number }).engines)).toBe(1);
});

test("one click on a soundscape plays it, even the one already chosen", async ({ page }) => {
  await tapOutput(page);
  await page.goto("/");
  await page.getByRole("radio", { name: /^Midnight Kernel/ }).click();
  await expect(page.getByRole("status")).toHaveText("Playing Midnight Kernel");
  await expect.poll(() => level(page), { timeout: 10_000 }).toBeGreaterThan(0.004);
  await page.getByRole("button", { name: "Pause" }).click();
  await page.getByRole("radio", { name: /^Tape Loom/ }).click();
  await expect(page.getByRole("status")).toHaveText("Playing Tape Loom");
});

test("arrow keys move through the list quietly, and Space plays", async ({ page }) => {
  await page.goto("/");
  await page.getByRole("radio", { name: /^Midnight Kernel/ }).focus();
  await page.keyboard.press("ArrowDown");
  await expect(page.getByRole("radio", { name: /^Undertow/ })).toBeChecked();
  await expect(page.getByRole("status")).toHaveText("Undertow");
  await page.keyboard.press("Space");
  await expect(page.getByRole("status")).toHaveText("Playing Undertow");
});

test("the variation button plays the next one in order and each choice is remembered", async ({ page }) => {
  await tapOutput(page);
  await page.goto("/");
  const button = (n: number) => page.getByRole("button", { name: `Variation ${n} of 3` });
  await button(1).click();
  await expect(page.getByRole("status")).toHaveText("Playing Midnight Kernel");
  await expect.poll(() => level(page), { timeout: 10_000 }).toBeGreaterThan(0.004);
  await button(2).click();
  await expect(button(3)).toBeVisible();
  await page.getByRole("radio", { name: /^Tape Loom/ }).click();
  await button(1).click();
  await expect(button(2)).toBeVisible();
  // One version only, so there is nothing to choose.
  await page.getByRole("radio", { name: /^Undertow/ }).click();
  await expect(page.getByRole("button", { name: /^Variation/ })).toHaveCount(0);
  await page.waitForTimeout(500);
  await page.reload();
  await page.getByRole("radio", { name: /^Midnight Kernel/ }).click();
  await button(3).click();
  await expect(button(1)).toBeVisible();
  await page.getByRole("radio", { name: /^Tape Loom/ }).click();
  await expect(button(2)).toBeVisible();
});

test("a timer fades the sound out, ends the session and is remembered", async ({ page }) => {
  await tapOutput(page);
  await page.clock.install();
  await page.goto("/");
  await page.getByRole("button", { name: "Timer, off" }).click();
  await page.getByLabel("Other").fill("1");
  await page.getByRole("button", { name: "Set" }).click();
  await expect(page.getByRole("dialog", { name: "Timer" })).toBeHidden();
  await expect(page.getByRole("button", { name: "Timer, 1:00 left" })).toBeVisible();
  await page.getByRole("button", { name: "Play" }).click();
  await expect(page.getByRole("status")).toHaveText("Playing Midnight Kernel");
  await page.clock.runFor(61_000);
  await expect(page.getByRole("status")).toHaveText("Session complete");
  await page.clock.runFor(1_000);
  await expect.poll(() => contextState(page)).toBe("suspended");
  // Playing again starts a new session at full volume.
  await page.getByRole("button", { name: "Play" }).click();
  await expect(page.getByRole("button", { name: /^Timer, (1:00|0:5\d) left/ })).toBeVisible();
  await expect.poll(() => level(page), { timeout: 10_000 }).toBeGreaterThan(0.004);
  await page.reload();
  await expect(page.getByRole("button", { name: "Timer, 1:00 left" })).toBeVisible();
});

test("sessions and breaks take turns without a click", async ({ page }) => {
  await page.clock.install();
  await page.goto("/");
  await page.getByRole("button", { name: "Timer, off" }).click();
  await page.getByRole("button", { name: "25 min, 5 min break" }).click();
  await page.getByRole("button", { name: "Play" }).click();
  await expect(page.getByRole("status")).toHaveText("Playing Midnight Kernel");
  await page.clock.runFor(25 * 60_000 + 1_000);
  await expect(page.getByRole("status")).toHaveText("Break");
  await page.clock.runFor(5 * 60_000);
  await expect(page.getByRole("status")).toHaveText("Playing Midnight Kernel");
});

test("on a phone every soundscape is two taps away without scrolling", async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 664 });
  await page.goto("/");
  for (const category of CATEGORIES) {
    await page.getByRole("button", { name: category }).click();
    for (const { name } of PRESETS.filter((preset) => preset.category === category)) {
      await page.getByRole("radio", { name: new RegExp(`^${name}`) }).click();
      await expect(page.getByRole("status")).toHaveText(`Playing ${name}`);
    }
    expect(await page.evaluate(() => document.documentElement.scrollHeight - innerHeight)).toBeLessThanOrEqual(0);
  }
  await page.getByRole("button", { name: "Silence" }).click();
  await page.getByRole("radio", { name: /^\/dev\/null/ }).check();
  await expect(page.getByRole("status")).toHaveText("/dev/null");
});

test("a missing engine shows an error and can be retried", async ({ page }) => {
  await page.route("**/*.wasm", (route) => route.fulfill({ status: 503 }));
  await page.goto("/");
  await page.getByRole("button", { name: "Play" }).click();
  await expect(page.getByRole("status")).toContainText("could not be downloaded (503)");
  await page.unroute("**/*.wasm");
  await page.getByRole("button", { name: "Try again" }).click();
  await expect(page.getByRole("status")).toHaveText("Playing Midnight Kernel");
});

for (const category of CATEGORIES) {
  test(`plays every ${category} soundscape`, async ({ page }) => {
    test.setTimeout(60_000);
    const errors: string[] = [];
    page.on("pageerror", (error) => errors.push(error.message));
    page.on("console", (message) => message.type() === "error" && errors.push(message.text()));
    await tapOutput(page);
    await page.goto("/");
    await page.getByRole("button", { name: "Play" }).click();
    for (const { name } of PRESETS.filter((preset) => preset.category === category)) {
      await page.getByRole("radio", { name: new RegExp(`^${name}`) }).check();
      await expect(page.getByRole("status")).toHaveText(`Playing ${name}`);
      // Wait for the 1.5 s crossfade, so that only the new soundscape is heard.
      await page.waitForTimeout(2_500);
      await expect.poll(() => level(page), { message: name }).toBeGreaterThan(0.004);
    }
    expect(errors).toEqual([]);
  });
}

test("the device's own media controls pause and play the soundscape", async ({ page }) => {
  await page.addInitScript(() => {
    const handlers: Record<string, (() => void) | null> = {};
    const media: HTMLAudioElement[] = [];
    navigator.mediaSession.setActionHandler = (action, handler) => {
      handlers[action] = handler as (() => void) | null;
    };
    const play = HTMLMediaElement.prototype.play;
    HTMLMediaElement.prototype.play = function (this: HTMLAudioElement) {
      if (!media.includes(this)) media.push(this);
      return play.call(this);
    };
    Object.assign(window, { handlers, media });
  });
  const press = (action: string) => page.evaluate((name) => (window as unknown as { handlers: Record<string, () => void> }).handlers[name]?.(), action);
  const shown = () => page.evaluate(() => [navigator.mediaSession.metadata?.title, navigator.mediaSession.playbackState]);
  const holding = () => page.evaluate(() => (window as unknown as { media: HTMLAudioElement[] }).media.map((m) => !m.paused));
  await page.goto("/");
  await page.getByRole("radio", { name: /^Tape Loom/ }).click();
  await expect(page.getByRole("status")).toHaveText("Playing Tape Loom");
  await expect.poll(shown).toEqual(["Tape Loom", "playing"]);
  await expect.poll(holding).toEqual([true]);
  await press("pause");
  await expect(page.getByRole("status")).toHaveText("Tape Loom");
  await expect.poll(shown).toEqual(["Tape Loom", "paused"]);
  await expect.poll(holding).toEqual([false]);
  await press("play");
  await expect(page.getByRole("status")).toHaveText("Playing Tape Loom");
  await expect.poll(holding).toEqual([true]);
  await page.getByRole("radio", { name: /^\/dev\/null/ }).click();
  await expect.poll(shown).toEqual([undefined, "none"]);
  await expect.poll(holding).toEqual([false]);
});
