import { devices, expect, test } from "@playwright/test";

const warehouse = "/workspaces/fundamentals/01-variables-and-mutability";
const borrowing = "/workspaces/fundamentals/06-borrowing";

test("practice and bookmarks update other tabs and change the learning path", async ({ page, context }) => {
  const overview = await context.newPage();
  await overview.goto("/learn");
  const firstTrack = overview.getByRole("listitem").filter({
    has: overview.getByRole("heading", { name: "Fundamentals", exact: true }),
  });
  await expect(firstTrack.getByRole("link", { name: /Start: Warehouse/ })).toBeVisible();
  await firstTrack.getByText("View path challenges").click();
  const ownership = firstTrack.getByRole("listitem").filter({
    has: overview.getByRole("link", { name: "Outgoing parcel label", exact: true }).first(),
  }).first();
  await expect(ownership).toContainText("Prerequisites: Warehouse stock adjustment");

  await page.goto(warehouse);
  await expect(firstTrack.getByRole("link", { name: /Resume: Warehouse/ })).toBeVisible();
  const bookmark = page.getByRole("button", { name: "Save for later" });
  await bookmark.press("Space");
  await expect(bookmark).toHaveAttribute("aria-pressed", "true");
  const practiced = page.getByRole("button", { name: "Mark practiced" });
  await practiced.press("Enter");
  await expect(practiced).toHaveAttribute("aria-pressed", "true");
  await expect(firstTrack.getByRole("progressbar")).toHaveAttribute("aria-valuenow", "1");
  await expect(ownership).toContainText("Ready");
  await expect(firstTrack.getByRole("link", { name: /^Next:/ })).toBeVisible();

  await page.goto("/progress");
  const history = page.getByRole("region", { name: "Browser practice" });
  await expect(history.getByRole("heading", { name: "Saved for later" })).toBeVisible();
  await expect(history.getByRole("heading", { name: "Marked practiced" })).toBeVisible();
  await expect(history.getByRole("link", { name: "Warehouse stock adjustment" }).first()).toHaveAttribute("href", warehouse);
  await page.goto(warehouse);
  await expect(practiced).toHaveAttribute("aria-pressed", "true");
  await practiced.click();
  await expect(firstTrack.getByRole("progressbar")).toHaveAttribute("aria-valuenow", "0");
});

test("a compact workspace uses a tabbable editor and exposes local commands", async ({ page }) => {
  await page.setViewportSize({ width: 820, height: 900 });
  await page.goto(borrowing);
  const source = page.getByRole("textbox", { name: "Source editor, src/lib.rs" });
  await expect(source).toBeEnabled();
  await expect(source).toHaveCSS("resize", "none");
  await source.focus();
  await page.keyboard.press("Tab");
  await expect(source).not.toBeFocused();
  await page.getByText("Check and test locally").click();
  await expect(page.getByText("cargo run --locked -p rustforge -- test fundamentals/06-borrowing", { exact: false })).toBeVisible();
  await expect(page.getByRole("button", { name: "Run starter", exact: true })).toHaveCount(0);
});

test("the editor and regression control fit within a 320px workspace", async ({ page }) => {
  await page.setViewportSize({ width: 320, height: 900 });
  await page.goto(warehouse);
  const source = page.getByRole("region", { name: "Code workspace" });
  const bounds = await source.boundingBox();
  expect(bounds).not.toBeNull();

  const editor = source.getByRole("textbox", { name: "Source editor, src/lib.rs" });
  const addTest = source.getByRole("button", { name: "Add regression test" });
  await expect(editor).toBeEnabled();
  for (const control of [editor, addTest]) {
    const rect = await control.boundingBox();
    expect(rect).not.toBeNull();
    expect(rect!.x + rect!.width).toBeLessThanOrEqual(bounds!.x + bounds!.width + 1);
  }
  await addTest.click();
  await expect(source.getByRole("textbox", { name: "Test file name" })).toBeVisible();
});

test.describe("touch workspace", () => {
  const { viewport, deviceScaleFactor, hasTouch, isMobile, userAgent } = devices["iPhone 13"];
  test.use({ viewport, deviceScaleFactor, hasTouch, isMobile, userAgent });

  test("keeps touch inputs readable and retains edits across panel switches", async ({ page }) => {
    await page.goto(warehouse);
    const editor = page.getByRole("textbox", { name: "Source editor, src/lib.rs" });
    const panels = page.getByRole("navigation", { name: "Workspace panels" });
    await expect.poll(() => editor.evaluate((input) => parseFloat(getComputedStyle(input).fontSize))).toBeGreaterThanOrEqual(16);
    await editor.tap();
    await expect(editor).toBeFocused();
    const marker = "\n// touch draft";
    await page.keyboard.press("End");
    await page.keyboard.insertText(marker);
    await panels.getByRole("button", { name: "Journal" }).tap();
    const notes = page.getByRole("textbox", { name: "Investigation notes" });
    await expect.poll(() => notes.evaluate((input) => parseFloat(getComputedStyle(input).fontSize))).toBeGreaterThanOrEqual(16);
    await panels.getByRole("button", { name: "Code" }).tap();
    await expect(editor).toHaveValue(/\/\/ touch draft/);
    await page.reload();
    await expect(editor).toHaveValue(/\/\/ touch draft/);
  });
});

test("learning path disclosure and feedback respect reduced motion", async ({ page }) => {
  await page.emulateMedia({ reducedMotion: "reduce" });
  await page.goto("/learn");
  const trigger = page.getByRole("button", { name: "View path challenges" }).first();
  await expect(trigger).toHaveAttribute("aria-expanded", "false");
  await trigger.press("Enter");
  await expect(trigger).toHaveAttribute("aria-expanded", "true");
  const panelId = await trigger.getAttribute("aria-controls");
  await expect(page.locator(`[id="${panelId}"]`)).toHaveCSS("animation-name", "none");
  await page.goto(warehouse);
  await page.getByRole("button", { name: "Save for later" }).click();
  await expect(page.getByText("Saved for later.", { exact: true })).toHaveCSS("animation-name", "none");
});
