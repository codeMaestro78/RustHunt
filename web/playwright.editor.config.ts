import { defineConfig } from "@playwright/test";

export default defineConfig({
  testDir: "./editor-tests",
  outputDir: "./test-results/editor-ui",
  workers: 1,
  use: { baseURL: "http://127.0.0.1:3479" },
  webServer: {
    command: "RUSTFORGE_TEST_DIST_DIR=test-results/editor-next npm run dev -- --port 3479",
    url: "http://127.0.0.1:3479",
    reuseExistingServer: false,
    timeout: 120000,
  },
});
