// Measure the production build in headless Chromium. Run `pnpm build` first.
//   node tools/benchmark-browser.mjs [minutes of playback, default 1]
import { fileURLToPath } from "node:url";
import { chromium } from "@playwright/test";
import { preview } from "vite";

const MINUTES = Number(process.argv[2] ?? 1);
const STARTS = 7;
const server = await preview({ root: fileURLToPath(new URL("../apps/web", import.meta.url)), preview: { port: 4174, strictPort: true } });
const url = "http://localhost:4174";
const browser = await chromium.launch();
const median = (x) => [...x].sort((a, b) => a - b)[Math.floor(x.length / 2)];
const range = (x) => `${median(x).toFixed(0)} ms (${Math.min(...x).toFixed(0)} to ${Math.max(...x).toFixed(0)})`;

/** Keep the page's AudioContext and an analyser, so that both can be read. */
function tap() {
  const connect = AudioNode.prototype.connect;
  AudioNode.prototype.connect = function (...args) {
    if (this instanceof AudioWorkletNode) {
      window.tap = new AnalyserNode(this.context, { fftSize: 2048 });
      connect.call(this, window.tap);
    }
    return connect.apply(this, args);
  };
}

/** Time from the click until the page says it plays, and until there is signal. */
const startUp = () =>
  new Promise((resolve) => {
    const from = performance.now();
    const samples = new Float32Array(2048);
    let playing;
    const look = () => {
      playing ??= document.querySelector("[role=status]")?.textContent.startsWith("Playing") ? performance.now() - from : undefined;
      window.tap?.getFloatTimeDomainData(samples);
      if (playing !== undefined && samples.some((x) => x !== 0)) resolve({ playing, sound: performance.now() - from });
      else setTimeout(look, 1);
    };
    [...document.querySelectorAll("button")].find((b) => b.textContent === "Play").click();
    look();
  });

async function open() {
  const context = await browser.newContext();
  const page = await context.newPage();
  await page.addInitScript(tap);
  await page.goto(url, { waitUntil: "networkidle" });
  return page;
}

const stats = (page) =>
  page.evaluate(() => {
    const s = window.tap.context.playbackStats;
    return s && Object.fromEntries(Object.keys(Object.getPrototypeOf(s)).filter((k) => typeof s[k] === "number").map((k) => [k, s[k]]));
  });

const session = await browser.newBrowserCDPSession();
async function cpuSeconds() {
  const { processInfo } = await session.send("SystemInfo.getProcessInfo");
  return processInfo.reduce((sum, p) => sum + p.cpuTime, 0);
}
async function load(page, ms) {
  const before = [await cpuSeconds(), performance.now()];
  await page.waitForTimeout(ms);
  return ((await cpuSeconds()) - before[0]) / ((performance.now() - before[1]) / 1000);
}

try {
  const starts = [];
  for (let i = 0; i < STARTS; i += 1) {
    const page = await open();
    // One evaluate call counts as a user gesture only with this option.
    starts.push(await page.evaluate(startUp));
    await page.context().close();
  }
  console.log(`Chromium ${browser.version()}, ${STARTS} cold starts`);
  console.log(`Click to playing   ${range(starts.map((s) => s.playing))}`);
  console.log(`Click to sound     ${range(starts.map((s) => s.sound))}`);

  const page = await open();
  const idle = await load(page, 10_000);
  await page.getByRole("radio", { name: /^Hot Reload/ }).check();
  await page.evaluate(startUp);
  await page.waitForTimeout(3_000);
  const first = await stats(page);
  const busy = await load(page, MINUTES * 60_000);
  const last = await stats(page);
  console.log(`\nHot Reload for ${MINUTES} min. CPU as a share of one core, all browser processes:`);
  console.log(`Page open, silent  ${(idle * 100).toFixed(1)}%\nPlaying            ${(busy * 100).toFixed(1)}%`);
  console.log(`JS heap            ${((await page.evaluate(() => performance.memory.usedJSHeapSize)) / 2 ** 20).toFixed(1)} MiB`);
  console.log("playbackStats after 3 s:", first, "\nplaybackStats at the end:", last);
} finally {
  await browser.close();
  await server.close();
}
