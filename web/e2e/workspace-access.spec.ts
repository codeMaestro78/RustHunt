import { createHash } from "node:crypto";
import { createServer, type Server } from "node:http";
import { Client } from "pg";
import { expect, request, test } from "@playwright/test";

// This local fake implements the provider boundary only in the test process.
const origin = "http://127.0.0.1:3413";
const users: Record<string, string> = {
  "a@example.test": "11111111-1111-4111-8111-111111111111",
  "b@example.test": "22222222-2222-4222-8222-222222222222",
};
const challenges = new Map<string, string>();
const issuedTokens = new Map<string, string>();
let authServer: Server;
const jwt = (id: string) => {
  const encode = (value: object) => Buffer.from(JSON.stringify(value)).toString("base64url");
  return `${encode({ alg: "HS256", typ: "JWT" })}.${encode({ sub: id, exp: Math.floor(Date.now() / 1000) + 3600 })}.test`;
};

test.beforeAll(async () => {
  authServer = createServer(async (req, res) => {
    const chunks: Buffer[] = [];
    for await (const chunk of req) chunks.push(Buffer.from(chunk));
    const body = chunks.length ? JSON.parse(Buffer.concat(chunks).toString()) : {};
    res.setHeader("Content-Type", "application/json");
    const send = (status: number, data: object) => { res.statusCode = status; res.end(JSON.stringify(data)); };
    if (req.url?.startsWith("/auth/v1/otp") && body.email === "limited@example.test") {
      return send(429, { code: "over_email_send_rate_limit", message: "Provider-specific diagnostic" });
    }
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
      return send(200, { access_token: token, refresh_token: "refresh", token_type: "bearer",
        expires_in: 3600, expires_at: Math.floor(Date.now() / 1000) + 3600, user: { id } });
    }
    if (req.url === "/auth/v1/user") {
      const id = issuedTokens.get(req.headers.authorization?.slice(7) ?? "");
      if (!id) return send(401, { message: "Invalid token" });
      return send(200, { id });
    }
    if (req.url?.startsWith("/auth/v1/logout")) return send(204, {});
    return send(404, { message: "Not found" });
  });
  await new Promise<void>((resolve) => authServer.listen(3414, "127.0.0.1", resolve));
});

test.afterAll(async () => {
  await new Promise<void>((resolve, reject) => authServer.close((error) => error ? reject(error) : resolve()));
});

