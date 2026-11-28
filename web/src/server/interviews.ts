import "server-only";
import { randomUUID, timingSafeEqual } from "node:crypto";
import type { PoolClient } from "pg";
import { getPreview } from "@/lib/catalog";
import { database } from "./db";
import { ApiError, exactKeys, object } from "./http";
import { checkInterviewSave, freezeInterview } from "./interview-state";
import { createWorkspaceInTransaction, inputFiles, selectWorkspace, validId } from "./workspaces";

type InterviewRow = {
  id: string; workspace_id: string; challenge_id: string; version: string;
  status: string; duration_seconds: number | null; hint_policy: string;
  created_at: Date; started_at: Date | null; deadline: Date | null;
  frozen_at: Date | null; frozen_revision_id: string | null; frozen_reason: string | null; server_now: Date;
};

function serialized(row: InterviewRow) {
  return {
    id: row.id, workspaceId: row.workspace_id, challengeId: row.challenge_id, version: row.version,
    status: row.status, durationSeconds: row.duration_seconds, hintPolicy: row.hint_policy,
    createdAt: row.created_at.toISOString(), startedAt: row.started_at?.toISOString() ?? null,
    deadline: row.deadline?.toISOString() ?? null, frozenAt: row.frozen_at?.toISOString() ?? null,
    frozenRevision: row.frozen_revision_id, frozenReason: row.frozen_reason,
    serverNow: row.server_now.toISOString(), evaluation: "unavailable",
  };
}

async function selectInterview(client: PoolClient, owner: string, id: string) {
  const result = await client.query<InterviewRow>(
    `SELECT i.*, w.challenge_id, w.version, clock_timestamp() AS server_now
     FROM rustforge_private.interviews i JOIN rustforge_private.workspaces w ON w.id = i.workspace_id
     WHERE i.id = $1 AND i.owner_id = $2 AND w.owner_id = $2`, [id, owner],
  );
  if (!result.rows[0]) throw new ApiError(404, "not_found", "Interview not found.");
  return result.rows[0];
}

async function lockOwnedInterview(client: PoolClient, owner: string, id: string) {
  validId(id);
  const result = await client.query<{ workspace_id: string }>(
    `SELECT i.workspace_id FROM rustforge_private.interviews i
     JOIN rustforge_private.workspaces w ON w.id = i.workspace_id
     WHERE i.id = $1 AND i.owner_id = $2 AND w.owner_id = $2`, [id, owner],
  );
  if (!result.rows[0]) throw new ApiError(404, "not_found", "Interview not found.");
  const workspaceId = result.rows[0].workspace_id;
  await client.query(`SELECT id FROM rustforge_private.workspaces WHERE id = $1 AND owner_id = $2 FOR UPDATE`, [workspaceId, owner]);
  return workspaceId;
}

export async function prepareInterview(owner: string, value: unknown) {
  if (!object(value)) throw new ApiError(400, "invalid_input", "Expected an object.");
  const hasDuration = Object.hasOwn(value, "durationSeconds");
  exactKeys(value, hasDuration ? ["challengeId", "version", "durationSeconds"] : ["challengeId", "version"]);
  const duration = value.durationSeconds;
  if (hasDuration && duration !== null && (!Number.isInteger(duration) || (duration as number) < 60 || (duration as number) > 14400)) {
    throw new ApiError(400, "invalid_input", "Duration must be null or an integer from 60 to 14400 seconds.");
  }
  const client = await database().connect();
  try {
    await client.query("BEGIN");
    const workspace = await createWorkspaceInTransaction(client, owner, { challengeId: value.challengeId, version: value.version });
    const defaultDuration = (getPreview(workspace.challengeId)?.challenge.minutes ?? 0) * 60;
    if (!hasDuration && (!Number.isInteger(defaultDuration) || defaultDuration < 60 || defaultDuration > 14400)) {
      throw new ApiError(503, "configuration_error", "Challenge duration is not configured.");
    }
    const id = randomUUID();
    await client.query(
      `INSERT INTO rustforge_private.interviews (id, owner_id, workspace_id, duration_seconds) VALUES ($1, $2, $3, $4)`,
      [id, owner, workspace.id, hasDuration ? duration : defaultDuration],
    );
    const interview = serialized(await selectInterview(client, owner, id));
    await client.query("COMMIT");
    return { interview, workspace };
  } catch (error) {
    await client.query("ROLLBACK");
    throw error;
  } finally { client.release(); }
}

export async function getInterview(owner: string, id: string) {
  const client = await database().connect();
  try {
    await client.query("BEGIN");
    const workspaceId = await lockOwnedInterview(client, owner, id);
    await checkInterviewSave(client, workspaceId);
    const interview = serialized(await selectInterview(client, owner, id));
    await client.query("COMMIT");
    return interview;
  } catch (error) {
    await client.query("ROLLBACK");
    throw error;
  } finally { client.release(); }
}

