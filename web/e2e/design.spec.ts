import { expect, test, type Page } from "@playwright/test";
import catalog from "../src/generated/catalog.json";

const warehouse = "/workspaces/fundamentals/01-variables-and-mutability";
const calculator = "/workspaces/beginner/01-calculator";
const desktop = { width: 1440, height: 900 };
const mobile = { width: 390, height: 844 };

async function expectNoHorizontalOverflow(page: Page) {
  await expect.poll(() => page.evaluate(() => {
    const root = document.documentElement;
    return root.scrollWidth - root.clientWidth;
  })).toBe(0);
}

test("landing exposes the real sample diagnostic and keyboard source navigation", async ({ page }, testInfo) => {
  await page.setViewportSize(desktop);
  await page.emulateMedia({ reducedMotion: "reduce" });
  await page.goto("/");

  await page.keyboard.press("Tab");
  const skip = page.getByRole("link", { name: "Skip to content" });
  await expect(skip).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(page.getByRole("main")).toBeFocused();

  const sample = page.getByRole("region", { name: "Sample compiler diagnostic" });
  await expect(sample.getByText("Sample output")).toBeVisible();
  await expect(sample.getByRole("button", { name: /E0384/ })).toHaveCount(0);
  await sample.getByRole("button", { name: "Play example" }).press("Enter");
  await expect(sample.getByRole("status")).toContainText("E0384");
  const diagnostic = sample.getByRole("button", { name: /E0384.*Open src\/lib\.rs at line 4/ });
  await expect(diagnostic).toBeVisible();
  await expect.poll(() => diagnostic.evaluate((element) =>
    getComputedStyle(element.parentElement!).animationName,
  )).toBe("none");
  await diagnostic.press("Enter");
  await expect(sample.getByLabel(/Line 4:/)).toBeFocused();
  await expect.poll(() => skip.evaluate((element) => element.getBoundingClientRect().bottom)).toBeLessThanOrEqual(0);
  await expectNoHorizontalOverflow(page);
  await page.screenshot({ path: testInfo.outputPath("landing-desktop.png"), animations: "disabled", fullPage: true });

  await page.setViewportSize(mobile);
  await expectNoHorizontalOverflow(page);
  await page.screenshot({ path: testInfo.outputPath("landing-mobile.png"), animations: "disabled", fullPage: true });
});

test("catalog preserves filters in the URL and opens the matching challenge", async ({ page }) => {
  await page.goto("/challenges");
  const index = page.getByRole("list", { name: "Challenges" });
  await expect(index.getByRole("listitem")).toHaveCount(catalog.challenges.length);

  await page.getByRole("searchbox", { name: "Search" }).fill("calculator");
  await page.getByRole("combobox", { name: "Level" }).selectOption("beginner");
  await page.getByRole("combobox", { name: "Starter" }).selectOption("tests");
  await page.getByRole("combobox", { name: "Duration" }).selectOption("60");
  await page.getByRole("combobox", { name: "Availability" }).selectOption("preview");
  await page.getByRole("button", { name: "Apply filters" }).click();
  await expect(page).toHaveURL(/availability=preview/);
  await expect(index.getByRole("listitem")).toHaveCount(1);
  await page.reload();
  await expect(page.getByRole("searchbox", { name: "Search" })).toHaveValue("calculator");
  const link = index.getByRole("link", { name: /CLI calculator/ });
  await expect(link).toBeVisible();
  await link.click();
  await expect(page.getByRole("heading", { name: "CLI calculator" })).toBeVisible();
  await expect(page.getByRole("link", { name: "Open workspace" })).toHaveAttribute("href", calculator);
});

test("borrowing challenge opens an editable, persistent workspace", async ({ page }) => {
  await page.setViewportSize(mobile);
  await page.goto("/challenges/fundamentals/06-borrowing");
  const workspaceLink = page.getByRole("link", { name: "Open workspace" });
  await expect(workspaceLink).toBeVisible({ timeout: 2_000 });
  await workspaceLink.click();
  await expect(page).toHaveURL("/workspaces/fundamentals/06-borrowing");
  const editor = page.getByRole("textbox", { name: /Source editor, src\/.*\.rs/ });
  await expect(editor).toBeEditable();
  const updated = `${await editor.inputValue()}\n// Borrowing draft`;
  await editor.fill(updated);
  await page.reload();
  await expect(editor).toHaveValue(updated);
});

test("typing repeatedly keeps the complete draft across reload", async ({ page }) => {
  await page.setViewportSize(mobile);
  await page.goto(warehouse);
  const editor = page.getByRole("textbox", { name: "Source editor, src/lib.rs", exact: true });
  await editor.fill("");
  await editor.pressSequentially("a".repeat(100));
  await expect(editor).toHaveValue("a".repeat(100));
  await page.reload();
  await expect(editor).toHaveValue("a".repeat(100));
});

