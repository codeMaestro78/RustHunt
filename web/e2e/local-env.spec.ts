import { expect, test } from "@playwright/test";
import { execFileSync } from "node:child_process";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

test("local app settings use the restricted pooler role and preserve verified TLS", () => {
  const moduleUrl = pathToFileURL(resolve("scripts/prepare-local-env.mjs")).href;
  const source = `
    import { appSettings } from ${JSON.stringify(moduleUrl)};
    const settings = appSettings(
      "postgresql://postgres.exampleabc:administrator@pooler.pooler.supabase.com:5432/postgres?sslmode=verify-full&sslrootcert=%2Ftmp%2Fca.crt",
      "a".repeat(64),
    );
    const result = new URL(settings.databaseUrl);
    const rejected = [
      "postgresql://postgres.exampleabc@pooler.pooler.supabase.com/postgres?sslmode=require",
      "postgresql://postgres.exampleabc@attacker.example/postgres?sslmode=verify-full",
      "postgresql://postgres.exampleabc@pooler.pooler.supabase.com/postgres?sslmode=verify-full&user=postgres",
    ].map((url) => { try { appSettings(url, "a".repeat(64)); return false; } catch { return true; } });
    console.log(JSON.stringify({ username: result.username, password: result.password, ssl: result.searchParams.get("sslmode"),
      ca: result.searchParams.get("sslrootcert"), supabaseUrl: settings.supabaseUrl, rejected }));
  `;
  const result = JSON.parse(execFileSync(process.execPath, ["--input-type=module", "-e", source], { encoding: "utf8" }));
  expect(result).toEqual({ username: "rustforge_app.exampleabc", password: "a".repeat(64), ssl: "verify-full",
    ca: "/tmp/ca.crt", supabaseUrl: "https://exampleabc.supabase.co", rejected: [true, true, true] });
});
