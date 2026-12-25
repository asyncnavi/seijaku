import { spawn } from "node:child_process";
import { createHash } from "node:crypto";
import { readdirSync, readFileSync, writeFileSync } from "node:fs";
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

/** Write the service worker with the names and hashes of the files it saves. */
function offline(): Plugin {
  return {
    name: "offline",
    apply: "build",
    writeBundle({ dir }) {
      if (!dir) throw new Error("the build has no output folder");
      const hash = (path: string) => `sha256-${createHash("sha256").update(readFileSync(`${dir}${path}`)).digest("base64")}`;
      const paths = ["/icon.svg", ...readdirSync(`${dir}/assets`).sort().map((name) => `/assets/${name}`)];
      const files = Object.fromEntries([["/", hash("/index.html")], ...paths.map((path) => [path, hash(path)])]);
      const code = readFileSync(new URL("service-worker.js", import.meta.url), "utf8");
      const version = createHash("sha256").update(JSON.stringify(files) + code).digest("hex").slice(0, 12);
      writeFileSync(`${dir}/sw.js`, `const VERSION = "${version}";\nconst FILES = ${JSON.stringify(files, null, 2)};\n${code}`);
    },
  };
}

export default defineConfig({
  plugins: [react(), tailwindcss(), rustEngine(), prerender(), offline()],
  worker: { format: "es" },
  build: { target: "es2023" },
  server: { fs: { allow: [root] } },
});
