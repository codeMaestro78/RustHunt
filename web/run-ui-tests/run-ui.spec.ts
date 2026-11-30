import { expect, test } from "@playwright/test";
import catalog from "../src/generated/catalog.json";
const challengeId = "fundamentals/01-variables-and-mutability";
const id = "11111111-1111-4111-8111-111111111111";
const head = "22222222-2222-4222-8222-222222222222";
const nextHead = "33333333-3333-4333-8333-333333333333";
const runId = "44444444-4444-4444-8444-444444444444";
const starter = catalog.previews[challengeId];
const challenge = catalog.challenges.find((item) => item.id === challengeId)!;
const base = { id, challengeId, version: starter.version, head, files: {}, journal: "", hintsRevealed: 0, createdAt: "2026-01-01T00:00:00.000Z" };

test("saved revision is checked; output links back to its snapshot after later edits", async ({ page }) => {
  await page.route(`**/api/workspaces/${id}`, (route) => route.fulfill({ json: { workspace: base } }));
  await page.route("**/api/challenges/fundamentals/01-variables-and-mutability/workspace", (route) => route.fulfill({ json: { preview: { ...starter, challenge: { ...challenge, executionAvailable: true } } } }));
  let sent: Record<string, unknown> | undefined;
  await page.route(`**/api/workspaces/${id}/draft`, (route) => route.fulfill({ json: { workspace: { ...base, ...route.request().postDataJSON(), head: nextHead } } }));
  await page.route("**/api/runs", (route) => { sent = route.request().postDataJSON(); return route.fulfill({ status: 202, json: { runId } }); });
  const output = JSON.stringify({ reason: "compiler-message", message: { level: "error", message: "example diagnostic", code: { code: "E0384" }, spans: [{ file_name: "challenge/src/lib.rs", is_primary: true, byte_start: 0, byte_end: 3 }] } });
  await page.route(`**/api/runs/${runId}?*`, (route) => route.fulfill({ json: { run: { status: "terminal", terminalReason: "failed", cancelRequested: false }, events: [{ seq: 1, kind: "stdout", payload: { text: output } }], nextCursor: 1, hasMore: false } }));
  await page.route(`**/api/workspaces/${id}/active-run`, (route) => route.fulfill({ json: { run: null } }));
  await page.goto(`/saved/${id}`);
  const editor = page.getByRole("textbox", { name: "Source editor, src/lib.rs" });
  await editor.fill("abc saved snapshot");
  await expect(page.getByRole("button", { name: "Check saved code" })).toBeDisabled();
  await page.getByRole("button", { name: "Save workspace to account" }).click();
  await expect(page.getByRole("button", { name: "Check saved code" })).toBeEnabled();
  await page.getByRole("button", { name: "Check saved code" }).click();
  await expect(page.getByRole("button", { name: /example diagnostic/ })).toBeVisible();
  expect(sent).toMatchObject({ workspaceId: id, revisionId: nextHead, action: "check" });
  await page.getByRole("button", { name: "Code", exact: true }).click();
  await editor.fill("later unsaved edit");
  await page.getByRole("button", { name: "Output", exact: true }).first().click();
  await page.getByRole("button", { name: /example diagnostic/ }).click();
  await expect(editor).toHaveValue("abc saved snapshot");
  await expect(editor).toHaveAttribute("readonly", "");
  await page.getByRole("button", { name: "Open current file" }).click();
  await expect(editor).toHaveValue("later unsaved edit");
});

test("unqualified challenges never allow check or test", async ({ page }) => {
  await page.route(`**/api/workspaces/${id}`, (route) => route.fulfill({ json: { workspace: base } }));
  await page.route("**/api/challenges/fundamentals/01-variables-and-mutability/workspace", (route) => route.fulfill({ json: { preview: { ...starter, challenge } } }));
  await page.route(`**/api/workspaces/${id}/active-run`, (route) => route.fulfill({ json: { run: null } }));
  await page.goto(`/saved/${id}`);
  await expect(page.getByRole("button", { name: "Check saved code" })).toBeDisabled();
  await expect(page.getByRole("button", { name: "Test saved code" })).toBeDisabled();
  await expect(page.getByText("Code execution is unavailable for this challenge.")).toBeVisible();
});

test("unavailable runner reports failure without changing the saved workspace", async ({ page }) => {
  await page.route(`**/api/workspaces/${id}`, (route) => route.fulfill({ json: { workspace: base } }));
  await page.route("**/api/challenges/fundamentals/01-variables-and-mutability/workspace", (route) => route.fulfill({ json: { preview: { ...starter, challenge: { ...challenge, executionAvailable: true } } } }));
  await page.route("**/api/runs", (route) => route.fulfill({ status: 503, json: { error: { code: "execution_unavailable", message: "Code execution is not available yet. Your workspace is unchanged." } } }));
  await page.route(`**/api/workspaces/${id}/active-run`, (route) => route.fulfill({ json: { run: null } }));
  await page.goto(`/saved/${id}`);
  const editor = page.getByRole("textbox", { name: "Source editor, src/lib.rs" });
  const before = await editor.inputValue();
  await page.getByRole("button", { name: "Check saved code" }).click();
  await expect(page.getByRole("main").getByRole("alert")).toContainText("Code execution is not available yet");
  await expect(editor).toHaveValue(before);
  await expect(page.getByText("Run output", { exact: true })).toHaveCount(0);
});


