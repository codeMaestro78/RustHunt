import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { createServer, type Server } from "node:http";
import path from "node:path";
import { expect, request, test, type APIRequestContext } from "@playwright/test";
import pg from "pg";

const origin = "http://127.0.0.1:3487";
const users: Record<string, string> = {
  "a@example.test": "11111111-1111-4111-8111-111111111111",
  "b@example.test": "22222222-2222-4222-8222-222222222222",
};
const challenges = new Map<string, string>();
const issuedTokens = new Map<string, string>();
const jwt = (id: string) => {
  const encode = (value: object) => Buffer.from(JSON.stringify(value)).toString("base64url");
  return `${encode({ alg: "HS256", typ: "JWT" })}.${encode({ sub: id, exp: Math.floor(Date.now() / 1000) + 3600 })}.test`;
};
let authServer: Server;
let runId = "";
let admin: pg.Client | undefined;

test.beforeAll(async () => {
  authServer = createServer(async (req, res) => {
    const chunks: Buffer[] = [];
    for await (const chunk of req) chunks.push(Buffer.from(chunk));
    const body = chunks.length ? JSON.parse(Buffer.concat(chunks).toString()) : {};
    res.setHeader("Content-Type", "application/json");
    const send = (status: number, data: object) => { res.statusCode = status; res.end(JSON.stringify(data)); };
    if (req.url?.startsWith("/auth/v1/otp") && users[body.email]) {
      challenges.set(body.email, body.code_challenge);
      return send(200, {});
    }
    if (req.url?.startsWith("/auth/v1/token?grant_type=pkce")) {
      const id = users[body.auth_code];
      const hash = createHash("sha256").update(body.code_verifier ?? "").digest("base64url");
      if (!id || hash !== challenges.get(body.auth_code)) return send(400, { message: "Invalid code" });
      challenges.delete(body.auth_code);
      const token = jwt(id);
      issuedTokens.set(token, id);
      return send(200, { access_token: token, refresh_token: "refresh", token_type: "bearer", expires_in: 3600, expires_at: Math.floor(Date.now() / 1000) + 3600, user: { id } });
    }
    if (req.url === "/auth/v1/user") {
      const id = issuedTokens.get(req.headers.authorization?.slice(7) ?? "");
      return id ? send(200, { id }) : send(401, { message: "Invalid token" });
    }
    return send(404, { message: "Not found" });
  });
  await new Promise<void>((resolve) => authServer.listen(3488, "127.0.0.1", resolve));

  if (!process.env.RUSTFORGE_RUN_TEST_ADMIN_URL || !process.env.RUSTFORGE_RUN_TEST_APP_URL) {
    throw new Error("run-api.spec.ts requires RUSTFORGE_RUN_TEST_ADMIN_URL and RUSTFORGE_RUN_TEST_APP_URL pointing at a disposable local database.");
  }
  admin = new pg.Client({ connectionString: process.env.RUSTFORGE_RUN_TEST_ADMIN_URL });
  await admin.connect();
  // The caller must provide an empty disposable local database. Never point this test at production.
  const schema = await admin.query("SELECT to_regnamespace('rustforge_private') IS NOT NULL AS present");
  if (schema.rows[0].present) throw new Error("Refusing to alter a database with an existing private schema.");
  for (const file of ["001_workspaces.sql", "002_interviews.sql", "003_runs.sql", "004_runs_fail_closed.sql", "006_run_admission.sql", "008_practice_write_limits.sql"]) {
    await admin.query(await readFile(path.resolve(process.cwd(), "../platform/db/migrations", file), "utf8"));
  }
  await admin.query(`CREATE ROLE rustforge_run_test_app LOGIN;
    GRANT USAGE ON SCHEMA rustforge_private TO rustforge_run_test_app;
    GRANT EXECUTE ON FUNCTION rustforge_private.take_otp_slot(text), rustforge_private.job_get(uuid, uuid), rustforge_private.job_events(uuid, uuid, bigint), rustforge_private.job_cancel(uuid, uuid), rustforge_private.job_recover(uuid, uuid) TO rustforge_run_test_app;`);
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

async function login(client: APIRequestContext, email: string) {
  expect((await client.post("/api/auth/sign-in", { headers: { Origin: origin }, data: { email } })).status()).toBe(200);
  expect((await client.get(`/api/auth/callback?code=${encodeURIComponent(email)}`, { maxRedirects: 0 })).status()).toBe(303);
}

test("poll and cancel require authentication; cancel also requires the correct origin", async () => {
  const anonymous = await request.newContext({ baseURL: origin });
  const id = "33333333-3333-4333-8333-333333333333";
  expect((await anonymous.get(`/api/runs/${id}`)).status()).toBe(401);
  expect((await anonymous.post(`/api/runs/${id}/cancel`)).status()).toBe(403);
  expect((await anonymous.post(`/api/runs/${id}/cancel`, { headers: { Origin: origin } })).status()).toBe(401);
  const body = { workspaceId: id, revisionId: id, action: "check", requestKey: id };
  await login(anonymous, "a@example.test");
  expect((await anonymous.post("/api/runs", { headers: { Origin: origin }, data: body })).status()).toBe(503);
  await anonymous.dispose();
});

test("polling and cancellation are owner-scoped and paginated", async () => {
  const a = await request.newContext({ baseURL: origin });
  const b = await request.newContext({ baseURL: origin });
  await login(a, "a@example.test");
  await login(b, "b@example.test");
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
