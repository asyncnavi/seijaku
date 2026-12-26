import { type Command, type Notice, PROCESSOR_NAME, type ProcessorOptions, type Seed } from "./protocol.ts";

export type { Seed } from "./protocol.ts";

export type Status = "stopped" | "loading" | "playing" | "failed";

export interface State {
  readonly status: Status;
  /** Set only when `status` is "failed". */
  readonly error?: string;
}

export interface Options {
  /** URL of the bundled worklet script. */
  readonly workletUrl: string;
  /** URL of the compiled engine. */
  readonly wasmUrl: string;
}

export interface Session {
  readonly presetId: string;
  /** Counted from 0. */
  readonly variation: number;
  /** 0 to 1. */
  readonly volume: number;
  readonly seed: Seed;
}

/** Longer than the engine's 0.4 s fade-out plus typical output latency. */
const SUSPEND_AFTER_MS = 600;
const READY_TIMEOUT_MS = 10_000;

interface Graph {
  readonly context: AudioContext;
  readonly node: AudioWorkletNode;
  readonly presetIds: readonly string[];
  /** The seed that the engine was created with. */
  readonly seed: Seed;
  /** Set when the engine fails before playback begins. */
  earlyFailure?: string;
}

export function newSeed(): Seed {
  const [high = 0, low = 0] = crypto.getRandomValues(new Uint32Array(2));
  return [high, low];
}

/** The slider position is squared, so equal steps sound roughly equal. */
const toGain = (volume: number) => Math.min(1, Math.max(0, volume)) ** 2;

const messageOf = (error: unknown) => (error instanceof Error ? error.message : String(error));

/** Owns the AudioContext and talks to the engine. Knows nothing about the UI. */
export class AudioController {
  #state: State = { status: "stopped" };
  #listeners = new Set<() => void>();
  #graph: Graph | undefined;
  #suspendTimer: ReturnType<typeof setTimeout> | undefined;
  /** Changes on every play, stop or failure, so stale async work can tell. */
  #turn = 0;
  #session: Session;
  readonly #options: Options;

  constructor(options: Options, session: Session) {
    this.#options = options;
    this.#session = session;
  }

  get state(): State {
    return this.#state;
  }

  subscribe(listener: () => void): () => void {
    this.#listeners.add(listener);
    return () => this.#listeners.delete(listener);
  }

  #set(state: State): void {
    this.#state = state;
    for (const listener of this.#listeners) listener();
  }

  #send(command: Command): void {
    this.#graph?.node.port.postMessage(command);
  }

  /** Call from a click or key press, because browsers block sound otherwise. */
  async play(): Promise<void> {
    if (this.#state.status === "playing" || this.#state.status === "loading") return;
    const turn = ++this.#turn;
    clearTimeout(this.#suspendTimer);
    this.#set({ status: "loading" });
    let context = this.#graph?.context;
    try {
      if (!context) {
        // Created before any await, while the click still counts.
        context = new AudioContext({ latencyHint: "playback" });
        const resumed = context.resume();
        // A failed build closes the context, which may reject this first.
        resumed.catch(() => {});
        const graph = await this.#build(context);
        await resumed;
        if (turn !== this.#turn) {
          await context.close();
          return;
        }
        if (graph.earlyFailure) throw new Error(graph.earlyFailure);
        this.#graph = graph;
        if (graph.seed !== this.#session.seed) this.#send({ type: "reset", seed: this.#session.seed });
        this.#load();
        this.#send({ type: "volume", value: toGain(this.#session.volume) });
      } else {
        await context.resume();
        if (turn !== this.#turn) return;
      }
      this.#send({ type: "playing", value: true });
      this.#set({ status: "playing" });
    } catch (error) {
      if (this.#graph?.context !== context) void context?.close().catch(() => {});
      if (turn === this.#turn) this.#fail(messageOf(error));
    }
  }

  /** Fade out, then suspend the audio device to save power. */
  stop(): void {
    if (this.#state.status !== "playing" && this.#state.status !== "loading") return;
    const turn = ++this.#turn;
    this.#send({ type: "playing", value: false });
    this.#set({ status: "stopped" });
    this.#suspendTimer = setTimeout(() => {
      if (turn === this.#turn) void this.#graph?.context.suspend();
    }, SUSPEND_AFTER_MS);
  }

  /** Crossfade to a soundscape, or to another variation of the same one. */
  selectPreset(presetId: string, variation: number): void {
    this.#session = { ...this.#session, presetId, variation };
    try {
      this.#load();
    } catch (error) {
      this.#fail(messageOf(error));
    }
  }

  setVolume(volume: number): void {
    this.#session = { ...this.#session, volume };
    this.#send({ type: "volume", value: toGain(volume) });
  }

  /** Start a new session of the same soundscape. */
  setSeed(seed: Seed): void {
    this.#session = { ...this.#session, seed };
    this.#send({ type: "reset", seed });
  }

  async dispose(): Promise<void> {
    this.#turn++;
    clearTimeout(this.#suspendTimer);
    const context = this.#graph?.context;
    this.#graph = undefined;
    this.#listeners.clear();
    await context?.close();
  }

  #load(): void {
    if (!this.#graph) return;
    const index = this.#graph.presetIds.indexOf(this.#session.presetId);
    if (index < 0) throw new Error(`The engine has no soundscape called ${this.#session.presetId}`);
    this.#send({ type: "load", index, variation: this.#session.variation });
  }

  #fail(error: string): void {
    this.#turn++;
    void this.#graph?.context.close().catch(() => {});
    this.#graph = undefined;
    this.#set({ status: "failed", error });
  }

  async #build(context: AudioContext): Promise<Graph> {
    if (!context.audioWorklet) throw new Error("This browser needs a secure (https) page to play audio");
    const [module] = await Promise.all([compile(this.#options.wasmUrl), context.audioWorklet.addModule(this.#options.workletUrl)]);
    const { seed } = this.#session;
    const processorOptions: ProcessorOptions = { module, seed };
    const node = new AudioWorkletNode(context, PROCESSOR_NAME, { numberOfInputs: 0, outputChannelCount: [2], processorOptions });
    const graph: Graph = { context, node, presetIds: await ready(node), seed };
    const failed = (message: string) => {
      if (this.#graph === graph) this.#fail(message);
      else graph.earlyFailure = message;
    };
    node.onprocessorerror = () => failed("The audio engine stopped unexpectedly");
    node.port.onmessage = ({ data }: MessageEvent<Notice>) => {
      if (data.type === "failed") failed(data.message);
    };
    // A phone call or a system pause can stop the device without asking us.
    context.onstatechange = () => {
      if (this.#graph?.context === context && context.state !== "running" && this.#state.status === "playing") {
        this.stop();
      }
    };
    node.connect(context.destination);
    return graph;
  }
}

async function compile(url: string): Promise<WebAssembly.Module> {
  const response = await fetch(url);
  if (!response.ok) throw new Error(`The audio engine could not be downloaded (${response.status})`);
  return WebAssembly.compile(await response.arrayBuffer());
}

function ready(node: AudioWorkletNode): Promise<readonly string[]> {
  return new Promise((resolve, reject) => {
    const timer = setTimeout(() => reject(new Error("The audio engine did not start in time")), READY_TIMEOUT_MS);
    const settle = (action: () => void) => {
      clearTimeout(timer);
      action();
    };
    node.onprocessorerror = () => settle(() => reject(new Error("The audio engine could not start")));
    node.port.onmessage = ({ data }: MessageEvent<Notice>) =>
      settle(() => (data.type === "ready" ? resolve(data.presetIds) : reject(new Error(data.message))));
  });
}
