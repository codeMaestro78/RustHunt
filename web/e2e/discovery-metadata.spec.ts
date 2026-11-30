import { expect, test } from "@playwright/test";
import catalog from "../src/generated/catalog.json";

test("public discovery and framing headers are available", async ({ request }) => {
  const route = "/challenges/fundamentals/01-variables-and-mutability";
  const response = await request.get(route);
  expect(response.ok()).toBe(true);
  expect(response.headers()["x-frame-options"]).toBe("DENY");
  expect(response.headers()["content-security-policy"]).toContain("frame-ancestors 'none'");
  expect(await response.text()).toContain(`https://rusthunt.vercel.app${route}`);
  const sitemap = await (await request.get("/sitemap.xml")).text();
  expect(sitemap).toContain(route);
  expect(sitemap).not.toContain("/workspaces/");
  expect((await request.get("/robots.txt")).ok()).toBe(true);
  expect(await (await request.get("/missing-practice-page")).text()).toContain("Page not found");
});

test("public challenge pages and workspace bundles match the catalog", async ({ request }) => {
  test.setTimeout(90_000);
  for (const challenge of catalog.challenges) {
    const route = `/challenges/${challenge.id}`;
    const brief = await request.get(route);
    expect(brief.status(), route).toBe(200);
    expect(await brief.text(), route).toContain(`https://rusthunt.vercel.app${route}`);
    await brief.dispose();
    if (!challenge.workspaceAvailable) continue;

    const workspaceRoute = `/workspaces/${challenge.id}`;
    const workspace = await request.get(workspaceRoute);
    expect(workspace.status(), workspaceRoute).toBe(200);
    await workspace.dispose();

    const bundleRoute = `/api/challenges/${challenge.id}/workspace`;
    const response = await request.get(bundleRoute);
    expect(response.status(), bundleRoute).toBe(200);
    const { preview } = await response.json();
    expect(preview.challenge.id, bundleRoute).toBe(challenge.id);
    expect(preview.version, bundleRoute).toMatch(/^[a-f0-9]{64}$/);
    expect(preview.files.length, bundleRoute).toBeGreaterThan(1);
    await response.dispose();
  }
});
