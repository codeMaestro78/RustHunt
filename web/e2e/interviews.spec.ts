import { createServer, type Server } from "node:http";
import { Pool } from "pg";
import { expect, request, test, type APIRequestContext } from "@playwright/test";

const origin = "http://127.0.0.1:3423";
const secret = "isolated-test-secret-0123456789-abcdef";
const users = ["11111111-1111-4111-8111-111111111111", "22222222-2222-4222-8222-222222222222"];
const tokens = new Map<string, string>();
let authServer: Server;
let admin: Pool;

function sessionCookie(id: string) {
  const encode = (value: object) => Buffer.from(JSON.stringify(value)).toString("base64url");
  const token = `${encode({ alg: "HS256" })}.${encode({ sub: id, exp: Math.floor(Date.now() / 1000) + 3600 })}.test`;
  tokens.set(token, id);
  const session = { access_token: token, refresh_token: "test", token_type: "bearer",
    expires_at: Math.floor(Date.now() / 1000) + 3600, expires_in: 3600, user: { id } };
  return `sb-127-auth-token=base64-${encode(session)}`;
}

test.beforeAll(async () => {
  authServer = createServer((req, res) => {
    res.setHeader("Content-Type", "application/json");
    const user = tokens.get(req.headers.authorization?.slice(7) ?? "");
    if (req.url === "/auth/v1/user" && user) res.end(JSON.stringify({ id: user }));
    else { res.statusCode = 401; res.end(JSON.stringify({ message: "Invalid token" })); }
  });
  await new Promise<void>((resolve) => authServer.listen(3424, "127.0.0.1", resolve));
  if (process.env.RUSTFORGE_TEST_DATABASE_ADMIN_URL) {
    admin = new Pool({ connectionString: process.env.RUSTFORGE_TEST_DATABASE_ADMIN_URL });
  }
});

test.afterAll(async () => {
  await admin?.end();
  await new Promise<void>((resolve, reject) => authServer.close((error) => error ? reject(error) : resolve()));
});

async function client(id: string) {
  return request.newContext({ baseURL: origin, extraHTTPHeaders: { Cookie: sessionCookie(id), Origin: origin } });
}

async function prepare(owner: APIRequestContext) {
  const result = await owner.post("/api/interviews", { data: {
    challengeId: "fundamentals/01-variables-and-mutability",
    version: "3bca2162545cf7ae40b41eabe6786ac7f296405d62800aec9527c9ade9616bc3",
    durationSeconds: 60,
  } });
  expect(result.status(), await result.text()).toBe(201);
  return result.json();
}

// Active rows are seeded exclusively by the disposable database's test administrator:
// production start remains blocked until there is a real evaluation reservation.
async function activate(id: string, elapsedSeconds = 0) {
  await admin.query(
    `WITH t AS (SELECT clock_timestamp() - $2::integer * interval '1 second' AS started)
     UPDATE rustforge_private.interviews SET status='active', started_at=t.started,
       deadline=t.started + duration_seconds * interval '1 second' FROM t WHERE id=$1`,
    [id, elapsedSeconds],
  );
}

