import { expect, test } from "@playwright/test";
import catalog from "../src/generated/catalog.json";

const id = "11111111-1111-4111-8111-111111111111";
const head1 = "22222222-2222-4222-8222-222222222222";
const head2 = "33333333-3333-4333-8333-333333333333";
const challengeId = "fundamentals/01-variables-and-mutability";
const version = catalog.previews[challengeId].version;
const base = { id, challengeId, version, head: head1, files: {}, createdAt: "2026-01-01T00:00:00.000Z" };
const editor = (page: import("@playwright/test").Page) => page.getByLabel("Source editor, src/lib.rs");

test.use({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true });

test("signed-in status remains visible when opening a preview and reloading", async ({ page }) => {
  await page.route("**/api/auth/session", (route) => route.fulfill({ json: { signedIn: true } }));
  await page.goto(`/workspaces/${challengeId}`);
  const nav = page.getByRole("navigation", { name: "Main navigation" });
  await expect(nav.getByText("Signed in", { exact: true })).toBeVisible();
  await expect(nav.getByRole("link", { name: "Sign in", exact: true })).toHaveCount(0);
  await expect(page.getByRole("link", { name: "Sign in", exact: true })).toHaveCount(0);
  await page.reload();
  await expect(nav.getByText("Signed in", { exact: true })).toBeVisible();
});

test("sign-in status reports service failures without claiming the user is signed out", async ({ page }) => {
  await page.route("**/api/auth/session", (route) => route.fulfill({ status: 503, json: { error: { message: "Unavailable" } } }));
  await page.goto(`/workspaces/${challengeId}`);
  const nav = page.getByRole("navigation", { name: "Main navigation" });
  await expect(nav.getByText("Sign-in status unavailable")).toBeVisible();
  await expect(nav.getByText("Signed in", { exact: true })).toHaveCount(0);
});

test("signing out updates the navigation without a reload", async ({ page }) => {
  let signedIn = true;
  await page.route("**/api/auth/session", (route) => route.fulfill({ json: { signedIn } }));
  await page.route("**/api/auth/sign-out", (route) => { signedIn = false; return route.fulfill({ json: { ok: true } }); });
  await page.goto("/sign-out");
  const nav = page.getByRole("navigation", { name: "Main navigation" });
  await expect(nav.getByText("Signed in", { exact: true })).toBeVisible();
  await page.getByRole("button", { name: "Sign out and clear account drafts" }).click();
  await expect(nav.getByRole("link", { name: "Sign in", exact: true })).toBeVisible();
  await expect(nav.getByText("Signed in", { exact: true })).toHaveCount(0);
});

test("lists saved workspaces and loads more", async ({ page }) => {
  await page.route("**/api/workspaces**", (route) => {
    const cursor = new URL(route.request().url()).searchParams.get("cursor");
    return route.fulfill({ json: cursor
      ? { workspaces: [{ id: "second", title: "Second challenge", challengeId: "beginner/second", createdAt: base.createdAt, updatedAt: base.createdAt }], nextCursor: null }
      : { workspaces: [{ id, title: "Warehouse stock adjustment", challengeId, createdAt: base.createdAt, updatedAt: base.createdAt }], nextCursor: id } });
  });
  await page.goto("/progress");
  await expect(page.getByRole("link", { name: "Warehouse stock adjustment" })).toHaveAttribute("href", `/saved/${id}`);
  await page.getByRole("button", { name: "Load more" }).click();
  await expect(page.getByRole("link", { name: "Second challenge" })).toBeVisible();
  await expect(page.getByRole("button", { name: "Load more" })).toHaveCount(0);
});

test("workspace list prompts anonymous visitors to sign in", async ({ page }) => {
  await page.route("**/api/workspaces", (route) => route.fulfill({ status: 401, json: { error: { message: "Sign in is required." } } }));
  await page.goto("/progress");
  const alert = page.getByRole("alert").filter({ hasText: "Sign in is required." });
  await expect(alert).toBeVisible();
  await expect(alert.getByRole("link", { name: "Sign in" })).toBeVisible();
});

