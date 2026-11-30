import { defineConfig } from "@playwright/test";

const port = 3413;
export default defineConfig({
  testDir: "./e2e",
  testMatch: "workspace-access.spec.ts",
  outputDir: "./node_modules/.cache/rustforge-persistence-test-results",
  reporter: [["list"]],
  workers: 1,
  use: { baseURL: `http://127.0.0.1:${port}` },
  webServer: {
    command: `npm run dev -- --port ${port}`,
    url: `http://127.0.0.1:${port}/api/auth/callback`,
    reuseExistingServer: false,
    timeout: 90000,
    env: {
      RUSTFORGE_APP_ORIGIN: `http://127.0.0.1:${port}`,
      RUSTFORGE_TEST_DIST_DIR: "test-results/persistence-next",
      NEXT_PUBLIC_SUPABASE_URL: "http://127.0.0.1:3414",
      NEXT_PUBLIC_SUPABASE_ANON_KEY: "test-publishable-key",
      RUSTFORGE_OTP_RATE_SECRET: "a".repeat(64),
      DATABASE_URL: process.env.RUSTFORGE_TEST_DATABASE_URL ?? "",
    },
  },
});
