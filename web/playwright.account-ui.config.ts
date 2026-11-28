import { defineConfig } from "@playwright/test";

export default defineConfig({
  testDir: "./e2e",
  testMatch: ["account-ui.spec.ts", "design.spec.ts"],
  outputDir: "./test-results/account-ui",
  workers: 1,
  use: { baseURL: "http://127.0.0.1:3437", viewport: { width: 390, height: 844 }, launchOptions: process.env.PLAYWRIGHT_EXECUTABLE_PATH ? { executablePath: process.env.PLAYWRIGHT_EXECUTABLE_PATH } : {} },
  webServer: { command: "RUSTFORGE_TEST_DIST_DIR=test-results/account-next npm run dev -- --port 3437", url: "http://127.0.0.1:3437", reuseExistingServer: false, timeout: 120000 },
});
