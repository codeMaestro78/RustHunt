import { createHash, createHmac, pbkdf2Sync, randomBytes } from "node:crypto";
import { readFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import pg from "pg";

const migrationFiles = ["001_workspaces.sql", "002_interviews.sql", "005_workspace_notes.sql", "008_practice_write_limits.sql", "009_revision_retention.sql"];
// Append after the existing ledger prefix, including databases already on 005.
const runnerMigrations = ["003_runs.sql", "004_runs_fail_closed.sql", "006_run_admission.sql", "007_staging_worker_recovery.sql"];
const migrationRoot = new URL("../../platform/db/migrations/", import.meta.url);
const appRole = "rustforge_app";

class SetupError extends Error {}

function verifier(password) {
  if (!/^[a-f0-9]{64}$/.test(password ?? "")) {
    throw new SetupError("RUSTFORGE_APP_DB_PASSWORD must be 64 lowercase hex characters generated randomly.");
  }
  const salt = randomBytes(16);
  const salted = pbkdf2Sync(password, salt, 4096, 32, "sha256");
  const clientKey = createHmac("sha256", salted).update("Client Key").digest();
  const storedKey = createHash("sha256").update(clientKey).digest("base64");
  const serverKey = createHmac("sha256", salted).update("Server Key").digest("base64");
  return `SCRAM-SHA-256$4096:${salt.toString("base64")}$${storedKey}:${serverKey}`;
}

function connectionString(value) {
  if (!value) throw new SetupError("RUSTFORGE_MIGRATION_DATABASE_URL is required.");
  let url;
  try { url = new URL(value); } catch { throw new SetupError("Invalid migration database URL."); }
  if (!["postgres:", "postgresql:"].includes(url.protocol) || !url.hostname ||
    url.searchParams.has("host") || url.searchParams.getAll("sslmode").length !== 1 ||
    url.searchParams.get("sslmode") !== "verify-full") {
    throw new SetupError("The migration database URL must use sslmode=verify-full.");
  }
  return value;
}

async function loadMigrations(files) {
  return Promise.all(files.map(async (name) => {
    const sql = await readFile(fileURLToPath(new URL(name, migrationRoot)), "utf8");
    const match = /^BEGIN;\s*([\s\S]*?)\s*COMMIT;\s*$/.exec(sql);
    if (!match) throw new SetupError(`Invalid transaction wrapper in ${name}.`);
    return { name, body: match[1], checksum: createHash("sha256").update(sql).digest("hex") };
  }));
}

async function migrate() {
  const args = process.argv.slice(2);
  const staging = args.length === 1 && args[0] === "--staging-runs";
  if (args.length && !staging) throw new SetupError("Usage: db:migrate [--staging-runs]");
  const url = connectionString(process.env.RUSTFORGE_MIGRATION_DATABASE_URL);
  const password = process.env.RUSTFORGE_APP_DB_PASSWORD;
  const passwordVerifier = verifier(password);
  const files = staging ? [...migrationFiles, ...runnerMigrations] : migrationFiles;
  const migrations = await loadMigrations(files);
  const client = new pg.Client({ connectionString: url, connectionTimeoutMillis: 10000 });
  let inTransaction = false;
  try {
    await client.connect();
    await client.query("BEGIN");
    inTransaction = true;
    await client.query("SELECT pg_advisory_xact_lock(1381320275, 1179603538)");
    const schema = await client.query("SELECT to_regnamespace('rustforge_private') IS NOT NULL AS present");
    const ledger = await client.query("SELECT to_regclass('rustforge_private.schema_migrations') IS NOT NULL AS present");
    const fresh = !schema.rows[0].present;
    if (!fresh && !ledger.rows[0].present) {
      throw new SetupError("The private schema exists without a migration ledger. Stop and inspect it manually.");
    }
    if (fresh) {
      const existing = await client.query("SELECT 1 FROM pg_roles WHERE rolname = $1", [appRole]);
      if (existing.rowCount) throw new SetupError("rustforge_app already exists; refusing to alter an existing role.");
      await client.query("CREATE SCHEMA rustforge_private");
      await client.query("REVOKE ALL ON SCHEMA rustforge_private FROM PUBLIC");
      await client.query(`CREATE TABLE rustforge_private.schema_migrations (
        name text PRIMARY KEY, checksum text NOT NULL, applied_at timestamptz NOT NULL DEFAULT now()
      )`);
      await client.query("REVOKE ALL ON rustforge_private.schema_migrations FROM PUBLIC");
    }
    const applied = await client.query(
      "SELECT name, checksum FROM rustforge_private.schema_migrations ORDER BY array_position($1::text[], name) NULLS LAST",
      [files],
    );
    for (const [index, row] of applied.rows.entries()) {
      if (!migrations[index] || row.name !== migrations[index].name || row.checksum !== migrations[index].checksum) {
        throw new SetupError("Migration history is unknown or has changed; refusing to continue.");
      }
    }
    for (const migration of migrations.slice(applied.rowCount)) {
      await client.query(migration.body);
      await client.query("INSERT INTO rustforge_private.schema_migrations (name, checksum) VALUES ($1, $2)",
        [migration.name, migration.checksum]);
    }
    if (fresh) {
      await client.query(`CREATE ROLE rustforge_app LOGIN NOINHERIT NOSUPERUSER NOCREATEDB NOCREATEROLE NOREPLICATION NOBYPASSRLS PASSWORD '${passwordVerifier}'`);
      await client.query(`GRANT USAGE ON SCHEMA rustforge_private TO rustforge_app;
        GRANT SELECT, INSERT ON rustforge_private.challenge_versions, rustforge_private.workspaces,
          rustforge_private.revisions, rustforge_private.interviews, rustforge_private.interview_submissions TO rustforge_app;
        GRANT UPDATE (head) ON rustforge_private.workspaces TO rustforge_app;
        GRANT UPDATE (status, started_at, deadline, frozen_at, frozen_revision_id, frozen_reason)
          ON rustforge_private.interviews TO rustforge_app`);
    } else {
      const role = await client.query(`SELECT rolcanlogin AND NOT rolsuper AND NOT rolcreatedb AND NOT rolcreaterole
        AND NOT rolreplication AND NOT rolbypassrls AND NOT rolinherit AS safe
        FROM pg_roles WHERE rolname = $1`, [appRole]);
      const memberships = await client.query(`SELECT 1 FROM pg_auth_members m
        JOIN pg_roles r ON r.oid = m.member WHERE r.rolname = $1 LIMIT 1`, [appRole]);
      if (!role.rows[0]?.safe || memberships.rowCount) {
        throw new SetupError("rustforge_app is missing or has unexpected privileges; inspect it manually.");
      }
    }
    await client.query("GRANT EXECUTE ON FUNCTION rustforge_private.take_otp_slot(text) TO rustforge_app");
    if (staging) {
      await client.query(`GRANT EXECUTE ON FUNCTION
        rustforge_private.job_get(uuid, uuid),
        rustforge_private.job_events(uuid, uuid, bigint),
        rustforge_private.job_cancel(uuid, uuid),
        rustforge_private.job_recover(uuid, uuid)
        TO rustforge_app`);
      const admission = await client.query(`SELECT
        has_function_privilege('rustforge_app', 'rustforge_private.job_admit(uuid,uuid,uuid,uuid,text)', 'EXECUTE')
        OR has_function_privilege('rustforge_app', 'rustforge_private.job_enqueue(uuid,text,uuid,uuid,text)', 'EXECUTE')
        OR has_function_privilege('rustforge_app', 'rustforge_private.job_claim(integer)', 'EXECUTE')
        OR has_table_privilege('rustforge_app', 'rustforge_private.runs', 'INSERT') AS allowed`);
      if (admission.rows[0].allowed) throw new SetupError("The app role has unexpected runner privileges.");
    }
    await client.query("COMMIT");
    inTransaction = false;
    console.log(staging ? "Staging run status and cancellation are configured. Runner admission remains disabled."
      : "Practice database is up to date. Runner admission remains disabled.");
    if (!fresh) console.log("Existing application role password was not changed.");
  } catch (error) {
    if (inTransaction) {
      try { await client.query("ROLLBACK"); }
      catch { console.error("Could not confirm rollback; inspect migration state before retrying."); }
    }
    if (error instanceof SetupError) console.error(error.message);
    else console.error(`Migration failed (${typeof error?.code === "string" ? error.code : "connection or database error"}). Check TLS, database permissions and connection settings. Do not share credentials.`);
    process.exitCode = 1;
  } finally {
    try { await client.end(); }
    catch {
      console.error("Failed to close the migration database connection.");
      process.exitCode = 1;
    }
  }
}

await migrate().catch((error) => {
  console.error(error instanceof SetupError ? error.message : "Migration setup failed. Check local configuration.");
  process.exitCode = 1;
});
