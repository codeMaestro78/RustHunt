import { expect, test } from "@playwright/test";
import { parseCargoDiagnostics } from "../src/lib/runs/cargo-diagnostics";

function compiler(span: Record<string, unknown>) {
  return JSON.stringify({ reason: "compiler-message", message: { level: "error", message: "cannot assign", code: { code: "E0384" }, spans: [{ is_primary: true, ...span }] } });
}

test("maps Cargo byte spans to UTF-16 editor positions from the run snapshot", () => {
  const source = "// 🦀\r\nlet quantity = 1;\r\n";
  const prefix = "// 🦀\r\nlet ";
  const byteStart = Buffer.byteLength(prefix);
  const output = compiler({ file_name: "challenge/src/lib.rs", byte_start: byteStart, byte_end: byteStart + 8 });
  expect(parseCargoDiagnostics(output, { "src/lib.rs": source })).toEqual([{ path: "src/lib.rs", line: 2, column: 5, endLine: 2, endColumn: 13, severity: "error", message: "cannot assign", code: "E0384" }]);
  const sameLine = compiler({ file_name: "challenge/src/lib.rs", byte_start: 7, byte_end: 7 });
  expect(parseCargoDiagnostics(sameLine, { "src/lib.rs": source })[0]).toMatchObject({ line: 1, column: 6 });
});

test("counts a leading BOM in the editor's UTF-16 coordinates", () => {
  const output = compiler({ file_name: "challenge/src/lib.rs", byte_start: 3, byte_end: 4 });
  expect(parseCargoDiagnostics(output, { "src/lib.rs": "\uFEFFx" })[0]).toMatchObject({
    line: 1, column: 2, endLine: 1, endColumn: 3,
  });
});

test("ignores untrusted paths, split UTF-8 offsets, malformed records and duplicates", () => {
  const source = "🦀x";
  const valid = compiler({ file_name: "challenge/src/lib.rs", byte_start: 4, byte_end: 5 });
  const wrongPath = compiler({ file_name: "challenge/../secret", byte_start: 0, byte_end: 1 });
  const split = compiler({ file_name: "challenge/src/lib.rs", byte_start: 1, byte_end: 4 });
  const reversed = compiler({ file_name: "challenge/src/lib.rs", byte_start: 4, byte_end: 0 });
  expect(parseCargoDiagnostics(["not json", wrongPath, split, reversed, valid, valid].join("\n"), { "src/lib.rs": source })).toEqual([{ path: "src/lib.rs", line: 1, column: 3, endLine: 1, endColumn: 4, severity: "error", message: "cannot assign", code: "E0384" }]);
});

test("actual Cargo diagnostics identify the broken starter and disappear after correction", async () => {
  const { mkdtempSync, mkdirSync, writeFileSync, rmSync } = await import("node:fs");
  const { tmpdir } = await import("node:os");
  const { join } = await import("node:path");
  const { spawnSync } = await import("node:child_process");
  const root = mkdtempSync(join(tmpdir(), "rusthunt-cargo-test-"));
  try {
    mkdirSync(join(root, "challenge", "src"), { recursive: true });
    writeFileSync(join(root, "Cargo.toml"), '[workspace]\nmembers = ["challenge"]\nresolver = "2"\n');
    writeFileSync(join(root, "challenge", "Cargo.toml"), '[package]\nname = "diagnostic-fixture"\nversion = "0.1.0"\nedition = "2021"\n');
    const broken = "pub fn final_stock(opening: i32, adjustments: &[i32]) -> i32 {\n    let quantity = opening;\n    for &adjustment in adjustments {\n        quantity += adjustment;\n    }\n    quantity\n}\n";
    const source = join(root, "challenge", "src", "lib.rs");
    writeFileSync(source, broken);
    const run = (action = "check") => spawnSync("cargo", [action, "--offline", "--message-format=json", "-p", "diagnostic-fixture"], { cwd: root, encoding: "utf8", timeout: 30_000 });
    const first = run();
    expect(first.error).toBeUndefined();
    expect(first.status).not.toBe(0);
    expect(parseCargoDiagnostics(first.stdout, { "src/lib.rs": broken })).toContainEqual(expect.objectContaining({ code: "E0384", path: "src/lib.rs", line: 4 }));
    const corrected = broken.replace("let quantity", "let mut quantity");
    writeFileSync(source, corrected);
    const second = run();
    expect(second.error).toBeUndefined();
    expect(second.status).toBe(0);
    expect(parseCargoDiagnostics(second.stdout, { "src/lib.rs": corrected }).filter((item) => item.severity === "error")).toEqual([]);
    mkdirSync(join(root, "challenge", "tests"));
    writeFileSync(join(root, "challenge", "tests", "stock.rs"), "#[test] fn sample_case() { assert_eq!(diagnostic_fixture::final_stock(8, &[-3]), 5); }");
    const tested = run("test");
    expect(tested.error).toBeUndefined();
    expect(tested.status, tested.stderr).toBe(0);
    expect(tested.stdout).toContain("test sample_case ... ok");
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});
