import "server-only";
import type { PoolClient } from "pg";
import { ApiError } from "./http";

// Keep these initial limits generous for ordinary practice and bound every scan.
export const workspaceLimit = 200;
export const dailyRevisionLimit = 300;

export async function lockAccountWrites(client: PoolClient, owner: string) {
  await client.query("SELECT pg_advisory_xact_lock(hashtextextended('rusthunt:account-write:' || $1::uuid::text, 0))", [owner]);
}

export async function enforceWorkspaceLimit(client: PoolClient, owner: string) {
  const result = await client.query(
    "SELECT 1 FROM rustforge_private.workspaces WHERE owner_id = $1 OFFSET $2 LIMIT 1",
    [owner, workspaceLimit - 1],
  );
  if (result.rowCount) throw new ApiError(429, "workspace_limit", "You have reached the limit for saved workspaces.");
}

export async function enforceRevisionLimit(client: PoolClient, owner: string) {
  const result = await client.query(
    `SELECT 1 FROM rustforge_private.revisions r
     JOIN rustforge_private.workspaces w ON w.id = r.workspace_id
     WHERE w.owner_id = $1 AND r.created_at > clock_timestamp() - interval '24 hours'
     OFFSET $2 LIMIT 1`, [owner, dailyRevisionLimit - 1],
  );
  if (result.rowCount) throw new ApiError(429, "save_limit", "Daily save limit reached. Keep this draft in your browser or export it and try again later.");
}
