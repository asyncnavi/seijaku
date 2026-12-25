import { spawn } from "node:child_process";
import { fileURLToPath } from "node:url";
import tailwindcss from "@tailwindcss/vite";
import react from "@vitejs/plugin-react";
import { defineConfig, type Plugin } from "vite";

const root = fileURLToPath(new URL("../..", import.meta.url));

/** Rebuild the engine and reload the page when Rust code changes. */
function rustEngine(): Plugin {
  return {
    name: "rust-engine",
    apply: "serve",
    configureServer(server) {
      let state: "idle" | "building" | "stale" = "idle";
      const build = () => {
        state = "building";
        spawn("node", ["tools/build-wasm.mjs"], { cwd: root, stdio: "inherit" }).on("exit", (code) => {
          const again = state === "stale";
          state = "idle";
          if (again) build();
          else if (code === 0) server.hot.send({ type: "full-reload" });
        });
      };
      server.watcher.add(`${root}crates`);
      server.watcher.on("change", (file) => {
        if (!file.endsWith(".rs")) return;
        if (state === "idle") build();
        else state = "stale";
      });
    },
  };
}

export default defineConfig({
  plugins: [react(), tailwindcss(), rustEngine()],
  worker: { format: "es" },
  build: { target: "es2023" },
  server: { fs: { allow: [root] } },
});