test("verified sessions, ownership, path validation and concurrent CAS", async () => {
  test.skip(!process.env.RUSTFORGE_TEST_DATABASE_URL, "Requires an isolated migrated test database.");
  const a = await request.newContext({ baseURL: origin });
  const b = await request.newContext({ baseURL: origin });
  const anonymous = await request.newContext({ baseURL: origin });
  const providerLimited = await anonymous.post("/api/auth/sign-in", {
    headers: { Origin: origin }, data: { email: "limited@example.test" },
  });
  expect(providerLimited.status()).toBe(429);
  expect((await providerLimited.json()).error.code).toBe("sign_in_provider_limit");
  expect((await (await anonymous.get("/api/auth/session")).json()).signedIn).toBe(false);
  expect((await anonymous.get("/api/workspaces/11111111-1111-4111-8111-111111111111")).status()).toBe(401);
  expect((await anonymous.get("/api/workspaces")).status()).toBe(401);
  for (const [client, email] of [[a, "a@example.test"], [b, "b@example.test"]] as const) {
    const target = email === "a@example.test" ? "/workspaces/fundamentals/01-variables-and-mutability" : "//example.invalid";
    const login = await client.post(`/api/auth/sign-in?next=${encodeURIComponent(target)}`, { headers: { Origin: origin }, data: { email } });
    expect(login.status(), await login.text()).toBe(200);
    const callback = await client.get(`/api/auth/callback?code=${encodeURIComponent(email)}`, { maxRedirects: 0 });
    expect(callback.status(), await callback.text()).toBe(303);
    expect(callback.headers()["location"]).toBe(origin + (target.startsWith("//") ? "/progress" : target));
  }
  const session = await a.get("/api/auth/session");
  expect((await session.json()).signedIn).toBe(true);
  expect(session.headers()["cache-control"]).toContain("no-store");
  const create = { challengeId: "fundamentals/01-variables-and-mutability", version: "3bca2162545cf7ae40b41eabe6786ac7f296405d62800aec9527c9ade9616bc3" };
  expect((await a.post("/api/workspaces", { data: create })).status()).toBe(403);
  const created = await a.post("/api/workspaces", { headers: { Origin: origin }, data: create });
  expect(created.status()).toBe(201);
  const workspace = (await created.json()).workspace;
  expect(workspace.files).toEqual({});
  expect(workspace.journal).toBe("");
  expect(workspace.hintsRevealed).toBe(0);
  const unchanged = await a.put(`/api/workspaces/${workspace.id}/draft`, {
    headers: { Origin: origin }, data: { expectedHead: workspace.head, files: {} },
  });
  expect(unchanged.status()).toBe(200);
  expect((await unchanged.json()).workspace.head).toBe(workspace.head);
  const listing = await a.get("/api/workspaces");
  expect(listing.headers()["cache-control"]).toContain("no-store");
  expect((await listing.json()).workspaces).toEqual([expect.objectContaining({
    id: workspace.id, challengeId: create.challengeId, title: "Warehouse stock adjustment",
  })]);
  expect((await (await b.get("/api/workspaces")).json()).workspaces).toEqual([]);
  expect((await a.get("/api/workspaces?cursor=invalid")).status()).toBe(400);
  expect((await a.get("/api/workspaces?cursor=x&cursor=y")).status()).toBe(400);
  expect((await (await b.get(`/api/workspaces?cursor=${workspace.id}`)).json()).workspaces).toEqual([]);
  const interview = await a.post("/api/interviews", { headers: { Origin: origin }, data: create });
  expect(interview.status()).toBe(201);
  expect((await (await a.get("/api/workspaces")).json()).workspaces).toHaveLength(1);
  expect((await b.get(`/api/workspaces/${workspace.id}`)).status()).toBe(404);
  expect((await b.put(`/api/workspaces/${workspace.id}/draft`, {
    headers: { Origin: origin }, data: { expectedHead: workspace.head, files: {} },
  })).status()).toBe(404);
  for (const path of ["../src/lib.rs", "Cargo.toml", "tests/integration_tests.rs", "tests/learner_../bad.rs"]) {
    const invalid = await a.put(`/api/workspaces/${workspace.id}/draft`, {
      headers: { Origin: origin }, data: { expectedHead: workspace.head, files: { [path]: "x" } },
    });
    expect(invalid.status()).toBe(400);
  }
  const duplicate = await a.put(`/api/workspaces/${workspace.id}/draft`, {
    headers: { Origin: origin, "Content-Type": "application/json" },
    data: `{"expectedHead":"${workspace.head}","files":{"src/lib.rs":"a","src/lib.rs":"b"}}`,
  });
  expect(duplicate.status()).toBe(400);
  const save = (content: string) => a.put(`/api/workspaces/${workspace.id}/draft`, {
    headers: { Origin: origin }, data: { expectedHead: workspace.head, files: { "src/lib.rs": content } },
  });
  const results = await Promise.all([save("first"), save("second")]);
  expect(results.map((result) => result.status()).sort()).toEqual([200, 409]);
  const current = await a.get(`/api/workspaces/${workspace.id}`);
  expect(current.headers()["cache-control"]).toContain("no-store");
  const saved = (await current.json()).workspace;
  expect(saved.head).not.toBe(workspace.head);
  expect(["first", "second"]).toContain(saved.files["src/lib.rs"]);
  const notes = await a.put(`/api/workspaces/${workspace.id}/draft`, {
    headers: { Origin: origin }, data: { expectedHead: saved.head, files: saved.files, journal: "Reproduced on reload", hintsRevealed: 2 },
  });
  expect(notes.status()).toBe(200);
  const withNotes = (await notes.json()).workspace;
  expect((await (await a.get(`/api/workspaces/${workspace.id}`)).json()).workspace).toEqual(expect.objectContaining({ journal: "Reproduced on reload", hintsRevealed: 2 }));
  const invalidNotes = await a.put(`/api/workspaces/${workspace.id}/draft`, {
    headers: { Origin: origin }, data: { expectedHead: withNotes.head, files: saved.files, journal: "x", hintsRevealed: 4 },
  });
  expect(invalidNotes.status()).toBe(400);
  const learner = await a.put(`/api/workspaces/${workspace.id}/draft`, {
    headers: { Origin: origin }, data: { expectedHead: withNotes.head, files: { "tests/learner_regression_1.rs": "#[test] fn works() {}" } },
  });
  expect(learner.status()).toBe(200);
  const legacySaved = (await learner.json()).workspace;
  expect(legacySaved.files["tests/learner_regression_1.rs"]).toContain("works");
  expect(legacySaved).toEqual(expect.objectContaining({ journal: "Reproduced on reload", hintsRevealed: 2 }));
  for (let i = 0; i < 21; i++) {
    expect((await a.post("/api/workspaces", { headers: { Origin: origin }, data: create })).status()).toBe(201);
  }
  const firstPage = await (await a.get("/api/workspaces")).json();
  expect(firstPage.workspaces).toHaveLength(20);
  expect(firstPage.nextCursor).toBeTruthy();
  expect(firstPage.workspaces[0]).not.toHaveProperty("files");
  const secondPage = await (await a.get(`/api/workspaces?cursor=${firstPage.nextCursor}`)).json();
  expect(secondPage.workspaces).toHaveLength(2);
  expect(secondPage.nextCursor).toBeNull();
  expect(new Set([...firstPage.workspaces, ...secondPage.workspaces].map((item) => item.id)).size).toBe(22);
  const tooMany = Object.fromEntries(Array.from({ length: 17 }, (_, index) => [`tests/learner_test_${index}.rs`, ""]));
  const head = (await (await a.get(`/api/workspaces/${workspace.id}`)).json()).workspace.head;
  expect((await a.put(`/api/workspaces/${workspace.id}/draft`, {
    headers: { Origin: origin }, data: { expectedHead: head, files: tooMany },
  })).status()).toBe(400);
  const source = "\\".repeat(200 * 1024);
  const escapedDraft = await a.put(`/api/workspaces/${workspace.id}/draft`, {
    headers: { Origin: origin },
    data: { expectedHead: head, files: { "src/lib.rs": source }, journal: "z".repeat(64 * 1024), hintsRevealed: 2 },
  });
  expect(escapedDraft.status(), await escapedDraft.text()).toBe(200);
  const escapedWorkspace = (await escapedDraft.json()).workspace;
  expect(escapedWorkspace.files["src/lib.rs"]).toBe(source);
  const tooLarge = await a.put(`/api/workspaces/${workspace.id}/draft`, {
    headers: { Origin: origin },
    data: { expectedHead: escapedWorkspace.head, files: { "src/lib.rs": "x".repeat(256 * 1024) } },
  });
  expect(tooLarge.status()).toBe(413);
  expect((await tooLarge.json()).error.message).toBe("File overlay exceeds 256 KiB.");
  expect((await (await a.get(`/api/workspaces/${workspace.id}`)).json()).workspace.head).toBe(escapedWorkspace.head);
  const testDatabase = new URL(process.env.RUSTFORGE_TEST_DATABASE_URL!);
  expect(["localhost", "127.0.0.1", "[::1]"]).toContain(testDatabase.hostname);
  const fixture = new Client({ connectionString: testDatabase.href });
  await fixture.connect();
  try {
    await fixture.query(`INSERT INTO rustforge_private.revisions (id, workspace_id, files)
      SELECT gen_random_uuid(), $1, '{}'::jsonb FROM generate_series(1, 300)`, [workspace.id]);
  } finally {
    await fixture.end();
  }
  const limited = await a.put(`/api/workspaces/${workspace.id}/draft`, {
    headers: { Origin: origin }, data: { expectedHead: escapedWorkspace.head, files: { "src/lib.rs": "next attempt" } },
  });
  expect(limited.status()).toBe(429);
  expect((await limited.json()).error.code).toBe("save_limit");
  expect((await (await a.get(`/api/workspaces/${workspace.id}`)).json()).workspace.head).toBe(escapedWorkspace.head);
  expect((await a.post("/api/auth/sign-out", { headers: { Origin: origin } })).status()).toBe(200);
  expect((await (await a.get("/api/auth/session")).json()).signedIn).toBe(false);
  expect((await a.get(`/api/workspaces/${workspace.id}`)).status()).toBe(401);
  await a.dispose();
  await b.dispose();
  await anonymous.dispose();
});

