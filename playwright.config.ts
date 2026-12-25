import { defineConfig, devices } from "@playwright/test";

const PORT = 4173;

/** Tests the production build, because worklets are bundled differently in dev. */
export default defineConfig({
  testDir: "apps/web/e2e",
  fullyParallel: true,
  timeout: 30_000,
  // Requests that a service worker makes cannot be blocked by a test.
  use: { baseURL: `http://localhost:${PORT}`, serviceWorkers: "block" },
  webServer: { command: `pnpm --filter web preview --port ${PORT} --strictPort`, port: PORT, reuseExistingServer: false },
  projects: [
    { name: "chromium", use: { ...devices["Desktop Chrome"], launchOptions: { args: ["--autoplay-policy=user-gesture-required"] } } },
    { name: "firefox", use: devices["Desktop Firefox"] },
    { name: "webkit", use: devices["Desktop Safari"] },
  ],
});
