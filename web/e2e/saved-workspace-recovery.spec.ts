import { readFile } from "node:fs/promises";
import { expect, test } from "@playwright/test";
import catalog from "../src/generated/catalog.json";

const id = "11111111-1111-4111-8111-111111111111";
const challengeId = "fundamentals/01-variables-and-mutability";
const challenge = catalog.challenges.find((item) => item.id === challengeId)!;
const preview = { ...catalog.previews[challengeId], challenge };
const workspace = {
  id, challengeId, version: preview.version,
  head: "22222222-2222-4222-8222-222222222222",
  files: { "src/lib.rs": "// account revision" },
  journal: "Keep this investigation",
  hintsRevealed: 1,
  createdAt: "2026-01-01T00:00:00.000Z",
};

test("exports saved work when loading its editor fails, then retries in place", async ({ page }) => {
  let workspaceRequests = 0;
  let catalogRequests = 0;
  let catalogAvailable = false;
  const localDraftKey = `rustforge:account-draft:${id}:local`;
  await page.addInitScript(({ key, version, head }) => {
    localStorage.setItem(key, JSON.stringify({
      version, head, draft: { files: { "src/lib.rs": "// browser recovery" }, journal: "", hintsRevealed: 1 },
    }));
  }, { key: localDraftKey, version: workspace.version, head: workspace.head });
  await page.route("**/api/auth/session", (route) => route.fulfill({ json: { signedIn: true } }));
  await page.route(`**/api/workspaces/${id}`, (route) => {
    workspaceRequests++;
    return route.fulfill({ json: { workspace } });
  });
  await page.route(`**/api/challenges/${challengeId}/workspace`, (route) => {
    catalogRequests++;
    return catalogAvailable
      ? route.fulfill({ json: { preview } })
      : route.fulfill({ status: 503, json: { error: { message: "Service unavailable." } } });
  });

  await page.goto(`/saved/${id}`);
  await expect(page.getByRole("heading", { name: "Workspace editor unavailable" })).toBeVisible();
  const exportButton = page.getByRole("button", { name: "Export saved files" });
  await exportButton.focus();
  const downloading = page.waitForEvent("download");
  await page.keyboard.press("Enter");
  const download = await downloading;
  const exported = JSON.parse(await readFile((await download.path())!, "utf8"));
  expect(exported.workspace).toEqual(workspace);
  expect(JSON.parse(exported.localDrafts[localDraftKey]).draft.files["src/lib.rs"]).toBe("// browser recovery");

  const workspaceRequestsBeforeRetry = workspaceRequests;
  const catalogRequestsBeforeRetry = catalogRequests;
  catalogAvailable = true;
  const retry = page.getByRole("button", { name: "Retry loading editor" });
  await retry.focus();
  await page.keyboard.press("Enter");
  await expect(page.getByRole("heading", { name: challenge.title })).toBeVisible();
  await expect(page.getByRole("main")).toBeFocused();
  expect(workspaceRequests).toBe(workspaceRequestsBeforeRetry);
  expect(catalogRequests).toBeGreaterThan(catalogRequestsBeforeRetry);
});

test("keeps an older pinned revision exportable without opening a different starter", async ({ page }) => {
  await page.route("**/api/auth/session", (route) => route.fulfill({ json: { signedIn: true } }));
  await page.route(`**/api/workspaces/${id}`, (route) => route.fulfill({
    json: { workspace: { ...workspace, version: "older-version" } },
  }));
  await page.route(`**/api/challenges/${challengeId}/workspace`, (route) => route.fulfill({ json: { preview } }));
  await page.goto(`/saved/${id}`);
  await expect(page.getByRole("heading", { name: "Pinned version unavailable" })).toBeVisible();
  await expect(page.getByRole("button", { name: "Export saved files" })).toBeVisible();
  await expect(page.getByRole("textbox", { name: /Source editor/ })).toHaveCount(0);
});
