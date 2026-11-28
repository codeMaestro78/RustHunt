import { writeFile } from "node:fs/promises";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";
import pg from "pg";

export function appSettings(databaseUrl, password) {
  let url;
  try { url = new URL(databaseUrl); } catch { throw new Error("Invalid migration database URL."); }
  const username = decodeURIComponent(url.username);
  const match = /^postgres\.([a-z0-9]+)$/.exec(username);
  if (!["postgres:", "postgresql:"].includes(url.protocol) ||
      !url.hostname.endsWith(".pooler.supabase.com") || !match ||
      url.searchParams.has("host") || url.searchParams.has("user") || url.searchParams.has("password") ||
      url.searchParams.getAll("sslmode").length !== 1 || url.searchParams.get("sslmode") !== "verify-full" ||
      !/^[a-f0-9]{64}$/.test(password ?? "")) {
    throw new Error("Expected a verified Supabase session-pooler URL and the generated app password.");
  }
  url.username = `rustforge_app.${match[1]}`;
  url.password = password;
  return { databaseUrl: url.toString(), supabaseUrl: `https://${match[1]}.supabase.co` };
}

async function main() {
  const settings = appSettings(process.env.RUSTFORGE_MIGRATION_DATABASE_URL, process.env.RUSTFORGE_APP_DB_PASSWORD);
  const client = new pg.Client({ connectionString: settings.databaseUrl, connectionTimeoutMillis: 10000 });
  try {
    await client.connect();
    const result = await client.query(`SELECT current_user = 'rustforge_app' AS correct_role,
      has_schema_privilege(current_user, 'rustforge_private', 'USAGE') AS schema_usage,
      has_schema_privilege(current_user, 'rustforge_private', 'CREATE') AS schema_create,
      has_table_privilege(current_user, 'rustforge_private.workspaces', 'SELECT') AS read_workspaces,
      has_table_privilege(current_user, 'rustforge_private.workspaces', 'DELETE') AS delete_workspaces,
      has_table_privilege(current_user, 'rustforge_private.schema_migrations', 'SELECT') AS read_migrations`);
    const row = result.rows[0];
    if (!row?.correct_role || !row.schema_usage || row.schema_create || !row.read_workspaces ||
        row.delete_workspaces || row.read_migrations) {
      throw new Error("Application role privileges are not as expected.");
    }
  } finally { await client.end(); }
  const contents = [
    `DATABASE_URL=${JSON.stringify(settings.databaseUrl)}`,
    `NEXT_PUBLIC_SUPABASE_URL=${JSON.stringify(settings.supabaseUrl)}`,
    'NEXT_PUBLIC_SUPABASE_ANON_KEY=""',
    'RUSTFORGE_APP_ORIGIN="http://127.0.0.1:3000"',
    "",
  ].join("\n");
  await writeFile(new URL("../.env.local", import.meta.url), contents, { flag: "wx", mode: 0o600 });
  console.log("Created web/.env.local with the restricted database login. Add your Supabase publishable key.");
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  await main().catch((error) => {
    if (error?.code === "EEXIST") console.error("web/.env.local already exists; it was not overwritten.");
    else console.error(`App configuration failed (${typeof error?.code === "string" ? error.code : "invalid configuration"}). Check the migration settings and app role. Do not share credentials.`);
    process.exitCode = 1;
  });
}
