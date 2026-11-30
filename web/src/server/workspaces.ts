import "server-only";
import { randomUUID } from "node:crypto";
import type { PoolClient } from "pg";
import { getChallenge, getPreview } from "@/lib/catalog";
import { database } from "./db";
import { ApiError, exactKeys, object } from "./http";
import { checkInterviewSave } from "./interview-state";
import { enforceRevisionLimit, enforceWorkspaceLimit, lockAccountWrites } from "./write-limits";

const uuid = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i;
const limit = 256 * 1024;
type WorkspaceRow = {
  id: string;
  challenge_id: string;
  version: string;
  head: string;
  files: Record<string, string>;
  journal: string;
  hints_revealed: number;
  editable_paths: string[];
  protected_paths: string[];
  created_at: Date;
};

export function serialized(row: Pick<WorkspaceRow, "id" | "challenge_id" | "version" | "head" | "files" | "journal" | "hints_revealed" | "created_at">) {
  return { id: row.id, challengeId: row.challenge_id, version: row.version, head: row.head, files: row.files, journal: row.journal, hintsRevealed: row.hints_revealed, createdAt: row.created_at.toISOString() };
}

export function validId(id: string) {
  if (!uuid.test(id)) throw new ApiError(404, "not_found", "Workspace not found.");
}

export function inputFiles(value: unknown, editable: string[], protectedPaths: string[]): Record<string, string> {
  if (!object(value)) throw new ApiError(400, "invalid_input", "Files must be an object.");
  let bytes = 0;
  let learnerTests = 0;
  const entries = Object.entries(value);
  if (entries.length > 128) throw new ApiError(400, "invalid_input", "Too many files.");
  for (const [path, content] of entries) {
    const learnerTest = /^tests\/learner_[a-z][a-z0-9_]{0,39}\.rs$/.test(path);
    if (learnerTest) learnerTests++;
    if ((protectedPaths.includes(path) || (!editable.includes(path) && !learnerTest)) ||
      typeof content !== "string" || content.includes("\0") ||
      !content.isWellFormed() || path.length > 256) {
      throw new ApiError(400, "invalid_input", "Invalid file path or content.");
    }
    if (learnerTests > 16) throw new ApiError(400, "invalid_input", "Too many learner tests.");
    bytes += Buffer.byteLength(path) + Buffer.byteLength(content);
    if (bytes > limit) throw new ApiError(413, "too_large", "File overlay exceeds 256 KiB.");
  }
  return Object.fromEntries(entries) as Record<string, string>;
}

export async function createWorkspaceInTransaction(client: PoolClient, owner: string, value: unknown) {
  if (!object(value)) throw new ApiError(400, "invalid_input", "Expected an object.");
  exactKeys(value, ["challengeId", "version"]);
  if (typeof value.challengeId !== "string" || typeof value.version !== "string") {
    throw new ApiError(400, "invalid_input", "Invalid challenge version.");
  }
  const preview = getPreview(value.challengeId);
  if (!preview || preview.version !== value.version) {
    throw new ApiError(404, "not_found", "Challenge version not found.");
  }
  const editable = preview.files.filter((file) => file.editable).map((file) => file.path);
  const protectedPaths = preview.files.filter((file) => !file.editable).map((file) => file.path);
  await lockAccountWrites(client, owner);
  await enforceWorkspaceLimit(client, owner);
  await enforceRevisionLimit(client, owner);
  const id = randomUUID();
  const head = randomUUID();
  await client.query(
    `INSERT INTO rustforge_private.challenge_versions (challenge_id, version, editable_paths, protected_paths)
     VALUES ($1, $2, $3::jsonb, $4::jsonb) ON CONFLICT DO NOTHING`,
    [value.challengeId, value.version, JSON.stringify(editable), JSON.stringify(protectedPaths)],
  );
  const stored = await client.query(
    `SELECT editable_paths, protected_paths FROM rustforge_private.challenge_versions WHERE challenge_id = $1 AND version = $2`,
    [value.challengeId, value.version],
  );
  if (JSON.stringify(stored.rows[0]?.editable_paths) !== JSON.stringify(editable) ||
    JSON.stringify(stored.rows[0]?.protected_paths) !== JSON.stringify(protectedPaths)) {
    throw new ApiError(503, "configuration_error", "Challenge metadata does not match the stored version.");
  }
  const result = await client.query(
    `WITH workspace AS (
       INSERT INTO rustforge_private.workspaces (id, owner_id, challenge_id, version, head)
       VALUES ($1, $2, $3, $4, $5)
       RETURNING id, challenge_id, version, head, created_at
     ), revision AS (
       INSERT INTO rustforge_private.revisions (id, workspace_id, files)
       SELECT $5, id, '{}'::jsonb FROM workspace
       RETURNING workspace_id, files, journal, hints_revealed
     )
     SELECT workspace.*, revision.files, revision.journal, revision.hints_revealed FROM workspace JOIN revision ON revision.workspace_id = workspace.id`,
    [id, owner, value.challengeId, value.version, head],
  );
  if (!result.rows[0]) throw new ApiError(503, "service_unavailable", "Workspace could not be created.");
  return serialized(result.rows[0]);
}

