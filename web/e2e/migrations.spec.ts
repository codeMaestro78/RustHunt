import { randomBytes } from "node:crypto";
import { spawn } from "node:child_process";
import { resolve } from "node:path";
import { expect, test } from "@playwright/test";
import { Client } from "pg";

const database = process.env.RUSTFORGE_TEST_MIGRATION_DATABASE_URL;
const appPassword = randomBytes(32).toString("hex");

function runMigration(url: string) {
  return new Promise<{ code: number | null; output: string }>((resolvePromise, reject) => {
    const child = spawn(process.execPath, [resolve("scripts/migrate.mjs")], {
      cwd: process.cwd(),
      env: { ...process.env, RUSTFORGE_MIGRATION_DATABASE_URL: url, RUSTFORGE_APP_DB_PASSWORD: appPassword },
    });
    let output = "";
    child.stdout.on("data", (chunk: Buffer) => { output += chunk.toString(); });
    child.stderr.on("data", (chunk: Buffer) => { output += chunk.toString(); });
    child.on("error", reject);
    child.on("close", (code) => resolvePromise({ code, output }));
  });
}

test("migrations are atomic, idempotent and create a restricted login", async () => {
  test.skip(!database, "Requires a fresh disposable local TLS-enabled PostgreSQL database.");
  const parsed = new URL(database!);
  if (!["localhost", "127.0.0.1", "[::1]"].includes(parsed.hostname) ||
      parsed.pathname !== "/rustforge_migration_test") {
    throw new Error("Migration tests require the dedicated local rustforge_migration_test database.");
  }
  const admin = new Client({ connectionString: database });
  await admin.connect();
  try {
    const initial = await admin.query("SELECT to_regnamespace('rustforge_private') AS schema");
    const role = await admin.query("SELECT 1 FROM pg_roles WHERE rolname = 'rustforge_app'");
    expect(initial.rows[0].schema).toBeNull();
    expect(role.rowCount).toBe(0);

    const insecure = new URL(database!);
    insecure.searchParams.set("sslmode", "require");
    const refused = await runMigration(insecure.toString());
    expect(refused.code).not.toBe(0);
    expect(refused.output).toContain("sslmode=verify-full");
    expect(refused.output).not.toContain(appPassword);

    await admin.query("CREATE ROLE rustforge_app NOLOGIN");
    try {
      const existingRole = await runMigration(database!);
      expect(existingRole.code).not.toBe(0);
      expect(existingRole.output).toContain("rustforge_app already exists");
      expect((await admin.query("SELECT to_regnamespace('rustforge_private') AS schema")).rows[0].schema).toBeNull();
    } finally { await admin.query("DROP ROLE rustforge_app"); }

    await admin.query("CREATE SCHEMA rustforge_private");
    try {
      const existingSchema = await runMigration(database!);
      expect(existingSchema.code).not.toBe(0);
      expect(existingSchema.output).toContain("without a migration ledger");
    } finally { await admin.query("DROP SCHEMA rustforge_private"); }

    const concurrent = await Promise.all([runMigration(database!), runMigration(database!)]);
    expect(concurrent.map((item) => item.code)).toEqual([0, 0]);
    for (const result of concurrent) expect(result.output).not.toContain(appPassword);
    const ledger = await admin.query("SELECT name, checksum FROM rustforge_private.schema_migrations ORDER BY name");
    expect(ledger.rows.map((row) => row.name)).toEqual(["001_workspaces.sql", "002_interviews.sql", "005_workspace_notes.sql", "008_practice_write_limits.sql"]);

    const appUrl = new URL(database!);
    appUrl.username = "rustforge_app";
    appUrl.password = appPassword;
    const app = new Client({ connectionString: appUrl.toString() });
    await app.connect();
    try {
      await expect(app.query("SELECT id FROM rustforge_private.workspaces LIMIT 1")).resolves.toBeTruthy();
      await expect(app.query("SELECT * FROM rustforge_private.schema_migrations")).rejects.toThrow();
      await expect(app.query("SELECT * FROM rustforge_private.otp_windows")).rejects.toThrow();
      const slots = [];
      for (let attempt = 0; attempt < 5; attempt++) {
        const { rows } = await app.query("SELECT rustforge_private.take_otp_slot(repeat('a',64)) AS allowed");
        slots.push(rows[0].allowed);
      }
      expect(slots).toEqual([true, true, true, false, false]);

      const privileges = await app.query(`SELECT has_schema_privilege(current_user, 'rustforge_private', 'CREATE') AS can_create,
        has_table_privilege(current_user, 'rustforge_private.workspaces', 'DELETE') AS can_delete`);
      expect(privileges.rows[0]).toEqual({ can_create: false, can_delete: false });
    } finally { await app.end(); }

    await admin.query("UPDATE rustforge_private.schema_migrations SET checksum = repeat('0',64) WHERE name = $1", [ledger.rows[0].name]);
    try {
      const tampered = await runMigration(database!);
      expect(tampered.code).not.toBe(0);
      expect(tampered.output).toContain("Migration history is unknown or has changed");
      expect(tampered.output).not.toContain(appPassword);
    } finally {
      await admin.query("UPDATE rustforge_private.schema_migrations SET checksum = $1 WHERE name = $2",
        [ledger.rows[0].checksum, ledger.rows[0].name]);
    }
  } finally { await admin.end(); }
});
