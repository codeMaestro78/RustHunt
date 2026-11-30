import { defineConfig } from "@playwright/test";

export default defineConfig({
  testDir: "./e2e",
  testMatch: "interviews.spec.ts",
  outputDir: "./node_modules/.cache/rustforge-interview-results",
  reporter: [["list"]],
  workers: 1,
  use: { baseURL: "http://127.0.0.1:3423" },
  webServer: {
    command: "npm run dev -- --port 3423",
    url: "http://127.0.0.1:3423/api/auth/callback",
    reuseExistingServer: false,
    timeout: 90000,
    env: {
      RUSTFORGE_TEST_DIST_DIR: "test-results/interview-next",
      RUSTFORGE_APP_ORIGIN: "http://127.0.0.1:3423",
      NEXT_PUBLIC_SUPABASE_URL: "http://127.0.0.1:3424",
      NEXT_PUBLIC_SUPABASE_ANON_KEY: "test-publishable-key",
      RUSTFORGE_INTERVIEW_EXPIRY_SECRET: "isolated-test-secret-0123456789-abcdef",
      DATABASE_URL: process.env.RUSTFORGE_TEST_DATABASE_URL ?? "",
    },
  },
});