test("start fails closed; deadline, ownership, save and submit remain transactional", async () => {
  test.skip(!process.env.RUSTFORGE_TEST_DATABASE_URL || !process.env.RUSTFORGE_TEST_DATABASE_ADMIN_URL,
    "Requires an isolated migrated test database and its test-only admin login.");
  const a = await client(users[0]);
  const b = await client(users[1]);
  const defaultDuration = await a.post("/api/interviews", { data: {
    challengeId: "fundamentals/01-variables-and-mutability",
    version: "3bca2162545cf7ae40b41eabe6786ac7f296405d62800aec9527c9ade9616bc3",
  } });
  expect(defaultDuration.status()).toBe(201);
  expect((await defaultDuration.json()).interview.durationSeconds).toBe(900);
  const prepared = await prepare(a);
  const { interview, workspace } = prepared;
  expect(interview.status).toBe("prepared");
  expect(interview.evaluation).toBe("unavailable");
  expect((await b.get(`/api/interviews/${interview.id}`)).status()).toBe(404);
  expect((await b.post(`/api/interviews/${interview.id}/start`)).status()).toBe(404);
  const start = await a.post(`/api/interviews/${interview.id}/start`);
  expect(start.status()).toBe(503);
  expect((await start.json()).error.code).toBe("evaluation_unavailable");
  expect((await (await a.get(`/api/interviews/${interview.id}`)).json()).interview.startedAt).toBeNull();
  expect((await a.put(`/api/workspaces/${workspace.id}/draft`, {
    data: { expectedHead: workspace.head, files: { "src/lib.rs": "not yet" } },
  })).status()).toBe(409);

  await activate(interview.id);
  const accepted = await a.put(`/api/workspaces/${workspace.id}/draft`, {
    data: { expectedHead: workspace.head, files: { "src/lib.rs": "accepted" }, journal: "Investigation notes", hintsRevealed: 1 },
  });
  expect(accepted.status()).toBe(200);
  const head = (await accepted.json()).workspace.head;
  const stale = await a.post(`/api/interviews/${interview.id}/submit`, {
    data: { expectedHead: workspace.head, files: { "src/lib.rs": "stale" } },
  });
  expect(stale.status()).toBe(409);
  expect((await stale.json()).error.code).toBe("conflict");
  const submitted = await a.post(`/api/interviews/${interview.id}/submit`, {
    data: { expectedHead: head, files: { "src/lib.rs": "final", "tests/learner_case.rs": "#[test] fn case() {}" } },
  });
  expect(submitted.status(), await submitted.text()).toBe(200);
  const frozen = (await submitted.json()).interview;
  expect(frozen).toMatchObject({ status: "submitted", frozenReason: "submitted", evaluation: "unavailable" });
  const current = (await (await a.get(`/api/workspaces/${workspace.id}`)).json()).workspace;
  expect(current.head).toBe(frozen.frozenRevision);
  expect(current.files["src/lib.rs"]).toBe("final");
  expect(current.journal).toBe("Investigation notes");
  expect(current.hintsRevealed).toBe(1);
  expect((await a.put(`/api/workspaces/${workspace.id}/draft`, { data: { expectedHead: current.head, files: {} } })).status()).toBe(409);
  expect((await a.post(`/api/interviews/${interview.id}/submit`, { data: { expectedHead: current.head } })).status()).toBe(409);
  expect((await admin.query("SELECT count(*)::int AS n FROM rustforge_private.interview_submissions WHERE interview_id=$1", [interview.id])).rows[0].n).toBe(1);
  await expect(admin.query("UPDATE rustforge_private.interviews SET frozen_reason='deadline' WHERE id=$1", [interview.id])).rejects.toThrow("immutable interview");

  const expired = await prepare(a);
  await activate(expired.interview.id, 61);
  const late = await a.put(`/api/workspaces/${expired.workspace.id}/draft`, {
    data: { expectedHead: expired.workspace.head, files: { "src/lib.rs": "late" } },
  });
  expect(late.status()).toBe(409);
  expect((await late.json()).error.code).toBe("interview_expired");
  const expiry = (await (await a.get(`/api/interviews/${expired.interview.id}`)).json()).interview;
  expect(expiry).toMatchObject({ status: "submitted", frozenReason: "deadline", frozenRevision: expired.workspace.head });
  expect((await (await a.get(`/api/workspaces/${expired.workspace.id}`)).json()).workspace.files).toEqual({});

  const race = await prepare(a);
  await activate(race.interview.id);
  const [save, submit] = await Promise.all([
    a.put(`/api/workspaces/${race.workspace.id}/draft`, { data: { expectedHead: race.workspace.head, files: { "src/lib.rs": "racing save" } } }),
    a.post(`/api/interviews/${race.interview.id}/submit`, { data: { expectedHead: race.workspace.head } }),
  ]);
  expect([save.status(), submit.status()].sort()).toEqual([200, 409]);
  if (save.status() === 200) {
    const newHead = (await save.json()).workspace.head;
    expect((await a.post(`/api/interviews/${race.interview.id}/submit`, { data: { expectedHead: newHead } })).status()).toBe(200);
  }
  const raceState = (await (await a.get(`/api/interviews/${race.interview.id}`)).json()).interview;
  const raceWorkspace = (await (await a.get(`/api/workspaces/${race.workspace.id}`)).json()).workspace;
  expect(raceState.frozenRevision).toBe(raceWorkspace.head);
  expect((await admin.query("SELECT count(*)::int AS n FROM rustforge_private.interview_submissions WHERE interview_id=$1", [race.interview.id])).rows[0].n).toBe(1);

  const scheduled = await prepare(a);
  await activate(scheduled.interview.id, 61);
  expect((await a.post("/api/interviews/expire")).status()).toBe(401);
  const sweep = await a.post("/api/interviews/expire", { headers: { Authorization: `Bearer ${secret}` } });
  expect(sweep.status()).toBe(200);
  expect((await sweep.json()).frozen).toBe(1);
  expect((await (await a.get(`/api/interviews/${scheduled.interview.id}`)).json()).interview.frozenReason).toBe("deadline");

  const deadlineRace = await prepare(a);
  await activate(deadlineRace.interview.id, 61);
  const [lateSave, lateSubmit] = await Promise.all([
    a.put(`/api/workspaces/${deadlineRace.workspace.id}/draft`, {
      data: { expectedHead: deadlineRace.workspace.head, files: { "src/lib.rs": "too late" } },
    }),
    a.post(`/api/interviews/${deadlineRace.interview.id}/submit`, {
      data: { expectedHead: deadlineRace.workspace.head, files: { "src/lib.rs": "also late" } },
    }),
  ]);
  expect([lateSave.status(), lateSubmit.status()]).toEqual([409, 409]);
  const deadlineState = (await (await a.get(`/api/interviews/${deadlineRace.interview.id}`)).json()).interview;
  expect(deadlineState).toMatchObject({ frozenReason: "deadline", frozenRevision: deadlineRace.workspace.head });
  expect((await admin.query("SELECT count(*)::int AS n FROM rustforge_private.interview_submissions WHERE interview_id=$1", [deadlineRace.interview.id])).rows[0].n).toBe(1);
  await a.dispose();
  await b.dispose();
});
