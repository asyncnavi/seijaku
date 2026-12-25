import { spawn } from "node:child_process";
import { fileURLToPath } from "node:url";
import tailwindcss from "@tailwindcss/vite";
import react from "@vitejs/plugin-react";
import { createServer, defineConfig, type Plugin } from "vite";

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

/**
 * Put the first screen into the built HTML, for crawlers that run no JavaScript.
 * The app replaces it when it starts. Until then `inert` stops clicks that
 * nothing would answer.
 */
function prerender(): Plugin {
  return {
    name: "prerender",
    apply: "build",
    async transformIndexHtml(html) {
      const server = await createServer({
        configFile: false,
        root: fileURLToPath(new URL(".", import.meta.url)),
        plugins: [react()],
        // The default cache belongs to the dev server, which breaks if it changes.
        cacheDir: "node_modules/.vite-prerender",
        server: { middlewareMode: true, hmr: false, ws: false, watch: null },
        appType: "custom",
        logLevel: "error",
      });
      try {
        const { firstScreen } = await server.ssrLoadModule("/src/prerender.tsx");
        const empty = '<div id="root"></div>';
        if (!html.includes(empty)) throw new Error("index.html has no empty #root element");
        return html.replace(empty, () => `<div id="root"><div inert>${firstScreen()}</div></div>`);
      } finally {
        await server.close();
      }
    },
  };
}

export default defineConfig({
  plugins: [react(), tailwindcss(), rustEngine(), prerender()],
  worker: { format: "es" },
  build: { target: "es2023" },
  server: { fs: { allow: [root] } },
});
