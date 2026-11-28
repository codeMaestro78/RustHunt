import { expect, test } from "@playwright/test";

test("the focused plain editor keeps its text and caret when the enhanced editor loads", async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  let release!: () => void;
  let requested!: () => void;
  const paused = new Promise<void>((resolve) => { release = resolve; });
  const seen = new Promise<void>((resolve) => { requested = resolve; });
  await page.route("**/*monaco-editor*editor_js.js", async (route) => {
    requested();
    await paused;
    await route.continue();
  });
  await page.goto("/workspaces/fundamentals/01-variables-and-mutability");
  await seen;
  const plain = page.locator('textarea[aria-label="Source editor, src/lib.rs"]');
  await expect(plain).toBeEditable();
  await plain.fill("first line\nsecond line");
  await plain.focus();
  await plain.evaluate((element: HTMLTextAreaElement) => element.setSelectionRange(3, 3));
  release();
  const enhanced = page.locator('.monaco-editor').getByRole("textbox", { name: "Source editor, src/lib.rs" });
  await expect(enhanced).toBeFocused();
  await page.keyboard.type("X");
  await expect.poll(() => page.evaluate(() => Object.values(localStorage).some((value) => value.includes("firXst line")))).toBe(true);
});

test("mobile file switches restore each file's selection without stealing focus", async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 844 });
  await page.goto("/workspaces/intermediate/01-json-parser");
  const files = page.getByRole("combobox", { name: "Source file" });
  await files.selectOption("src/parser.rs");
  const parser = page.getByRole("textbox", { name: "Source editor, src/parser.rs" });
  await expect(parser).toBeEditable();
  await parser.fill(Array.from({ length: 120 }, (_, index) => `line ${index}`).join("\n"));
  await parser.focus();
  await parser.evaluate((field: HTMLTextAreaElement) => { field.setSelectionRange(7, 12); field.scrollTop = 400; field.dispatchEvent(new Event("scroll")); });
  await files.focus();
  await files.selectOption("src/tokens.rs");
  await files.selectOption("src/parser.rs");
  await expect(parser).toBeVisible();
  await expect(files).toBeFocused();
  expect(await parser.evaluate((field: HTMLTextAreaElement) => [field.selectionStart, field.selectionEnd])).toEqual([7, 12]);
  expect(await parser.evaluate((field: HTMLTextAreaElement) => field.scrollTop)).toBeGreaterThan(0);
});