export async function createWorkspace(owner: string, value: unknown) {
  const client = await database().connect();
  try {
    await client.query("BEGIN");
    const workspace = await createWorkspaceInTransaction(client, owner, value);
    await client.query("COMMIT");
    return workspace;
  } catch (error) {
    await client.query("ROLLBACK");
    throw error;
  } finally {
    client.release();
  }
}

export async function listWorkspaces(owner: string, cursor: string | null) {
  if (cursor !== null && !uuid.test(cursor)) {
    throw new ApiError(400, "invalid_input", "Invalid workspace cursor.");
  }
  const result = await database().query<{
    id: string; challenge_id: string; created_at: Date; updated_at: Date;
  }>(
    `SELECT w.id, w.challenge_id, w.created_at, r.created_at AS updated_at
     FROM rustforge_private.workspaces w
     JOIN rustforge_private.revisions r ON r.workspace_id = w.id AND r.id = w.head
     WHERE w.owner_id = $1
       AND NOT EXISTS (SELECT 1 FROM rustforge_private.interviews i WHERE i.workspace_id = w.id)
       AND ($2::uuid IS NULL OR (w.created_at, w.id) < (
         SELECT anchor.created_at, anchor.id FROM rustforge_private.workspaces anchor
         WHERE anchor.id = $2 AND anchor.owner_id = $1
           AND NOT EXISTS (SELECT 1 FROM rustforge_private.interviews i WHERE i.workspace_id = anchor.id)
       ))
     ORDER BY w.created_at DESC, w.id DESC LIMIT 21`,
    [owner, cursor],
  );
  const rows = result.rows.slice(0, 20);
  return {
    workspaces: rows.map((row) => ({
      id: row.id,
      challengeId: row.challenge_id,
      title: getChallenge(row.challenge_id)?.title ?? row.challenge_id,
      createdAt: row.created_at.toISOString(),
      updatedAt: row.updated_at.toISOString(),
    })),
    nextCursor: result.rows.length > 20 ? rows.at(-1)!.id : null,
  };
}

export const selectWorkspace = `SELECT w.id, w.challenge_id, w.version, w.head, w.created_at, r.files, r.journal, r.hints_revealed, v.editable_paths, v.protected_paths,
  EXISTS (SELECT 1 FROM rustforge_private.interviews i WHERE i.workspace_id = w.id) AS is_interview
  FROM rustforge_private.workspaces w
  JOIN rustforge_private.revisions r ON r.id = w.head AND r.workspace_id = w.id
  JOIN rustforge_private.challenge_versions v ON v.challenge_id = w.challenge_id AND v.version = w.version
  WHERE w.id = $1 AND w.owner_id = $2`;

export async function getWorkspace(owner: string, id: string) {
  validId(id);
  const initial = await database().query<WorkspaceRow & { is_interview: boolean }>(selectWorkspace, [id, owner]);
  if (!initial.rows[0]) throw new ApiError(404, "not_found", "Workspace not found.");
  if (!initial.rows[0].is_interview) return serialized(initial.rows[0]);
  const client = await database().connect();
  try {
    await client.query("BEGIN");
    const locked = await client.query(`SELECT id FROM rustforge_private.workspaces WHERE id = $1 AND owner_id = $2 FOR UPDATE`, [id, owner]);
    if (!locked.rows[0]) throw new ApiError(404, "not_found", "Workspace not found.");
    await checkInterviewSave(client, id);
    const result = await client.query<WorkspaceRow>(selectWorkspace, [id, owner]);
    await client.query("COMMIT");
    return serialized(result.rows[0]);
  } catch (error) {
    await client.query("ROLLBACK");
    throw error;
  } finally {
    client.release();
  }
}

