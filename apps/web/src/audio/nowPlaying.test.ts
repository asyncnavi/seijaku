import { expect, test } from "vitest";
import { silence } from "./nowPlaying.ts";

test("the silent file is a valid WAV that is long enough for media controls", async () => {
  const bytes = new DataView(await silence().arrayBuffer());
  expect(bytes.getUint32(4, true)).toBe(bytes.byteLength - 8);
  expect(bytes.getUint32(40, true)).toBe(bytes.byteLength - 44);
  expect(bytes.getUint32(40, true) / bytes.getUint32(28, true)).toBeGreaterThan(5);
  expect(new Set(new Uint8Array(bytes.buffer, 44))).toEqual(new Set([128]));
});
