# WASM in an AudioWorklet: what the spike showed

Measured on 2026-12-25 with a throwaway 440 Hz tone (Rust, `wasm-bindgen`,
`wasm-pack --target web`) in a production Vite build, using `OfflineAudioContext`
in Playwright's Chromium 161, Firefox 162 and WebKit 27.2 on macOS arm64.

| Question | Chromium | Firefox | WebKit |
|---|---|---|---|
| `TextDecoder` in the worklet | missing | missing | present |
| `performance` in the worklet | missing | missing | missing |
| `Date.now` in the worklet | present | present | present |
| `fetch` in the worklet | missing | missing | missing |
| Passing a compiled `WebAssembly.Module` | works | works | works |
| Passing raw bytes and compiling in the worklet | works | works | works |
| `AudioContext.playbackStats` | present | missing | missing |

Consequences for the design:

1. The generated glue calls `new TextDecoder()` when it loads. In Chromium and
   Firefox this throws before the processor registers. A small decoder shim must
   be the first import of the worklet file.
2. The main thread fetches and compiles the module, then passes it through
   `processorOptions`. The worklet starts it with `initSync`.
3. `new URL(..., import.meta.url)` is not enough for a TypeScript worklet. The
   `?worker&url` import makes Vite bundle it for production.
4. There is no high-resolution clock in the worklet. Processing time has to be
   measured outside it. Underruns can be read only where `playbackStats` exists.
5. A Rust panic becomes a WASM trap. The JavaScript side can catch it, so the
   processor can output silence and report the failure.