test("preview edits from different tabs retain separate recovery copies", async ({ page, context }) => {
  await page.goto(`/workspaces/${challengeId}`);
  await editor(page).fill("first tab draft");
  const first = await editor(page).inputValue();
  const other = await context.newPage();
  await other.goto(`/workspaces/${challengeId}`);
  await editor(other).fill("second tab draft");
  const second = await editor(other).inputValue();
  await editor(page).fill("first tab newer draft");
  const copies = await page.evaluate(() => Object.entries(localStorage)
    .filter(([key]) => key.startsWith("rustforge:preview-recovery:"))
    .map(([, value]) => JSON.parse(value).files["src/lib.rs"]));
  expect(copies).toContain(first);
  expect(copies).toContain(second);
  await page.reload();
  await page.getByText(/Recover a preview draft/).click();
  await expect(page.getByRole("button", { name: /Recover preview draft/ }).first()).toBeVisible();
});

test("creates a pinned workspace and preserves the preview draft for recovery", async ({ page }) => {
  let created: unknown;
  await page.route("**/api/workspaces", (route) => {
    created = route.request().postDataJSON();
    return route.fulfill({ status: 201, json: { workspace: base } });
  });
  await page.route(`**/api/workspaces/${id}`, (route) => route.fulfill({ json: { workspace: base } }));
  await page.goto(`/workspaces/${challengeId}`);
  await editor(page).fill("preview edit");
  const previewDraft = await editor(page).inputValue();
  expect(previewDraft).toContain("preview edit");
  await page.getByRole("button", { name: "Create account workspace" }).click();
  await expect(page).toHaveURL(`/saved/${id}`);
  expect(created).toEqual({ challengeId, version });
  await page.getByText(/Recover a local draft/).click();
  await page.getByRole("button", { name: /Recover draft/ }).first().click();
  await expect(editor(page)).toHaveValue(previewDraft);
  await expect(page.getByText("Workspace has unsynced changes")).toBeVisible();
});

test("account save uses CAS and retains edits made while saving", async ({ page }) => {
  let release!: () => void;
  const wait = new Promise<void>((resolve) => { release = resolve; });
  let body: { expectedHead: string; files: Record<string, string> } | undefined;
  await page.route(`**/api/workspaces/${id}`, (route) => route.fulfill({ json: { workspace: base } }));
  await page.route(`**/api/workspaces/${id}/draft`, async (route) => {
    body = route.request().postDataJSON();
    await wait;
    await route.fulfill({ json: { workspace: { ...base, head: head2, files: body!.files } } });
  });
  await page.goto(`/saved/${id}`);
  await editor(page).fill("first edit");
  await page.getByRole("button", { name: "Save workspace to account" }).click();
  await editor(page).fill("newer edit");
  release();
  await expect(page.getByText("Earlier workspace saved; newer edits remain unsynced.")).toBeVisible();
  expect(body).toEqual({ expectedHead: head1, files: { "src/lib.rs": "first edit" }, journal: "", hintsRevealed: 0 });
  await page.reload();
  await page.getByText(/Recover a local draft/).click();
  await page.getByRole("button", { name: /Recover draft/ }).first().click();
  await expect(editor(page)).toHaveValue("newer edit");
});

test("resumes the only matching local draft automatically after reload", async ({ page }) => {
  await page.route(`**/api/workspaces/${id}`, (route) => route.fulfill({ json: { workspace: base } }));
  await page.goto(`/saved/${id}`);
  await editor(page).fill("unfinished investigation");
  await page.reload();
  await expect(editor(page)).toHaveValue("unfinished investigation");
  await expect(page.getByText("Workspace has unsynced changes")).toBeVisible();
  await editor(page).fill("continued investigation");
  await page.reload();
  await expect(editor(page)).toHaveValue("continued investigation");
});

test("account journal and hint state load and save with the revision", async ({ page }) => {
  let sent: Record<string, unknown> | undefined;
  await page.route(`**/api/workspaces/${id}`, (route) => route.fulfill({ json: { workspace: { ...base, journal: "Saved investigation", hintsRevealed: 1 } } }));
  await page.route(`**/api/workspaces/${id}/draft`, (route) => {
    sent = route.request().postDataJSON();
    return route.fulfill({ json: { workspace: { ...base, head: head2, ...sent } } });
  });
  await page.goto(`/saved/${id}`);
  await page.getByRole("button", { name: "Journal", exact: true }).first().click();
  const journal = page.getByRole("textbox", { name: "Investigation notes" });
  await expect(journal).toHaveValue("Saved investigation");
  await journal.fill("Continued investigation");
  await page.getByRole("button", { name: "Save workspace to account" }).click();
  await expect(page.getByText("Workspace saved to your account.")).toBeVisible();
  expect(sent).toMatchObject({ expectedHead: head1, journal: "Continued investigation", hintsRevealed: 1 });
});