test("multi-file challenges preserve edits and protect fixtures", async ({ page }) => {
  await page.setViewportSize(mobile);
  await page.goto("/workspaces/intermediate/01-json-parser");
  const files = page.getByRole("combobox", { name: "Source file" });
  await files.selectOption("src/parser.rs");
  const editor = page.getByRole("textbox", { name: "Source editor, src/parser.rs" });
  const draft = `${await editor.inputValue()}\n// Parser investigation`;
  await editor.fill(draft);
  await files.selectOption("fixtures/config.json");
  await expect(page.getByRole("textbox", { name: "Source editor, fixtures/config.json" })).not.toBeEditable();
  await page.reload();
  await expect(page.getByRole("textbox", { name: "Source editor, src/lib.rs" })).toBeVisible();
  await files.selectOption("src/parser.rs");
  await expect(editor).toHaveValue(draft);
});

test("desktop workspace shows captured failing tests from the calculator", async ({ page }, testInfo) => {
  await page.setViewportSize(desktop);
  await page.goto(calculator);
  await expect(page.getByText("Starter recordings.")).toBeVisible();
  const editor = page.locator(".monaco-editor").getByRole("textbox", { name: "Source editor, src/lib.rs" });
  await expect(editor).toBeAttached({ timeout: 15_000 });
  await editor.press("Escape");
  await expect(page.locator("#editor-exit")).toBeFocused();
  await page.getByRole("button", { name: "Test starter", exact: true }).click();

  const results = page.getByRole("region", { name: "Run results" });
  await expect(results.getByRole("status")).toHaveText("Test starter · Tests failed");
  await expect(results.getByRole("listitem").filter({ hasText: "invoice_adjustment" })).toContainText(/failed/i);
  await expect(results.getByRole("listitem").filter({ hasText: "arithmetic_limits" })).toContainText(/failed/i);
  await expect(results.getByText("left: Ok(-18)", { exact: false })).toBeVisible();
  await expect(results.getByText("right: Ok(18)", { exact: false })).toBeVisible();
  await expectNoHorizontalOverflow(page);
  await page.screenshot({ path: testInfo.outputPath("workspace-desktop.png"), animations: "disabled", fullPage: true });
});

test("desktop editor restores its draft after resizing to mobile and back", async ({ page }) => {
  await page.setViewportSize(desktop);
  await page.goto(warehouse);
  const desktopEditor = page.locator(".monaco-editor").getByRole("textbox", { name: "Source editor, src/lib.rs" });
  await expect(desktopEditor).toBeAttached();
  await desktopEditor.focus();
  await page.keyboard.press("Control+End");
  await page.keyboard.insertText("\n// Resize draft");
  await expect(page.getByText("Draft saved in this browser")).toBeVisible();

  await page.setViewportSize(mobile);
  const mobileEditor = page.locator('textarea[aria-label="Source editor, src/lib.rs"]');
  await expect(mobileEditor).toHaveValue(/Resize draft/);

  await page.setViewportSize(desktop);
  await expect(desktopEditor).toBeAttached();
  await desktopEditor.focus();
  await page.keyboard.press("Control+End");
  await page.keyboard.insertText(" restored");
  await page.setViewportSize(mobile);
  await expect(mobileEditor).toHaveValue(/Resize draft restored/);
});

test("compiler result shows the original error and its source location", async ({ page }) => {
  await page.setViewportSize(mobile);
  await page.goto(warehouse);
  await page.getByRole("button", { name: "Check starter", exact: true }).click();
  const results = page.getByRole("region", { name: "Run results" });
  await expect(results.getByText("Recorded compiler output")).toBeVisible();
  await expect(results.getByText("help: consider making this binding mutable", { exact: false })).toBeVisible();
  await results.getByRole("button", { name: /E0384/ }).click();
  await expect(page.getByRole("textbox", { name: "Source editor, src/lib.rs" })).toBeFocused();
});

test("journal notes and deliberately revealed hints survive reload", async ({ page }) => {
  await page.setViewportSize(desktop);
  await page.goto(warehouse);
  await page.getByRole("navigation", { name: "Brief and hint controls" }).getByRole("button", { name: "Hints" }).click();
  await page.getByRole("button", { name: "Reveal hint 1" }).click();
  await expect(page.getByRole("heading", { name: "Hint 1" })).toBeVisible();
  await page.getByRole("navigation", { name: "Brief and hint controls" }).getByRole("button", { name: "Journal" }).click();
  await expect(page.getByText("Rust concept: what did you misunderstand?")).toBeVisible();
  await page.getByRole("textbox", { name: "Investigation notes" }).fill("The value is immutable.");
  await page.reload();
  await page.getByRole("navigation", { name: "Brief and hint controls" }).getByRole("button", { name: "Journal" }).click();
  await expect(page.getByRole("textbox", { name: "Investigation notes" })).toHaveValue("The value is immutable.");
  await page.getByRole("navigation", { name: "Brief and hint controls" }).getByRole("button", { name: "Hints" }).click();
  await expect(page.getByRole("heading", { name: "Hint 1" })).toBeVisible();
  await expect(page.getByRole("button", { name: "Reveal hint 2" })).toBeVisible();
});

