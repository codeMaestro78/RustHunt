import { expect, test } from "@playwright/test";

const warehouse = "/workspaces/fundamentals/01-variables-and-mutability";
const calculator = "/workspaces/beginner/01-calculator";

test("the Workspace navigation resumes the last public preview after reload", async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 844 });
  await page.goto("/");
  const workspaceLink = page
    .getByRole("navigation", { name: "Main navigation" })
    .getByRole("link", { name: "Workspace", exact: true });
  await expect(workspaceLink).toHaveAttribute("href", warehouse);

  await page.goto(calculator);
  await expect(page.getByRole("heading", { name: "CLI calculator", exact: true })).toBeVisible();
  await expect(workspaceLink).toHaveAttribute("href", calculator);

  await page.goto("/learn");
  await page.reload();
  await expect(workspaceLink).toHaveAttribute("href", calculator);
  await workspaceLink.press("Enter");
  await expect(page).toHaveURL(calculator);
});