test("reload recovers the owner's run and displays its immutable snapshot", async ({ page }) => {
  await page.route(`**/api/workspaces/${id}`, (route) => route.fulfill({ json: { workspace: { ...base, files: { "src/lib.rs": "newer revision" }, head: nextHead } } }));
  await page.route("**/api/challenges/fundamentals/01-variables-and-mutability/workspace", (route) => route.fulfill({ json: { preview: { ...starter, challenge: { ...challenge, executionAvailable: true } } } }));
  await page.route(`**/api/workspaces/${id}/active-run`, (route) => route.fulfill({ json: { run: { id: runId, revisionId: head, challengeId, version: starter.version, action: "check", status: "terminal", files: { "src/lib.rs": "old snapshot" } } } }));
  const output = JSON.stringify({ reason: "compiler-message", message: { level: "error", message: "old diagnostic", code: { code: "E0384" }, spans: [{ file_name: "challenge/src/lib.rs", is_primary: true, byte_start: 0, byte_end: 3 }] } });
  await page.route(`**/api/runs/${runId}?*`, (route) => route.fulfill({ json: { run: { status: "terminal", terminalReason: "failed", cancelRequested: false }, events: [{ seq: 1, kind: "stdout", payload: { text: output } }], nextCursor: 1, hasMore: false } }));
  await page.goto(`/saved/${id}`);
  await page.getByRole("button", { name: "Output", exact: true }).first().click();
  await page.getByRole("button", { name: /old diagnostic/ }).click();
  const editor = page.getByRole("textbox", { name: "Source editor, src/lib.rs" });
  await expect(editor).toHaveValue("old snapshot");
  await expect(editor).toHaveAttribute("readonly", "");
  await page.getByRole("button", { name: "Open current file" }).click();
  await expect(editor).toHaveValue("newer revision");
});

test("a polling failure retains the run and permits retry without admitting another", async ({ page }) => {
  await page.route(`**/api/workspaces/${id}`, (route) => route.fulfill({ json: { workspace: base } }));
  await page.route("**/api/challenges/fundamentals/01-variables-and-mutability/workspace", (route) => route.fulfill({ json: { preview: { ...starter, challenge: { ...challenge, executionAvailable: true } } } }));
  await page.route(`**/api/workspaces/${id}/active-run`, (route) => route.fulfill({ json: { run: { id: runId, revisionId: head, challengeId, version: starter.version, action: "check", status: "running", files: {} } } }));
  let calls = 0;
  await page.route(`**/api/runs/${runId}?*`, (route) => ++calls === 1
    ? route.fulfill({ status: 503, json: { error: { message: "Service unavailable." } } })
    : route.fulfill({ json: { run: { status: "terminal", terminalReason: "passed", cancelRequested: false }, events: [], nextCursor: 0, hasMore: false } }));
  await page.goto(`/saved/${id}`);
  await page.getByRole("button", { name: "Output", exact: true }).first().click();
  await expect(page.getByRole("button", { name: "Retry results" })).toBeVisible();
  await expect(page.getByRole("button", { name: "Check saved code" })).toBeDisabled();
  await expect(page.getByRole("button", { name: "Cancel run" })).toBeVisible();
  await page.getByRole("button", { name: "Retry results" }).click();
  await expect(page.getByText("Check · Passed", { exact: true })).toBeVisible();
});

test("recovery failure blocks new runs until recovery succeeds", async ({ page }) => {
  await page.route(`**/api/workspaces/${id}`, (route) => route.fulfill({ json: { workspace: base } }));
  await page.route("**/api/challenges/fundamentals/01-variables-and-mutability/workspace", (route) => route.fulfill({ json: { preview: { ...starter, challenge: { ...challenge, executionAvailable: true } } } }));
  let recovered = false;
  await page.route(`**/api/workspaces/${id}/active-run`, (route) => !recovered
    ? route.fulfill({ status: 503, json: { error: { message: "Service unavailable." } } })
    : route.fulfill({ json: { run: null } }));
  await page.goto(`/saved/${id}`);
  await expect(page.getByText("Unable to check for an existing run.")).toBeVisible();
  await expect(page.getByRole("button", { name: "Check saved code" })).toBeDisabled();
  recovered = true;
  await page.getByRole("button", { name: "Try again" }).click();
  await expect(page.getByRole("button", { name: "Check saved code" })).toBeEnabled();
});

test("a recovered run keeps cancellation acknowledged across a stale poll", async ({ page }) => {
  await page.route(`**/api/workspaces/${id}`, (route) => route.fulfill({ json: { workspace: base } }));
  await page.route("**/api/challenges/fundamentals/01-variables-and-mutability/workspace", (route) => route.fulfill({ json: { preview: { ...starter, challenge: { ...challenge, executionAvailable: true } } } }));
  await page.route(`**/api/workspaces/${id}/active-run`, (route) => route.fulfill({ json: { run: { id: runId, revisionId: head, challengeId, version: starter.version, action: "check", status: "running", files: {} } } }));
  let releasePoll!: () => void;
  const pendingPoll = new Promise<void>((resolve) => { releasePoll = resolve; });
  await page.route(`**/api/runs/${runId}?*`, async (route) => {
    await pendingPoll;
    await route.fulfill({ json: { run: { status: "running", terminalReason: null, cancelRequested: false }, events: [], nextCursor: 0, hasMore: false } });
  });
  await page.route(`**/api/runs/${runId}/cancel`, (route) => route.fulfill({ json: { ok: true } }));

  await page.goto(`/saved/${id}`);
  try {
    await page.getByRole("button", { name: "Cancel run" }).click();
    await expect(page.getByRole("button", { name: "Cancellation requested" })).toBeDisabled();
  } finally {
    releasePoll();
  }
  await page.getByRole("button", { name: "Output", exact: true }).first().click();
  await expect(page.getByText("Check · running", { exact: true })).toBeVisible();
  await expect(page.getByRole("button", { name: "Cancellation requested" })).toBeDisabled();
});