test("conflict and recovery copies survive refresh and another tab", async ({ page, context }) => {
  let latest = false;
  await context.route(`**/api/workspaces/${id}`, (route) => route.fulfill({ json: { workspace: latest ? { ...base, head: head2, files: { "src/lib.rs": "remote edit" } } : base } }));
  await context.route(`**/api/workspaces/${id}/draft`, (route) => { latest = true; return route.fulfill({ status: 409, json: { error: { code: "conflict", message: "Conflict" } } }); });
  await page.goto(`/saved/${id}`);
  await editor(page).fill("my unsynced edit");
  const other = await context.newPage();
  await other.goto(`/saved/${id}`);
  await editor(other).fill("other tab edit");
  await page.getByRole("button", { name: "Save workspace to account" }).click();
  await expect(page.getByText(/The account revision changed/)).toBeVisible();
  await expect(editor(page)).toHaveValue("my unsynced edit");
  await page.getByText("Compare browser draft with account files").click();
  const comparison = page.getByRole("region", { name: "Changes in src/lib.rs" });
  await expect(comparison).toContainText("my unsynced edit");
  await expect(comparison).toContainText("remote edit");
  await page.reload();
  await page.getByText(/Recover a local draft/).click();
  const recover = page.getByRole("button", { name: /Recover draft/ });
  expect(await recover.count()).toBeGreaterThanOrEqual(2);
  await recover.first().click();
  await expect(page.getByText(/The account revision changed/)).toBeVisible();
  await expect(page.getByRole("button", { name: "Save workspace to account" })).toBeDisabled();
  const values = await page.evaluate(() => Object.entries(localStorage).filter(([key]) => key.startsWith("rustforge:account-draft:")).map(([, value]) => JSON.parse(value).draft.files["src/lib.rs"]));
  expect(values).toContain("my unsynced edit");
  expect(values).toContain("other tab edit");
});

test("email link and sign out protect local account drafts", async ({ page }) => {
  let email = "";
  await page.route("**/api/auth/sign-in", (route) => { email = route.request().postDataJSON().email; return route.fulfill({ json: { ok: true } }); });
  await page.route("**/api/auth/sign-out", (route) => route.fulfill({ json: { ok: true } }));
  await page.goto("/sign-in");
  await page.getByLabel("Email address").fill("learner@example.test");
  await page.getByRole("button", { name: "Send sign-in link" }).click();
  await expect(page.getByText(/same browser/).last()).toBeVisible();
  expect(email).toBe("learner@example.test");
  await page.evaluate(() => { localStorage.setItem("rustforge:account-draft:example:one", "unsynced"); localStorage.setItem("rustforge:preview:example", "preview"); });
  await page.goto("/sign-out");
  const signOut = page.getByRole("button", { name: "Sign out and clear account drafts" });
  await expect(signOut).toBeDisabled();
  const download = page.waitForEvent("download");
  await page.getByRole("button", { name: "Export local account drafts" }).click();
  await download;
  await signOut.click();
  await expect(page.getByText(/Signed out\. Local account/)).toBeVisible();
  expect(await page.evaluate(() => localStorage.getItem("rustforge:account-draft:example:one"))).toBeNull();
  expect(await page.evaluate(() => localStorage.getItem("rustforge:preview:example"))).toBe("preview");
});

test("a workspace service failure offers retry instead of sign in", async ({ page }) => {
  await page.route(`**/api/workspaces/${id}`, (route) => route.fulfill({ status: 503, json: { error: { message: "Service unavailable." } } }));
  await page.goto(`/saved/${id}`);
  await expect(page.getByRole("main").getByRole("alert")).toHaveText("Service unavailable.");
  await expect(page.getByRole("button", { name: "Try again" })).toBeVisible();
  await expect(page.getByRole("main").getByRole("link", { name: "Sign in" })).toHaveCount(0);
});

