import { expect, test } from "@playwright/test";

test("sign-in reports network failures without exposing browser internals", async ({ page }) => {
  await page.route("**/api/auth/google", (route) => route.abort("failed"));
  await page.goto("/sign-in");
  await page.getByRole("button", { name: "Continue with Google" }).click();
  await expect(page.getByRole("main").getByRole("alert")).toHaveText("Unable to reach the service. Check your connection and try again.");
  await expect(page.getByRole("button", { name: "Continue with Google" })).toBeEnabled();
});

test("sign-in handles malformed successful responses", async ({ page }) => {
  await page.route("**/api/auth/google", (route) => route.fulfill({ status: 200, body: "not-json" }));
  await page.goto("/sign-in");
  await page.getByRole("button", { name: "Continue with Google" }).click();
  await expect(page.getByRole("main").getByRole("alert")).toHaveText("The service returned an invalid response. Please try again.");
});

test("sign-in does not show multiline or HTML server error details", async ({ page }) => {
  await page.route("**/api/auth/google", (route) => route.fulfill({ status: 503, json: { error: { message: "internal failure\n at /secrets/private.ts:1" } } }));
  await page.goto("/sign-in");
  await page.getByRole("button", { name: "Continue with Google" }).click();
  await expect(page.getByRole("main").getByRole("alert")).toHaveText("The service could not complete the request (503). Please try again.");
});


test("sign-in does not show an unrecognized single-line server error", async ({ page }) => {
  await page.route("**/api/auth/google", (route) => route.fulfill({ status: 500, json: { error: { message: "database password: example-secret" } } }));
  await page.goto("/sign-in");
  await page.getByRole("button", { name: "Continue with Google" }).click();
  await expect(page.getByRole("main").getByRole("alert")).toHaveText("The service could not complete the request (500). Please try again.");
});
