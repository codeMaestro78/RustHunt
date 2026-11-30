import { readFile } from "node:fs/promises";
import { createServer, type Server } from "node:http";
import path from "node:path";
import { expect, request, test } from "@playwright/test";
import pg from "pg";

const origin = "http://127.0.0.1:3487";
const users: Record<string, string> = {
  "a@example.test": "11111111-1111-4111-8111-111111111111",
  "b@example.test": "22222222-2222-4222-8222-222222222222",
};
const issuedTokens = new Map<string, string>();
const jwt = (id: string) => {
  const encode = (value: object) => Buffer.from(JSON.stringify(value)).toString("base64url");
  return `${encode({ alg: "HS256", typ: "JWT" })}.${encode({ sub: id, exp: Math.floor(Date.now() / 1000) + 3600 })}.test`;
};
let authServer: Server;
let runId = "";
let admin: pg.Client | undefined;

test.beforeAll(async () => {
  authServer = createServer((req, res) => {
    const id = issuedTokens.get(req.headers.authorization?.slice(7) ?? "");
    res.setHeader("Content-Type", "application/json");
    res.statusCode = req.url === "/auth/v1/user" && id ? 200 : 401;
    res.end(JSON.stringify(res.statusCode === 200 ? { id } : { message: "Invalid token" }));
  });
  await new Promise<void>((resolve) => authServer.listen(3488, "127.0.0.1", resolve));

  const adminUrl = process.env.RUSTFORGE_RUN_TEST_ADMIN_URL;
  const appUrl = process.env.RUSTFORGE_RUN_TEST_APP_URL;
  if (!adminUrl || !appUrl) return;
  for (const value of [adminUrl, appUrl]) {
    const url = new URL(value);
    if (!["localhost", "127.0.0.1", "[::1]"].includes(url.hostname) || url.pathname !== "/rusthunt_run_api_test" || url.searchParams.has("host")) {
      throw new Error("Run API tests require the dedicated local rusthunt_run_api_test database.");
    }
  }
  admin = new pg.Client({ connectionString: adminUrl });
  await admin.connect();
  // The caller must provide an empty disposable local database. Never point this test at production.
  const schema = await admin.query("SELECT to_regnamespace('rustforge_private') IS NOT NULL AS present");
  if (schema.rows[0].present) throw new Error("Refusing to alter a database with an existing private schema.");
  for (const file of ["001_workspaces.sql", "002_interviews.sql", "003_runs.sql", "004_runs_fail_closed.sql", "006_run_admission.sql", "007_staging_worker_recovery.sql"]) {
    await admin.query(await readFile(path.resolve(process.cwd(), "../platform/db/migrations", file), "utf8"));
  }
  await admin.query(`CREATE ROLE rustforge_run_test_app LOGIN;
    GRANT USAGE ON SCHEMA rustforge_private TO rustforge_run_test_app;
    GRANT EXECUTE ON FUNCTION rustforge_private.job_get(uuid, uuid), rustforge_private.job_events(uuid, uuid, bigint), rustforge_private.job_cancel(uuid, uuid), rustforge_private.job_recover(uuid, uuid) TO rustforge_run_test_app;`);
  const workspace = "33333333-3333-4333-8333-333333333333";
  const revision = "44444444-4444-4444-8444-444444444444";
  const version = "a".repeat(64);
  await admin.query("INSERT INTO rustforge_private.challenge_versions (challenge_id,version,editable_paths,protected_paths) VALUES ($1,$2,'[]','[]')", ["test", version]);
  await admin.query("BEGIN");
  await admin.query("INSERT INTO rustforge_private.workspaces (id,owner_id,challenge_id,version,head) VALUES ($1,$2,'test',$3,$4)", [workspace, users["a@example.test"], version, revision]);
  await admin.query("INSERT INTO rustforge_private.revisions (id,workspace_id,files) VALUES ($1,$2,'{}')", [revision, workspace]);
  await admin.query("COMMIT");
  const run = await admin.query("SELECT run_id::text FROM rustforge_private.job_enqueue($1::uuid,'key',$2::uuid,$3::uuid,'check')", [users["a@example.test"], workspace, revision]);
  runId = run.rows[0].run_id;
  // Advance the workspace after enqueue: recovery must still return the run revision.
  await admin.query("BEGIN");
  await admin.query("INSERT INTO rustforge_private.revisions (id,workspace_id,files) VALUES ($1,$2,$3::jsonb)", ["55555555-5555-4555-8555-555555555555", workspace, JSON.stringify({ "src/lib.rs": "newer" })]);
  await admin.query("UPDATE rustforge_private.workspaces SET head=$1 WHERE id=$2", ["55555555-5555-4555-8555-555555555555", workspace]);
  await admin.query("COMMIT");
  for (let index = 0; index < 100; index++) {
    await admin.query("SELECT rustforge_private._job_event($1::uuid,'stdout',jsonb_build_object('text',$2::text))", [runId, `line ${index}`]);
  }
});

