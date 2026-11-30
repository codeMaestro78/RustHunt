import { expect, test } from "@playwright/test";
import catalog from "../src/generated/catalog.json";

test("topic links preserve active filters and match whole concepts", async ({ page }) => {
  await page.goto("/challenges?level=fundamentals&availability=browser");
  const index = page.getByRole("list", { name: "Challenges" });
  const topic = "immutable bindings";
  await index.getByRole("link", { name: topic, exact: true }).first().click();
  await expect(page).toHaveURL(/topic=immutable\+bindings/);
  const params = new URL(page.url()).searchParams;
  expect(params.get("level")).toBe("fundamentals");
  expect(params.get("availability")).toBe("browser");
  const matches = catalog.challenges.filter((challenge) => challenge.level === "fundamentals" &&
    challenge.workspaceAvailable && challenge.concepts.some((concept) => concept.toLowerCase() === topic));
  await expect(index.getByRole("listitem")).toHaveCount(matches.length);
  for (const challenge of matches) await expect(index.getByRole("link", { name: new RegExp(challenge.title) })).toBeVisible();
  await page.reload();
  await expect(page.getByRole("combobox", { name: "Topic" })).toHaveValue(topic);
  await page.getByRole("link", { name: "Clear filters" }).click();
  await expect(index.getByRole("listitem")).toHaveCount(catalog.challenges.length);
});

test("availability filters distinguish browser workspaces, recordings and live execution", async ({ page }) => {
  await page.setViewportSize({ width: 320, height: 740 });
  for (const [value, count] of [
    ["browser", catalog.challenges.filter((challenge) => challenge.workspaceAvailable).length],
    ["preview", catalog.challenges.filter((challenge) => challenge.available).length],
    ["local", catalog.challenges.filter((challenge) => !challenge.available).length],
    ["live", catalog.challenges.filter((challenge) => challenge.executionAvailable).length],
    ["cargo", catalog.challenges.filter((challenge) => !challenge.workspaceAvailable).length],
  ] as const) {
    await page.goto(`/challenges?availability=${value}`);
    await expect(page.getByRole("combobox", { name: "Availability" })).toHaveValue(value);
    await expect(page.getByRole("list", { name: "Challenges" }).getByRole("listitem")).toHaveCount(count);
    expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(320);
  }
  await page.goto("/challenges?level=unknown&kind=unknown&time=unknown&availability=unknown&topic=unknown");
  await expect(page.getByRole("list", { name: "Challenges" }).getByRole("listitem")).toHaveCount(catalog.challenges.length);
  await expect(page.getByRole("link", { name: "Clear filters" })).toHaveCount(0);
});
