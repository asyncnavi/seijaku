/** Two 32-bit halves of the engine's 64-bit seed. */
export type Seed = readonly [high: number, low: number];

/** Sent to the worklet processor when it is created. */
export interface ProcessorOptions {
  readonly module: WebAssembly.Module;
  readonly seed: Seed;
}

/** Controller to worklet. */
export type Command =
  | { readonly type: "load"; readonly index: number; readonly variation: number }
  | { readonly type: "playing"; readonly value: boolean }
  | { readonly type: "volume"; readonly value: number }
  | { readonly type: "reset"; readonly seed: Seed };

/** Worklet to controller. */
export type Notice =
  | { readonly type: "ready"; readonly presetIds: readonly string[] }
  | { readonly type: "failed"; readonly message: string };

export const PROCESSOR_NAME = "seijaku";
