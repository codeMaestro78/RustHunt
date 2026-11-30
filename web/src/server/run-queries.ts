import "server-only";
import { database } from "./db";
import { ApiError } from "./http";

const uuid = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i;

function runId(value: string) {
  if (!uuid.test(value)) throw new ApiError(404, "not_found", "Run not found.");
}

export function runCursor(url: URL): number {
  const keys = [...url.searchParams.keys()];
  const values = url.searchParams.getAll("after");
  if (keys.some((key) => key !== "after") || values.length > 1 ||
      (values.length === 1 && !/^(0|[1-9][0-9]*)$/.test(values[0]))) {
    throw new ApiError(400, "invalid_input", "Invalid event cursor.");
  }
  const cursor = values.length ? Number(values[0]) : 0;
  if (!Number.isSafeInteger(cursor)) throw new ApiError(400, "invalid_input", "Invalid event cursor.");
  return cursor;
}

type State = { status: string; terminal_reason: string | null; cancel_requested: boolean };
type EventRow = { seq: string; kind: string; payload: unknown };

export async function getRun(owner: string, id: string, after: number) {
  runId(id);
  // Check ownership before reading events. The SQL functions independently scope both calls.
  const state = await database().query<State>(
    "SELECT status, terminal_reason, cancel_requested FROM rustforge_private.job_get($1::uuid, $2::uuid)", [owner, id]);
  if (!state.rows[0]) throw new ApiError(404, "not_found", "Run not found.");
  const result = await database().query<EventRow>(
    "SELECT seq::text, kind, payload FROM rustforge_private.job_events($1::uuid, $2::uuid, $3::bigint)", [owner, id, after]);
  const events = result.rows.map((row) => {
    const seq = Number(row.seq);
    if (!Number.isSafeInteger(seq) || seq <= after) throw new ApiError(503, "service_unavailable", "Run results are unavailable.");
    return { seq, kind: row.kind, payload: row.payload };
  });
  const current = state.rows[0];
  return {
    run: { status: current.status, terminalReason: current.terminal_reason, cancelRequested: current.cancel_requested },
    events,
    nextCursor: events.at(-1)?.seq ?? after,
    hasMore: events.length === 100,
  };
}

export async function cancelRun(owner: string, id: string) {
  runId(id);
  const result = await database().query<{ cancelled: boolean }>(
    "SELECT rustforge_private.job_cancel($1::uuid, $2::uuid) AS cancelled", [owner, id]);
  if (!result.rows[0]?.cancelled) throw new ApiError(404, "not_found", "Run not found.");
  return { ok: true };
}

type Recovery = { run_id: string; revision_id: string; challenge_id: string; version: string; action: string; status: string; files: unknown };

/** The database function returns only an owner's immutable run revision. */
export async function recoverRun(owner: string, workspaceId: string) {
  if (!uuid.test(workspaceId)) throw new ApiError(404, "not_found", "Workspace not found.");
  const result = await database().query<Recovery>(
    "SELECT run_id::text, revision_id::text, challenge_id, version, action, status, files FROM rustforge_private.job_recover($1::uuid, $2::uuid)",
    [owner, workspaceId],
  );
  const row = result.rows[0];
  if (!row) return null;
  if (!uuid.test(row.run_id) || !uuid.test(row.revision_id) || !/^[a-f0-9]{64}$/.test(row.version) ||
      (row.action !== "check" && row.action !== "test") || !["queued", "leased", "running", "terminal"].includes(row.status) ||
      typeof row.files !== "object" || row.files === null || Array.isArray(row.files) ||
      Object.values(row.files).some((value) => typeof value !== "string")) {
    throw new ApiError(503, "service_unavailable", "Run recovery is unavailable.");
  }
  return { id: row.run_id, revisionId: row.revision_id, challengeId: row.challenge_id, version: row.version, action: row.action, status: row.status, files: row.files };
}
