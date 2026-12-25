// Compile crates/wasm into packages/audio-controller/pkg with wasm-pack.
import { spawnSync } from "node:child_process";
import { homedir } from "node:os";
import { delimiter, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("..", import.meta.url));
// rustup installs here, and a shell opened before the install may lack it.
const PATH = [process.env.PATH, join(homedir(), ".cargo", "bin")].join(delimiter);
const args = ["build", "crates/wasm", "--release", "--target", "web", "--no-pack", "--out-dir", "../../packages/audio-controller/pkg", "--out-name", "flowctl"];
const { error, status } = spawnSync("wasm-pack", args, { cwd: root, stdio: "inherit", env: { ...process.env, PATH } });
if (error) {
  console.error("wasm-pack was not found. See Prerequisites in README.md.");
}
process.exit(error ? 1 : (status ?? 1));