test("sign-out remains confirmed if browser storage fails after the server responds", async ({ page }) => {
  await page.route("**/api/auth/sign-out", async (route) => {
    await page.evaluate(() => {
      Object.defineProperty(Storage.prototype, "length", { get() { throw new Error("storage unavailable"); }, configurable: true });
    });
    await route.fulfill({ json: { ok: true } });
  });
  await page.goto("/sign-out");
  await page.getByRole("button", { name: "Sign out and clear account drafts" }).click();
  await expect(page.getByRole("status").filter({ hasText: "Signed out. Browser storage could not be cleared" })).toBeVisible();
});

test("Google sign-in reports a configuration failure and allows retry", async ({ page }) => {
  let calls = 0;
  await page.route("**/api/auth/google", (route) => {
    calls++;
    return route.fulfill({ status: 503, json: { error: { message: "Unable to start Google sign-in. Please try again." } } });
  });
  await page.goto("/sign-in");
  const button = page.getByRole("button", { name: "Continue with Google" });
  await button.click();
  await expect(page.getByRole("main").getByRole("alert")).toHaveText("Unable to start Google sign-in. Please try again.");
  await expect(button).toBeEnabled();
  await button.click();
  expect(calls).toBe(2);
});

test("sign-in identifies which action is pending", async ({ page }) => {
  let release!: () => void;
  const wait = new Promise<void>((resolve) => { release = resolve; });
  await page.route("**/api/auth/sign-in", async (route) => {
    await wait;
    await route.fulfill({ json: { ok: true } });
  });
  await page.goto("/sign-in");
  await page.getByLabel("Email address").fill("learner@example.test");
  await page.getByRole("button", { name: "Send sign-in link" }).click();
  await expect(page.getByRole("button", { name: "Sending…" })).toBeDisabled();
  await expect(page.getByRole("button", { name: "Continue with Google" })).toBeDisabled();
  release();
  await expect(page.getByRole("status").filter({ hasText: "Check your email" })).toBeVisible();
  await expect(page.getByRole("button", { name: "Continue with Google" })).toBeEnabled();
});

test("workspace list retries an initial service failure", async ({ page }) => {
  let attempts = 0;
  let ready = false;
  await page.route("**/api/workspaces", (route) => {
    attempts++;
    return !ready
      ? route.fulfill({ status: 503, json: { error: { message: "Service unavailable." } } })
      : route.fulfill({ json: { workspaces: [{ id, title: "Warehouse stock adjustment", challengeId, createdAt: base.createdAt, updatedAt: base.createdAt }], nextCursor: null } });
  });
  await page.goto("/progress");
  await expect(page.getByRole("button", { name: "Try again" })).toBeVisible();
  ready = true;
  await page.getByRole("button", { name: "Try again" }).click();
  await expect(page.getByRole("link", { name: "Warehouse stock adjustment" })).toBeVisible();
  expect(attempts).toBeGreaterThanOrEqual(2);
});

test("workspace list retries a failed next page without losing loaded work", async ({ page }) => {
  let attempts = 0;
  await page.route("**/api/workspaces**", (route) => {
    if (!new URL(route.request().url()).searchParams.has("cursor")) {
      return route.fulfill({ json: { workspaces: [{ id, title: "First challenge", challengeId, createdAt: base.createdAt, updatedAt: base.createdAt }], nextCursor: id } });
    }
    attempts++;
    return attempts === 1
      ? route.fulfill({ status: 503, json: { error: { message: "Service unavailable." } } })
      : route.fulfill({ json: { workspaces: [{ id: "second", title: "Second challenge", challengeId, createdAt: base.createdAt, updatedAt: base.createdAt }], nextCursor: null } });
  });
  await page.goto("/progress");
  await page.getByRole("button", { name: "Load more" }).click();
  await page.getByRole("button", { name: "Try again" }).click();
  await expect(page.getByRole("link", { name: "First challenge" })).toBeVisible();
  await expect(page.getByRole("link", { name: "Second challenge" })).toBeVisible();
  expect(attempts).toBe(2);
});

test("workspace list does not expose internal service errors", async ({ page }) => {
  await page.route("**/api/workspaces", (route) => route.fulfill({ status: 500, json: { error: { message: "Internal credential detail" } } }));
  await page.goto("/progress");
  await expect(page.getByRole("main").getByRole("alert")).toContainText("The service could not complete the request");
  await expect(page.getByText("Internal credential detail")).toHaveCount(0);
});