export async function saveWorkspace(owner: string, id: string, value: unknown) {
  validId(id);
  if (!object(value)) throw new ApiError(400, "invalid_input", "Expected an object.");
  const hasNotes = Object.hasOwn(value, "journal") || Object.hasOwn(value, "hintsRevealed");
  exactKeys(value, hasNotes ? ["expectedHead", "files", "journal", "hintsRevealed"] : ["expectedHead", "files"]);
  if (hasNotes && (typeof value.journal !== "string" || !value.journal.isWellFormed() ||
      value.journal.includes("\0") || Buffer.byteLength(value.journal) > 64 * 1024 ||
      !Number.isInteger(value.hintsRevealed) || (value.hintsRevealed as number) < 0 || (value.hintsRevealed as number) > 3)) {
    throw new ApiError(400, "invalid_input", "Invalid journal or hint state.");
  }
  if (typeof value.expectedHead !== "string" || !uuid.test(value.expectedHead)) {
    throw new ApiError(400, "invalid_input", "Invalid expected head.");
  }
  const client = await database().connect();
  let committed = false;
  try {
    await client.query("BEGIN");
    await lockAccountWrites(client, owner);
    const locked = await client.query(
      `SELECT id FROM rustforge_private.workspaces WHERE id = $1 AND owner_id = $2 FOR UPDATE`, [id, owner],
    );
    if (!locked.rows[0]) throw new ApiError(404, "not_found", "Workspace not found.");
    let interviewError = await checkInterviewSave(client, id);
    if (interviewError) {
      await client.query("COMMIT");
      committed = true;
      throw interviewError;
    }
    const result = await client.query<WorkspaceRow>(selectWorkspace, [id, owner]);
    const row = result.rows[0];
    if (!row) throw new ApiError(404, "not_found", "Workspace not found.");
    if (row.head !== value.expectedHead.toLowerCase()) {
      throw new ApiError(409, "conflict", "Workspace head has changed.");
    }
    const files = inputFiles(value.files, row.editable_paths, row.protected_paths);
    const journal = hasNotes ? value.journal as string : row.journal;
    const hintsRevealed = hasNotes ? value.hintsRevealed as number : row.hints_revealed;
    if (journal === row.journal && hintsRevealed === row.hints_revealed &&
        Object.keys(files).length === Object.keys(row.files).length &&
        Object.entries(files).every(([path, content]) => row.files[path] === content)) {
      await client.query("COMMIT");
      return serialized(row);
    }
    await enforceRevisionLimit(client, owner);
    const head = randomUUID();
    const inserted = await client.query(`INSERT INTO rustforge_private.revisions (id, workspace_id, files, journal, hints_revealed)
      SELECT $1, $2, $3::jsonb, $4, $5 WHERE NOT EXISTS (
        SELECT 1 FROM rustforge_private.interviews WHERE workspace_id = $2 AND
          (status <> 'active' OR (deadline IS NOT NULL AND deadline <= clock_timestamp())))`,
      [head, id, JSON.stringify(files), journal, hintsRevealed]);
    if (!inserted.rowCount) {
      interviewError = await checkInterviewSave(client, id);
      await client.query("COMMIT");
      committed = true;
      throw interviewError ?? new ApiError(409, "interview_closed", "Interview is closed.");
    }
    await client.query(`UPDATE rustforge_private.workspaces SET head = $1 WHERE id = $2 AND owner_id = $3`, [head, id, owner]);
    await client.query("COMMIT");
    return serialized({ ...row, head, files, journal, hints_revealed: hintsRevealed });
  } catch (error) {
    if (!committed) await client.query("ROLLBACK");
    throw error;
  } finally {
    client.release();
  }
}
