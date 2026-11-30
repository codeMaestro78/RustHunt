/** Interpret Cargo JSON against the immutable files used by a run. */
export type RunDiagnostic = {
  path: string;
  line: number;
  column: number;
  endLine: number;
  endColumn: number;
  severity: "error" | "warning";
  message: string;
  code?: string;
};

function record(value: unknown): value is Record<string, unknown> {
  return value !== null && typeof value === "object" && !Array.isArray(value);
}

function position(source: Uint8Array, offset: unknown): { line: number; column: number } | null {
  if (typeof offset !== "number" || !Number.isSafeInteger(offset) || offset < 0 || offset > source.length) return null;
  try {
    const prefix = new TextDecoder("utf-8", { fatal: true, ignoreBOM: true }).decode(source.subarray(0, offset));
    const lines = prefix.split("\n");
    const last = lines[lines.length - 1];
    // Editor coordinates count UTF-16 code units; CR in a CRLF is not part of a line.
    return { line: lines.length, column: last.replace(/\r$/, "").length + 1 };
  } catch {
    return null;
  }
}

/** Extract only primary spans whose paths and byte offsets match the submitted snapshot. */
export function parseCargoDiagnostics(stdout: string, files: Readonly<Record<string, string>>): RunDiagnostic[] {
  const diagnostics: RunDiagnostic[] = [];
  const seen = new Set<string>();
  const sources = new Map<string, Uint8Array>();
  for (const line of stdout.split("\n")) {
    let value: unknown;
    try { value = JSON.parse(line); } catch { continue; }
    if (!record(value) || value.reason !== "compiler-message" || !record(value.message)) continue;
    const message = value.message;
    if ((message.level !== "error" && message.level !== "warning") || typeof message.message !== "string" || !Array.isArray(message.spans)) continue;
    const code = record(message.code) && typeof message.code.code === "string" ? message.code.code : undefined;
    for (const span of message.spans) {
      if (!record(span) || span.is_primary !== true || typeof span.file_name !== "string" || !span.file_name.startsWith("challenge/")) continue;
      const path = span.file_name.slice("challenge/".length);
      if (path.includes("\\") || path.includes("\0") || path.split("/").some((part) => !part || part === "." || part === "..") ||
        !Object.hasOwn(files, path) || typeof files[path] !== "string") continue;
      let source = sources.get(path);
      if (!source) { source = new TextEncoder().encode(files[path]); sources.set(path, source); }
      const start = position(source, span.byte_start);
      const end = position(source, span.byte_end);
      if (!start || !end || (span.byte_end as number) < (span.byte_start as number)) continue;
      const diagnostic: RunDiagnostic = { path, line: start.line, column: start.column, endLine: end.line, endColumn: end.column, severity: message.level, message: message.message, ...(code ? { code } : {}) };
      const key = JSON.stringify(diagnostic);
      if (!seen.has(key)) { seen.add(key); diagnostics.push(diagnostic); }
    }
  }
  return diagnostics;
}