test("journal compares edited files with their starter", async ({ page }) => {
  await page.setViewportSize(mobile);
  await page.goto(warehouse);
  const editor = page.getByRole("textbox", { name: "Source editor, src/lib.rs", exact: true });
  const starter = await editor.inputValue();
  await editor.fill(starter.replace("let quantity = opening;", "let mut quantity = opening;"));
  await page.getByRole("navigation", { name: "Workspace panels" }).getByRole("button", { name: "Journal" }).click();
  await page.getByText("Compare with starter").click();
  const changes = page.getByRole("region", { name: "Changes in src/lib.rs" });
  await expect(changes).toContainText("-    let quantity = opening;");
  await expect(changes).toContainText("+    let mut quantity = opening;");
});

test("large source comparisons give an explicit export option", async ({ page }) => {
  await page.setViewportSize(mobile);
  await page.goto(warehouse);
  const editor = page.getByRole("textbox", { name: "Source editor, src/lib.rs", exact: true });
  await editor.fill("setup");
  await page.getByRole("navigation", { name: "Workspace panels" }).getByRole("button", { name: "Journal" }).click();
  await page.evaluate(() => {
    const key = Object.keys(localStorage).find((entry) => entry.startsWith("rustforge:preview:"));
    if (!key) throw new Error("Missing browser draft");
    const draft = JSON.parse(localStorage.getItem(key)!);
    draft.files["src/lib.rs"] = "line\n".repeat(4_000);
    localStorage.setItem(key, JSON.stringify(draft));
    window.dispatchEvent(new Event("rustforge-draft-change"));
  });
  await page.getByText("Compare with starter").click();
  await expect(page.getByText("This file is too large to compare in the browser.")).toBeVisible();
});

test("keeps an exportable in-memory draft when browser storage is unavailable", async ({ page }) => {
  await page.setViewportSize(mobile);
  await page.addInitScript(() => {
    Storage.prototype.setItem = () => { throw new DOMException("Storage unavailable", "QuotaExceededError"); };
  });
  await page.goto(warehouse);
  const editor = page.getByRole("textbox", { name: "Source editor, src/lib.rs", exact: true });
  const draft = `${await editor.inputValue()}\n// Recoverable draft`;
  await editor.fill(draft);
  await expect(page.getByRole("status").filter({ hasText: "Draft in memory only" })).toBeVisible();
  await page.getByRole("navigation", { name: "Workspace panels" }).getByRole("button", { name: "Journal" }).click();
  await page.getByRole("textbox", { name: "Investigation notes" }).fill("Save this investigation.");
  const downloadPromise = page.waitForEvent("download");
  await page.getByRole("button", { name: "Export", exact: true }).click();
  const download = await downloadPromise;
  const stream = await download.createReadStream();
  let contents = "";
  for await (const chunk of stream) contents += chunk.toString();
  expect(JSON.parse(contents)).toMatchObject({
    files: { "src/lib.rs": draft },
    journal: "Save this investigation.",
  });
});

test("creates, saves, and exports a learner regression test", async ({ page }) => {
  await page.setViewportSize(mobile);
  await page.goto(warehouse);
  await page.getByRole("button", { name: "Add regression test" }).click();
  await page.getByLabel("Test file name").fill("../invalid");
  await page.getByRole("button", { name: "Create", exact: true }).click();
  await expect(page.getByRole("alert").filter({ hasText: "Use lowercase" })).toBeVisible();
  await page.getByLabel("Test file name").fill("stock_adjustment");
  await page.getByRole("button", { name: "Create", exact: true }).click();
  const testFile = page.getByRole("textbox", { name: "Source editor, tests/learner_stock_adjustment.rs" });
  await testFile.fill("#[test]\nfn stock_adjustment() {}\n");
  await page.reload();
  await page.getByRole("combobox", { name: "Source file" }).selectOption("tests/learner_stock_adjustment.rs");
  await expect(testFile).toHaveValue("#[test]\nfn stock_adjustment() {}\n");
  const downloadPromise = page.waitForEvent("download");
  await page.getByRole("button", { name: "Export", exact: true }).click();
  const stream = await (await downloadPromise).createReadStream();
  let contents = "";
  for await (const chunk of stream) contents += chunk.toString();
  expect(JSON.parse(contents).files["tests/learner_stock_adjustment.rs"]).toBe("#[test]\nfn stock_adjustment() {}\n");
});

