// Measure the WASM engine in Node, and compare its output with the native renderer.
//   node tools/benchmark.mjs            time every soundscape
//   node tools/benchmark.mjs --compare  check the output against cargo's build
import { execFileSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { cpus, tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { gzipSync } from "node:zlib";
import { initSync, Player } from "../packages/audio-controller/pkg/seijaku.js";

const root = fileURLToPath(new URL("..", import.meta.url));
const RATE = 48_000;
const BLOCK = 128;
const BUDGET_US = (BLOCK / RATE) * 1e6;
const bytes = readFileSync(join(root, "packages/audio-controller/pkg/seijaku_bg.wasm"));
const compileStart = performance.now();
const module = new WebAssembly.Module(bytes);
const compiled = performance.now();
const { memory } = initSync({ module });
/** Every variation of every soundscape, numbered from 1 as in the renderer. */
const versions = Array.from({ length: Player.preset_count() }, (_, index) =>
  Array.from({ length: Player.variation_count(index) }, (_, n) => ({ index, n, id: Player.preset_id(index), name: `${Player.preset_id(index)} ${n + 1}` })),
).flat();

function start({ index, n }) {
  const player = new Player(RATE, 0, 1);
  player.load_preset(index, n);
  player.set_playing(true);
  return player;
}

const views = (player, frames) => [player.left(), player.right()].map((at) => new Float32Array(memory.buffer, at, frames));
const at = (sorted, q) => sorted[Math.min(sorted.length - 1, Math.floor(sorted.length * q))];

function time() {
  const created = performance.now();
  start(versions[0]).free();
  console.log(`${cpus()[0].model}, Node ${process.version}, ${BLOCK} frames at ${RATE} Hz, budget ${BUDGET_US.toFixed(0)} us`);
  console.log(`WASM ${bytes.length} bytes, ${gzipSync(bytes).length} gzipped`);
  console.log(`Compile ${(compiled - compileStart).toFixed(1)} ms, create player ${(performance.now() - created).toFixed(1)} ms`);
  console.log("\nsoundscape           mean us (range of 5)   p99.9    max   over budget  mean load");
  const RUNS = 5;
  const blocks = (6 * RATE) / BLOCK;
  const results = versions.map(() => ({ means: [], all: [], energy: 0 }));
  // One run of every soundscape at a time, so that drift affects all of them.
  const players = versions.map(start);
  // Pads and drums have entered after three minutes.
  for (const player of players) for (let i = 0; i < (180 * RATE) / 4096; i += 1) player.process(4096);
  for (let run = 0; run < RUNS; run += 1) {
    players.forEach((player, p) => {
      const times = new Float64Array(blocks);
      for (let i = 0; i < blocks; i += 1) {
        const from = performance.now();
        player.process(BLOCK);
        times[i] = (performance.now() - from) * 1000;
      }
      results[p].energy += views(player, BLOCK)[0].reduce((sum, x) => sum + x * x, 0);
      results[p].means.push(times.reduce((a, b) => a + b) / blocks);
      results[p].all.push(...times);
    });
  }
  versions.forEach(({ name }, p) => {
    const { means, all, energy } = results[p];
    if (!(energy > 0)) throw new Error(`${name} was silent, so its times mean nothing`);
    means.sort((a, b) => a - b);
    all.sort((a, b) => a - b);
    const mean = at(means, 0.5);
    const over = all.filter((t) => t > BUDGET_US).length;
    console.log(
      `${name.padEnd(19)} ${mean.toFixed(1).padStart(8)} (${means[0].toFixed(1)} to ${means[RUNS - 1].toFixed(1)})`.padEnd(44) +
        `${at(all, 0.999).toFixed(0).padStart(5)} ${all.at(-1).toFixed(0).padStart(6)} ${`${over}/${all.length}`.padStart(13)} ${((mean / BUDGET_US) * 100).toFixed(2).padStart(9)}%`,
    );
  });
  console.log(`\nWASM memory with ${players.length} players: ${(memory.buffer.byteLength / 2 ** 20).toFixed(1)} MiB`);
}

/** The renderer writes 24-bit stereo after a RIFF header. */
function readWav(path) {
  const file = readFileSync(path);
  const from = file.indexOf("data") + 8;
  const frames = Math.floor((file.length - from) / 6);
  return [0, 3].map((side) => Float32Array.from({ length: frames }, (_, i) => file.readIntLE(from + i * 6 + side, 3) / 2 ** 23));
}

function compare() {
  const SECONDS = 40;
  const folder = mkdtempSync(join(tmpdir(), "seijaku-"));
  let failed = false;
  try {
    for (const version of versions) {
      const { id, n, name } = version;
      const output = join(folder, `${name}.wav`);
      execFileSync(join(root, "target/release/renderer"), ["--preset", id, "--variation", String(n + 1), "--start", "0", "--duration", String(SECONDS), "--seed", "1", "--output", output]);
      const native = readWav(output);
      const player = start(version);
      let signal = 0;
      let error = 0;
      for (let frame = 0; frame + BLOCK <= SECONDS * RATE; frame += BLOCK) {
        player.process(BLOCK);
        // The player fades in at the start and the renderer does not.
        if (frame < 5 * RATE) continue;
        views(player, BLOCK).forEach((side, s) =>
          side.forEach((x, i) => {
            const y = native[s][frame + i];
            signal += y * y;
            error += (x - y) ** 2;
          }),
        );
      }
      player.free();
      const difference = 10 * Math.log10(error / signal);
      const ok = signal > 0 && difference < -60;
      failed ||= !ok;
      console.log(`${ok ? "ok  " : "FAIL"} ${name.padEnd(19)} difference ${difference.toFixed(0)} dB`);
    }
  } finally {
    rmSync(folder, { recursive: true });
  }
  process.exitCode = failed ? 1 : 0;
}

process.argv.includes("--compare") ? compare() : time();