test.afterAll(async () => {
  if (admin) await admin.end();
  await new Promise<void>((resolve, reject) => authServer.close((error) => error ? reject(error) : resolve()));
});

function signedInClient(email: string) {
  const id = users[email];
  const token = jwt(id);
  issuedTokens.set(token, id);
  const session = Buffer.from(JSON.stringify({
    access_token: token, refresh_token: "test", token_type: "bearer",
    expires_at: Math.floor(Date.now() / 1000) + 3600, user: { id },
  })).toString("base64url");
  return request.newContext({ baseURL: origin, extraHTTPHeaders: { Cookie: `sb-127-auth-token=base64-${session}` } });
}

test("poll and cancel require authentication; cancel also requires the correct origin", async () => {
  const anonymous = await request.newContext({ baseURL: origin });
  const id = "33333333-3333-4333-8333-333333333333";
  expect((await anonymous.get(`/api/runs/${id}`)).status()).toBe(401);
  expect((await anonymous.post(`/api/runs/${id}/cancel`)).status()).toBe(403);
  expect((await anonymous.post(`/api/runs/${id}/cancel`, { headers: { Origin: origin } })).status()).toBe(401);
  const body = { workspaceId: id, revisionId: id, action: "check", requestKey: id };
  await anonymous.dispose();
  const authenticated = await signedInClient("a@example.test");
  for (const invalid of [{ ...body, action: "run" }, { ...body, revisionId: "bad" }, { ...body, files: {} }]) {
    expect((await authenticated.post("/api/runs", { headers: { Origin: origin }, data: invalid })).status()).toBe(400);
  }
  const rejected = await authenticated.post("/api/runs", { headers: { Origin: origin }, data: body });
  expect(rejected.status()).toBe(503);
  expect((await rejected.json()).error.code).toBe("execution_unavailable");
  expect(rejected.headers()["cache-control"]).toContain("no-store");
  await authenticated.dispose();
});

test("polling and cancellation are owner-scoped and paginated", async () => {
  test.skip(!process.env.RUSTFORGE_RUN_TEST_ADMIN_URL || !process.env.RUSTFORGE_RUN_TEST_APP_URL, "Requires a disposable local PostgreSQL database.");
  const a = await signedInClient("a@example.test");
  const b = await signedInClient("b@example.test");
  const recovery = await a.get("/api/workspaces/33333333-3333-4333-8333-333333333333/active-run");
  expect(recovery.status()).toBe(200);
  expect(recovery.headers()["cache-control"]).toContain("no-store");
  expect((await recovery.json()).run).toMatchObject({ id: runId, revisionId: "44444444-4444-4444-8444-444444444444", files: {}, status: "queued" });
  expect((await (await b.get("/api/workspaces/33333333-3333-4333-8333-333333333333/active-run")).json()).run).toBeNull();
  expect((await b.get(`/api/runs/${runId}`)).status()).toBe(404);
  expect((await b.post(`/api/runs/${runId}/cancel`, { headers: { Origin: origin } })).status()).toBe(404);
  for (const query of ["after=-1", "after=01", "after=1&after=2", "after=9007199254740992", "other=1"]) {
    expect((await a.get(`/api/runs/${runId}?${query}`)).status()).toBe(400);
  }
  const response = await a.get(`/api/runs/${runId}`);
  expect(response.status()).toBe(200);
  expect(response.headers()["cache-control"]).toContain("no-store");
  const page = await response.json();
  expect(page.run.status).toBe("queued");
  expect(page.events).toHaveLength(100);
  expect(page.nextCursor).toBe(100);
  expect(page.hasMore).toBe(true);
  const next = await (await a.get(`/api/runs/${runId}?after=100`)).json();
  expect(next.events).toHaveLength(1);
  expect(next.events[0].seq).toBe(101);
  expect(next.hasMore).toBe(false);
  expect((await a.post(`/api/runs/${runId}/cancel`, { headers: { Origin: "https://attacker.example" } })).status()).toBe(403);
  expect((await a.post(`/api/runs/${runId}/cancel`, { headers: { Origin: origin } })).status()).toBe(200);
  const cancelled = await (await a.get(`/api/runs/${runId}?after=101`)).json();
  expect(cancelled.run).toMatchObject({ status: "terminal", terminalReason: "cancelled", cancelRequested: true });
  expect(cancelled.events).toHaveLength(1);
  expect(cancelled.events[0].kind).toBe("finished");
  await a.dispose();
  await b.dispose();
});
