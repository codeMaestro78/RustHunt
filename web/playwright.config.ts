import { defineConfig } from "@playwright/test";

const port = 3412;
const externalBaseURL = process.env.PLAYWRIGHT_BASE_URL;

export default defineConfig({
  testDir: "./e2e",
  // Workspace access uses the dedicated app and fake auth ports in the persistence config.
  testIgnore: "**/workspace-access.spec.ts",
  fullyParallel: true,
  use: {
    baseURL: externalBaseURL ?? `http://127.0.0.1:${port}`,
    trace: "retain-on-failure",
    launchOptions: process.env.PLAYWRIGHT_EXECUTABLE_PATH
      ? { executablePath: process.env.PLAYWRIGHT_EXECUTABLE_PATH }
      : {},
  },
  webServer: externalBaseURL ? undefined : {
    command: `npm run start -- --port ${port}`,
    url: `http://127.0.0.1:${port}`,
    reuseExistingServer: !process.env.CI,
    timeout: 90000,
  },
});