test.describe("touch workspace", () => {
  test.use({ viewport: mobile, isMobile: true, hasTouch: true, reducedMotion: "reduce" });

  test("mobile edits survive switching files and opening a starter diagnostic", async ({ page }, testInfo) => {
    await page.goto(warehouse);
    const files = page.getByRole("combobox", { name: "Source file" });
    const editor = page.getByRole("textbox", { name: "Source editor, src/lib.rs", exact: true });
    const starter = await editor.inputValue();
    const draft = `${starter.trimEnd()}\n// Draft for the mobile workspace test\n`;
    await editor.fill(draft);
    await expect(page.getByText("Draft saved in this browser")).toBeVisible();

    await files.selectOption("src/main.rs");
    await expect(page.getByRole("textbox", { name: "Source editor, src/main.rs", exact: true })).toBeEditable();
    await files.selectOption("src/lib.rs");
    await expect(editor).toHaveValue(draft);

    await page.reload();
    await expect(editor).toHaveValue(draft);
    await page.getByRole("button", { name: "Check starter", exact: true }).click();
    const results = page.getByRole("region", { name: "Run results" });
    await expect(results.getByRole("status")).toHaveText("Check starter · Compiler error");
    await results.getByRole("button", { name: /E0384/ }).click();

    await expect(editor).toBeFocused();
    await expect(editor).not.toBeEditable();
    await expect(editor).toHaveValue(starter);
    await expect(page.getByText("Starter revision", { exact: true })).toBeVisible();
    await expectNoHorizontalOverflow(page);
    await page.screenshot({ path: testInfo.outputPath("workspace-mobile.png"), animations: "disabled", fullPage: true });

    await page.getByRole("button", { name: "Open current file" }).click();
    await expect(editor).toBeEditable();
    await expect(editor).toHaveValue(draft);
  });
});

test("sign-in is usable on desktop and mobile with reduced motion", async ({ page }, testInfo) => {
  await page.emulateMedia({ reducedMotion: "reduce" });
  for (const viewport of [desktop, mobile]) {
    await page.setViewportSize(viewport);
    await page.goto("/sign-in");
    await expect(page.getByRole("heading", { name: "Sign in to Rust Hunt" })).toBeVisible();
    await expect(page.getByRole("button", { name: "Continue with Google" })).toBeVisible();
    await expect(page.getByLabel("Email address")).toBeVisible();
    await expectNoHorizontalOverflow(page);
    await page.screenshot({ path: testInfo.outputPath(`sign-in-${viewport.width}.png`), animations: "disabled", fullPage: true });
  }
});

test("learning paths link to real catalog filters and starter challenges", async ({ page }) => {
  await page.setViewportSize(mobile);
  await page.goto("/learn");
  await expect(page.getByRole("heading", { name: "Build your debugging practice." })).toBeVisible();
  await expectNoHorizontalOverflow(page);
  await expect(page.getByText("Progress stays in this browser.", { exact: false })).toBeVisible();
  await page.getByRole("link", { name: "Explore advanced" }).click();
  await expect(page).toHaveURL(/level=advanced/);
  await expect(page.getByRole("combobox", { name: "Level" })).toHaveValue("advanced");
});

test("new advanced investigations expose their reviewed multi-file workspaces", async ({ page }) => {
  await page.setViewportSize(mobile);
  for (const slug of ["09-event-projection", "10-lease-registry"]) {
    await page.goto(`/challenges/advanced/${slug}`);
    await page.getByRole("link", { name: "Open workspace" }).click();
    await expect(page.getByRole("combobox", { name: "Source file" })).toBeVisible();
    const options = page.getByRole("combobox", { name: "Source file" }).locator("option");
    expect(await options.count()).toBeGreaterThan(3);
    await expectNoHorizontalOverflow(page);
  }
});

test("recorded output clearly says it does not check edited code", async ({ page }) => {
  await page.setViewportSize(mobile);
  await page.goto(warehouse);
  const editor = page.getByRole("textbox", { name: "Source editor, src/lib.rs" });
  await editor.fill("pub fn fixed() {}\n");
  await page.getByRole("button", { name: "Check starter", exact: true }).click();
  const note = page.getByRole("note").filter({ hasText: "Recorded starter result" });
  await expect(note).toContainText("not a check of your code");
  await expect(note).toContainText("this result will not change when you fix the code");
  await expect(note).toContainText("cargo test");
});
