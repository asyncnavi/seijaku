// Compile crates/wasm into packages/audio-controller/pkg with wasm-pack.
import { spawnSync } from "node:child_process";
import { homedir } from "node:os";
import { delimiter, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("..", import.meta.url));
// rustup installs here, and a shell opened before the install may lack it.
const PATH = [process.env.PATH, join(homedir(), ".cargo", "bin")].join(delimiter);
// Cloudflare sets WORKERS_CI on its build machines.
if (process.env.WORKERS_CI) {
  const install = spawnSync("sh", ["tools/install-build-tools.sh"], { cwd: root, stdio: "inherit" });
  if (install.status !== 0) process.exit(1);
}
const args = ["build", "crates/wasm", "--release", "--target", "web", "--no-pack", "--out-dir", "../../packages/audio-controller/pkg", "--out-name", "seijaku"];
const { error, status } = spawnSync("wasm-pack", args, { cwd: root, stdio: "inherit", env: { ...process.env, PATH } });
if (error) {
  console.error('wasm-pack was not found. See "Run it" in README.md.');
}
process.exit(error ? 1 : (status ?? 1));
