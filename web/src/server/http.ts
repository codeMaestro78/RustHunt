import "server-only";
import { parseTree, type Node } from "jsonc-parser";

export class ApiError extends Error {
  constructor(public status: number, public code: string, message: string) {
    super(message);
  }
}

export function appOrigin(): string {
  const raw = process.env.RUSTFORGE_APP_ORIGIN;
  if (!raw) throw new ApiError(503, "configuration_error", "Service is not configured.");
  try {
    const url = new URL(raw);
    if (url.origin !== raw || (url.protocol !== "https:" &&
      !(url.protocol === "http:" && ["localhost", "127.0.0.1", "[::1]"].includes(url.hostname)))) throw new Error();
    return url.origin;
  } catch {
    throw new ApiError(503, "configuration_error", "Service is not configured.");
  }
}

export function requireOrigin(request: Request) {
  if (request.headers.get("origin") !== appOrigin()) {
    throw new ApiError(403, "invalid_origin", "Request origin is not allowed.");
  }
}

function rejectDuplicates(node: Node, depth = 0) {
  if (depth > 32) throw new ApiError(400, "invalid_input", "JSON nesting exceeds the supported depth.");
  if (node.type === "object") {
    const seen = new Set<string>();
    for (const property of node.children ?? []) {
      const key = property.children?.[0]?.value;
      if (seen.has(key)) throw new ApiError(400, "invalid_input", "Duplicate JSON keys are not allowed.");
      seen.add(key);
    }
  }
  for (const child of node.children ?? []) rejectDuplicates(child, depth + 1);
}

export async function readJson(request: Request, limit = 350 * 1024): Promise<unknown> {
  if (!/^application\/json(?:\s*;|$)/i.test(request.headers.get("content-type") ?? "")) {
    throw new ApiError(415, "invalid_content_type", "Expected application/json.");
  }
  const length = request.headers.get("content-length");
  if (length && (!/^\d+$/.test(length) || Number(length) > limit)) {
    throw new ApiError(413, "too_large", "Request body is too large.");
  }
  if (!request.body) throw new ApiError(400, "invalid_input", "Request body is required.");
  const reader = request.body.getReader();
  const chunks: Uint8Array[] = [];
  let total = 0;
  while (true) {
    const { done, value } = await reader.read();
    if (done) break;
    total += value.byteLength;
    if (total > limit) {
      // Cancellation is best effort; failure must not hide the size-limit response.
      try { await reader.cancel(); } catch { /* The stream may already be closed. */ }
      throw new ApiError(413, "too_large", "Request body is too large.");
    }
    chunks.push(value);
  }
  try {
    const text = new TextDecoder("utf-8", { fatal: true }).decode(Buffer.concat(chunks));
    const value = JSON.parse(text);
    const tree = parseTree(text);
    if (!tree) throw new Error();
    rejectDuplicates(tree);
    return value;
  } catch (error) {
    if (error instanceof ApiError) throw error;
    throw new ApiError(400, "invalid_input", "Invalid JSON.");
  }
}

export function object(value: unknown): value is Record<string, unknown> {
  return value !== null && typeof value === "object" && !Array.isArray(value);
}

export function exactKeys(value: Record<string, unknown>, keys: string[]) {
  if (Object.keys(value).length !== keys.length || keys.some((key) => !Object.hasOwn(value, key))) {
    throw new ApiError(400, "invalid_input", "Unexpected or missing fields.");
  }
}

export function response(data: unknown, status = 200) {
  return Response.json(data, { status, headers: { "Cache-Control": "private, no-store", "X-Content-Type-Options": "nosniff" } });
}

export function errorResponse(error: unknown) {
  if (error instanceof ApiError) {
    if (error.status >= 500) console.error(`[api] Service error: ${error.code}`);
    return response({ error: { code: error.code, message: error.message } }, error.status);
  }
  const type = error instanceof Error && /^[A-Za-z]{1,40}$/.test(error.name) ? error.name : "unknown";
  const candidate = typeof error === "object" && error !== null && "code" in error ? error.code : null;
  const code = typeof candidate === "string" && /^[A-Za-z0-9_]{1,40}$/.test(candidate) ? candidate : "none";
  console.error(`[api] Unexpected service error: type=${type} code=${code}`);
  return response({ error: { code: "service_unavailable", message: "Service unavailable." } }, 503);
}
