import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { AudioController } from "./index.ts";
import type { Command, Notice } from "./protocol.ts";

/** Stands in for the browser. The real worklet is covered by the browser tests. */
class FakeContext {
  static all: FakeContext[] = [];
  state = "suspended";
  destination = {};
  onstatechange: (() => void) | null = null;
  audioWorklet = { addModule: vi.fn(async () => {}) };
  constructor() {
    FakeContext.all.push(this);
  }
  async resume() {
    this.state = "running";
  }
  async suspend() {
    this.state = "suspended";
    this.onstatechange?.();
  }
  async close() {
    this.state = "closed";
  }
}

let notice: Notice | undefined;
let sent: Command[];
let node: FakeNode;
let connected: boolean;

class FakeNode {
  onprocessorerror: (() => void) | null = null;
  port = {
    onmessage: null as ((event: { data: Notice }) => void) | null,
    postMessage: (command: Command) => sent.push(command),
  };
  constructor() {
    node = this;
    queueMicrotask(() => notice && this.port.onmessage?.({ data: notice }));
  }
  connect() {
    connected = true;
  }
}

const make = () => new AudioController({ workletUrl: "w", wasmUrl: "e" }, { presetId: "b", variation: 2, volume: 0.5, seed: [0, 1] });

beforeEach(() => {
  vi.useFakeTimers();
  FakeContext.all = [];
  sent = [];
  connected = false;
  notice = { type: "ready", presetIds: ["a", "b"] };
  vi.stubGlobal("AudioContext", FakeContext);
  vi.stubGlobal("AudioWorkletNode", FakeNode);
  vi.stubGlobal("fetch", async () => new Response(new Uint8Array([0, 0x61, 0x73, 0x6d, 1, 0, 0, 0])));
});
afterEach(() => {
  vi.useRealTimers();
  vi.unstubAllGlobals();
});

test("play loads the chosen soundscape by name and then starts", async () => {
  const c = make();
  await c.play();
  expect(c.state).toEqual({ status: "playing" });
  expect(sent).toEqual([
    { type: "load", index: 1, variation: 2 },
    { type: "volume", value: 0.25 },
    { type: "playing", value: true },
  ]);
});

test("stop fades first and suspends the device afterwards", async () => {
  const c = make();
  await c.play();
  c.stop();
  expect(sent.at(-1)).toEqual({ type: "playing", value: false });
  expect(FakeContext.all[0]?.state).toBe("running");
  await vi.advanceTimersByTimeAsync(1000);
  expect(FakeContext.all[0]?.state).toBe("suspended");
});

test("playing again during the fade keeps the device running", async () => {
  const c = make();
  await c.play();
  c.stop();
  await c.play();
  await vi.advanceTimersByTimeAsync(5000);
  expect(c.state.status).toBe("playing");
  expect(FakeContext.all).toHaveLength(1);
  expect(FakeContext.all[0]?.state).toBe("running");
});

test("stopping while loading never starts sound", async () => {
  const c = make();
  const starting = c.play();
  c.stop();
  await starting;
  expect(c.state.status).toBe("stopped");
  expect(sent).toEqual([]);
  expect(FakeContext.all[0]?.state).toBe("closed");
});

test("a download failure is reported and can be retried", async () => {
  const c = make();
  vi.stubGlobal("fetch", async () => new Response("", { status: 404 }));
  await c.play();
  expect(c.state).toEqual({ status: "failed", error: "The audio engine could not be downloaded (404)" });
  vi.stubGlobal("fetch", async () => new Response(new Uint8Array([0, 0x61, 0x73, 0x6d, 1, 0, 0, 0])));
  await c.play();
  expect(c.state.status).toBe("playing");
});

test("a crash during playback is reported", async () => {
  const c = make();
  await c.play();
  node.port.onmessage?.({ data: { type: "failed", message: "boom" } });
  expect(c.state).toEqual({ status: "failed", error: "boom" });
});

test("an unresponsive worklet times out", async () => {
  notice = undefined;
  const c = make();
  const starting = c.play();
  for (let i = 0; i < 100 && c.state.status === "loading"; i++) await vi.advanceTimersByTimeAsync(1000);
  await starting;
  expect(c.state.status).toBe("failed");
});

test("a device that the system suspends shows as stopped", async () => {
  const c = make();
  await c.play();
  await FakeContext.all[0]?.suspend();
  expect(c.state.status).toBe("stopped");
});

/** Hold the device's `resume` until the returned function runs. */
function holdResume() {
  let release = () => {};
  const held = new Promise<void>((resolve) => {
    release = resolve;
  });
  vi.spyOn(FakeContext.prototype, "resume").mockReturnValueOnce(held);
  return release;
}

test("a crash before the device starts is reported", async () => {
  const release = holdResume();
  const c = make();
  const starting = c.play();
  await vi.waitFor(() => expect(connected).toBe(true));
  node.port.onmessage?.({ data: { type: "failed", message: "boom" } });
  release();
  await starting;
  expect(c.state).toEqual({ status: "failed", error: "boom" });
});

test("a variation chosen while loading is used", async () => {
  const release = holdResume();
  const c = make();
  const starting = c.play();
  await vi.waitFor(() => expect(connected).toBe(true));
  c.setSeed([7, 8]);
  release();
  await starting;
  expect(sent[0]).toEqual({ type: "reset", seed: [7, 8] });
});