test("run admission rejects cross-origin and anonymous requests and fails closed for authenticated requests", async () => {
  const client = await request.newContext({ baseURL: origin });
  const body = { workspaceId: "33333333-3333-4333-8333-333333333333", revisionId: "44444444-4444-4444-8444-444444444444", action: "check", requestKey: "55555555-5555-4555-8555-555555555555" };
  expect((await client.post("/api/runs", { data: body })).status()).toBe(403);
  expect((await client.post("/api/runs", { headers: { Origin: origin }, data: body })).status()).toBe(401);
  const login = await client.post("/api/auth/sign-in", { headers: { Origin: origin }, data: { email: "a@example.test" } });
  expect(login.status()).toBe(200);
  expect((await client.get("/api/auth/callback?code=a%40example.test", { maxRedirects: 0 })).status()).toBe(303);
  expect((await client.post("/api/runs", { headers: { Origin: origin }, data: { ...body, action: "run" } })).status()).toBe(400);
  expect((await client.post("/api/runs", { headers: { Origin: origin }, data: { ...body, revisionId: "bad" } })).status()).toBe(400);
  expect((await client.post("/api/runs", { headers: { Origin: origin }, data: { ...body, files: {} } })).status()).toBe(400);
  expect((await client.post("/api/runs", { headers: { Origin: "https://attacker.example" }, data: body })).status()).toBe(403);
  expect((await client.post("/api/runs", { headers: { Origin: origin }, data: { ...body, action: "test" } })).status()).toBe(503);
  const denied = await client.post("/api/runs", { headers: { Origin: origin }, data: body });
  expect(denied.status()).toBe(503);
  expect((await denied.json()).error.code).toBe("execution_unavailable");
  expect(denied.headers()["cache-control"]).toContain("no-store");
  await client.dispose();
});
