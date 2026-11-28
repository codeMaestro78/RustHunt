import "server-only";
import type { PoolClient } from "pg";
import { ApiError } from "./http";

type InterviewState = { id: string; workspace_id: string; status: "prepared" | "active" | "submitted"; due: boolean };

export async function lockInterviewForWorkspace(client: PoolClient, workspaceId: string): Promise<InterviewState | undefined> {
  const result = await client.query<InterviewState>(
    `SELECT id, workspace_id, status, deadline IS NOT NULL AND deadline <= clock_timestamp() AS due
     FROM rustforge_private.interviews WHERE workspace_id = $1 FOR UPDATE`, [workspaceId],
  );
  return result.rows[0];
}

export async function freezeInterview(client: PoolClient, id: string, reason: "submitted" | "deadline") {
  const result = await client.query(
    `UPDATE rustforge_private.interviews i
     SET status = 'submitted', frozen_at = clock_timestamp(), frozen_revision_id = w.head, frozen_reason = $2
     FROM rustforge_private.workspaces w
     WHERE i.id = $1 AND w.id = i.workspace_id AND i.status = 'active'
       AND ($2 <> 'deadline' OR (i.deadline IS NOT NULL AND i.deadline <= clock_timestamp()))
       AND ($2 <> 'submitted' OR i.deadline IS NULL OR i.deadline > clock_timestamp())
     RETURNING i.id, i.workspace_id, i.frozen_revision_id, i.frozen_at`,
    [id, reason],
  );
  const row = result.rows[0];
  if (!row) return false;
  await client.query(
    `INSERT INTO rustforge_private.interview_submissions
      (interview_id, workspace_id, revision_id, created_at, reason) VALUES ($1, $2, $3, $4, $5)`,
    [row.id, row.workspace_id, row.frozen_revision_id, row.frozen_at, reason],
  );
  return true;
}

// The workspace must already be locked, before locking its interview.
export async function checkInterviewSave(client: PoolClient, workspaceId: string): Promise<ApiError | undefined> {
  const interview = await lockInterviewForWorkspace(client, workspaceId);
  if (!interview) return;
  if (interview.status === "prepared") return new ApiError(409, "interview_not_active", "Interview has not started.");
  if (interview.status === "submitted") return new ApiError(409, "interview_closed", "Interview is closed.");
  if (interview.due && await freezeInterview(client, interview.id, "deadline")) {
    return new ApiError(409, "interview_expired", "Interview deadline has passed.");
  }
}
