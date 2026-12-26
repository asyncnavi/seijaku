import "@seijaku/audio-controller/text-decoder";
import { type Command, type Notice, PROCESSOR_NAME, type ProcessorOptions } from "@seijaku/audio-controller/protocol";
import { initSync, Player } from "@seijaku/audio-controller/wasm";

// TypeScript has no built-in types for the worklet scope.
declare const sampleRate: number;
declare abstract class AudioWorkletProcessor {
  readonly port: MessagePort;
}
declare function registerProcessor(name: string, processor: new (options: { processorOptions: ProcessorOptions }) => AudioWorkletProcessor): void;

class SeijakuProcessor extends AudioWorkletProcessor {
  #player: Player | undefined;
  #memory: WebAssembly.Memory | undefined;
  #left = new Float32Array(0);
  #right = new Float32Array(0);
  #maxFrames = 0;

  constructor({ processorOptions: { module, seed } }: { processorOptions: ProcessorOptions }) {
    super();
    try {
      this.#memory = initSync({ module }).memory;
      this.#player = new Player(sampleRate, seed[0], seed[1]);
      this.#maxFrames = Player.max_frames();
      this.port.onmessage = ({ data }: MessageEvent<Command>) => this.#guard((player) => apply(player, data));
      const presetIds = Array.from({ length: Player.preset_count() }, (_, i) => Player.preset_id(i) ?? "");
      this.#notify({ type: "ready", presetIds });
    } catch (error) {
      this.#fail(error);
    }
  }

  #notify(notice: Notice): void {
    this.port.postMessage(notice);
  }

  #fail(error: unknown): void {
    this.#player = undefined;
    this.#notify({ type: "failed", message: `The audio engine failed: ${error instanceof Error ? error.message : String(error)}` });
  }

  /** A Rust panic arrives here as an exception. The engine is unusable after it. */
  #guard(action: (player: Player) => void): void {
    if (!this.#player) return;
    try {
      action(this.#player);
    } catch (error) {
      this.#fail(error);
    }
  }

  process(_inputs: Float32Array[][], outputs: Float32Array[][]): boolean {
    const left = outputs[0]?.[0];
    if (!left) return this.#player !== undefined;
    const right = outputs[0]?.[1];
    this.#guard((player) => {
      for (let at = 0; at < left.length; at += this.#maxFrames) {
        const frames = Math.min(this.#maxFrames, left.length - at);
        player.process(frames);
        this.#refreshViews(player);
        left.set(frames === this.#maxFrames ? this.#left : this.#left.subarray(0, frames), at);
        right?.set(frames === this.#maxFrames ? this.#right : this.#right.subarray(0, frames), at);
      }
    });
    return this.#player !== undefined;
  }

  /** Growing WASM memory detaches old views. */
  #refreshViews(player: Player): void {
    const buffer = this.#memory?.buffer;
    if (!buffer || this.#left.buffer === buffer) return;
    this.#left = new Float32Array(buffer, player.left(), this.#maxFrames);
    this.#right = new Float32Array(buffer, player.right(), this.#maxFrames);
  }
}

function apply(player: Player, command: Command): void {
  switch (command.type) {
    case "load":
      return player.load_preset(command.index, command.variation);
    case "playing":
      return player.set_playing(command.value);
    case "volume":
      return player.set_volume(command.value);
    case "reset":
      return player.reset(command.seed[0], command.seed[1]);
  }
}

registerProcessor(PROCESSOR_NAME, SeijakuProcessor);
