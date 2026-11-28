import type { NextConfig } from "next";

const config: NextConfig = {
  poweredByHeader: false,
  ...(process.env.RUSTFORGE_TEST_DIST_DIR ? { distDir: process.env.RUSTFORGE_TEST_DIST_DIR } : {}),
};

export default config;