export async function startInterview(owner: string, id: string): Promise<never> {
  const interview = await getInterview(owner, id);
  if (interview.status !== "prepared") throw new ApiError(409, "interview_closed", "Interview cannot be started.");
  // No durable evaluation queue or worker reservation exists yet.
  throw new ApiError(503, "evaluation_unavailable", "Evaluation admission is unavailable; interview was not started.");
}

export async function submitInterview(owner: string, id: string, value: unknown) {
  if (!object(value)) throw new ApiError(400, "invalid_input", "Expected an object.");
  const hasFiles = Object.hasOwn(value, "files");
  exactKeys(value, hasFiles ? ["expectedHead", "files"] : ["expectedHead"]);
  if (typeof value.expectedHead !== "string") throw new ApiError(400, "invalid_input", "Invalid expected head.");
  const expectedHead = value.expectedHead;
  if (!/^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i.test(expectedHead)) {
    throw new ApiError(400, "invalid_input", "Invalid expected head.");
  }
  const client = await database().connect();
  let committed = false;
  try {
    await client.query("BEGIN");
    const workspaceId = await lockOwnedInterview(client, owner, id);
    let problem = await checkInterviewSave(client, workspaceId);
    if (problem) {
      await client.query("COMMIT");
      committed = true;
      throw problem;
    }
    const workspace = (await client.query(selectWorkspace, [workspaceId, owner])).rows[0];
    if (!workspace) throw new ApiError(404, "not_found", "Interview not found.");
    if (workspace.head !== expectedHead.toLowerCase()) throw new ApiError(409, "conflict", "Workspace head has changed.");
    if (hasFiles) {
      const files = inputFiles(value.files, workspace.editable_paths, workspace.protected_paths);
      const head = randomUUID();
      const inserted = await client.query(
        `INSERT INTO rustforge_private.revisions (id, workspace_id, files, journal, hints_revealed)
         SELECT $1, $2, $3::jsonb, $5, $6 WHERE EXISTS (
           SELECT 1 FROM rustforge_private.interviews WHERE id = $4 AND status = 'active'
             AND (deadline IS NULL OR deadline > clock_timestamp()))`,
        [head, workspaceId, JSON.stringify(files), id, workspace.journal, workspace.hints_revealed],
      );
      if (!inserted.rowCount) {
        problem = await checkInterviewSave(client, workspaceId);
        await client.query("COMMIT");
        committed = true;
        throw problem ?? new ApiError(409, "interview_closed", "Interview is closed.");
      }
      await client.query(`UPDATE rustforge_private.workspaces SET head = $1 WHERE id = $2 AND owner_id = $3`, [head, workspaceId, owner]);
    }
    if (!await freezeInterview(client, id, "submitted")) {
      problem = await checkInterviewSave(client, workspaceId);
      await client.query("COMMIT");
      committed = true;
      throw problem ?? new ApiError(409, "interview_closed", "Interview is closed.");
    }
    const interview = serialized(await selectInterview(client, owner, id));
    await client.query("COMMIT");
    return interview;
  } catch (error) {
    if (!committed) await client.query("ROLLBACK");
    throw error;
  } finally { client.release(); }
}

export function requireExpirySecret(request: Request) {
  const secret = process.env.RUSTFORGE_INTERVIEW_EXPIRY_SECRET;
  if (!secret || Buffer.byteLength(secret) < 32) throw new ApiError(503, "configuration_error", "Expiry service is not configured.");
  const expected = Buffer.from(`Bearer ${secret}`);
  const supplied = Buffer.from(request.headers.get("authorization") ?? "");
  if (expected.length !== supplied.length || !timingSafeEqual(expected, supplied)) {
    throw new ApiError(401, "unauthenticated", "Invalid expiry authorization.");
  }
}

export async function expireDueInterviews() {
  const candidates = await database().query<{ workspace_id: string }>(
    `SELECT workspace_id FROM rustforge_private.interviews
     WHERE status = 'active' AND deadline IS NOT NULL AND deadline <= clock_timestamp()
     ORDER BY deadline LIMIT 50`,
  );
  let frozen = 0;
  for (const { workspace_id: workspaceId } of candidates.rows) {
    const client = await database().connect();
    try {
      await client.query("BEGIN");
      const locked = await client.query(`SELECT id FROM rustforge_private.workspaces WHERE id = $1 FOR UPDATE SKIP LOCKED`, [workspaceId]);
      if (locked.rowCount) {
        const result = await checkInterviewSave(client, workspaceId);
        if (result?.code === "interview_expired") frozen++;
      }
      await client.query("COMMIT");
    } catch (error) {
      await client.query("ROLLBACK");
      throw error;
    } finally { client.release(); }
  }
  return { frozen };
}
