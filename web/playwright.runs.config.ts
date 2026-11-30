import { defineConfig } from "@playwright/test";

export default defineConfig({
  testDir: "./run-tests",
  workers: 1,
  outputDir: "./node_modules/.cache/rusthunt-run-tests",
  use: { baseURL: "http://127.0.0.1:3487" },
  webServer: {
    command: "npm run dev -- --port 3487",
    url: "http://127.0.0.1:3487/api/auth/callback",
    reuseExistingServer: false,
    timeout: 120000,
    env: {
      RUSTFORGE_TEST_DIST_DIR: "test-results/runs-next",
      RUSTFORGE_APP_ORIGIN: "http://127.0.0.1:3487",
      NEXT_PUBLIC_SUPABASE_URL: "http://127.0.0.1:3488",
      NEXT_PUBLIC_SUPABASE_ANON_KEY: "test-publishable-key",
      DATABASE_URL: process.env.RUSTFORGE_RUN_TEST_APP_URL ?? "",
      RUSTFORGE_OTP_RATE_SECRET: process.env.RUSTFORGE_OTP_RATE_SECRET ?? "",
    },
  },
});
