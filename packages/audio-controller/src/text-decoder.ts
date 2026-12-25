// Chromium and Firefox have no TextDecoder in an AudioWorklet, but the
// wasm-bindgen glue creates one as it loads. Import this before the glue. The
// engine only sends ASCII, so one byte is one character.
if (typeof globalThis.TextDecoder === "undefined") {
  class AsciiDecoder {
    decode(bytes?: Uint8Array): string {
      let text = "";
      for (const byte of bytes ?? []) text += String.fromCharCode(byte);
      return text;
    }
  }
  Object.assign(globalThis, { TextDecoder: AsciiDecoder });
}
export {};
