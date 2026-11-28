BEGIN;

ALTER TABLE rustforge_private.workspaces ADD CONSTRAINT workspaces_id_owner_unique UNIQUE (id, owner_id);

CREATE TABLE rustforge_private.interviews (
  id uuid PRIMARY KEY,
  owner_id uuid NOT NULL,
  workspace_id uuid NOT NULL UNIQUE,
  duration_seconds integer CHECK (duration_seconds BETWEEN 60 AND 14400),
  hint_policy text NOT NULL DEFAULT 'disabled' CHECK (hint_policy = 'disabled'),
  status text NOT NULL DEFAULT 'prepared' CHECK (status IN ('prepared', 'active', 'submitted')),
  created_at timestamptz NOT NULL DEFAULT clock_timestamp(),
  started_at timestamptz,
  deadline timestamptz,
  frozen_at timestamptz,
  frozen_revision_id uuid,
  frozen_reason text CHECK (frozen_reason IN ('submitted', 'deadline')),
  UNIQUE (id, workspace_id, frozen_revision_id),
  FOREIGN KEY (workspace_id, owner_id) REFERENCES rustforge_private.workspaces (id, owner_id),
  CHECK (
    (status = 'prepared' AND started_at IS NULL AND deadline IS NULL AND frozen_at IS NULL AND frozen_revision_id IS NULL AND frozen_reason IS NULL)
    OR
    (status = 'active' AND started_at IS NOT NULL AND frozen_at IS NULL AND frozen_revision_id IS NULL AND frozen_reason IS NULL
      AND ((duration_seconds IS NULL AND deadline IS NULL) OR (duration_seconds IS NOT NULL AND deadline = started_at + duration_seconds * interval '1 second')))
    OR
    (status = 'submitted' AND started_at IS NOT NULL AND frozen_at IS NOT NULL AND frozen_revision_id IS NOT NULL AND frozen_reason IS NOT NULL
      AND ((duration_seconds IS NULL AND deadline IS NULL) OR (duration_seconds IS NOT NULL AND deadline = started_at + duration_seconds * interval '1 second')))
  ),
  FOREIGN KEY (workspace_id, frozen_revision_id)
    REFERENCES rustforge_private.revisions (workspace_id, id)
);
CREATE UNIQUE INDEX one_active_interview_per_owner ON rustforge_private.interviews (owner_id) WHERE status = 'active';
CREATE INDEX interviews_due_idx ON rustforge_private.interviews (deadline) WHERE status = 'active' AND deadline IS NOT NULL;
CREATE INDEX interviews_owner_idx ON rustforge_private.interviews (owner_id, id);

CREATE TABLE rustforge_private.interview_submissions (
  interview_id uuid PRIMARY KEY,
  workspace_id uuid NOT NULL,
  revision_id uuid NOT NULL,
  created_at timestamptz NOT NULL,
  reason text NOT NULL CHECK (reason IN ('submitted', 'deadline')),
  UNIQUE (interview_id, workspace_id, revision_id),
  FOREIGN KEY (interview_id, workspace_id, revision_id)
    REFERENCES rustforge_private.interviews (id, workspace_id, frozen_revision_id)
    DEFERRABLE INITIALLY DEFERRED,
  FOREIGN KEY (workspace_id, revision_id)
    REFERENCES rustforge_private.revisions (workspace_id, id)
);
ALTER TABLE rustforge_private.interviews ADD CONSTRAINT interview_submission_fk
  FOREIGN KEY (id, workspace_id, frozen_revision_id)
  REFERENCES rustforge_private.interview_submissions (interview_id, workspace_id, revision_id)
  DEFERRABLE INITIALLY DEFERRED;
CREATE TRIGGER submissions_immutable BEFORE UPDATE OR DELETE ON rustforge_private.interview_submissions
  FOR EACH ROW EXECUTE FUNCTION rustforge_private.reject_immutable_change();
CREATE FUNCTION rustforge_private.protect_frozen_interview() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
  IF OLD.status = 'submitted' THEN
    RAISE EXCEPTION 'immutable interview';
  END IF;
  IF TG_OP = 'DELETE' THEN
    RETURN OLD;
  END IF;
  RETURN NEW;
END;
$$;
CREATE TRIGGER frozen_interviews_immutable BEFORE UPDATE OR DELETE ON rustforge_private.interviews
  FOR EACH ROW EXECUTE FUNCTION rustforge_private.protect_frozen_interview();
REVOKE ALL ON rustforge_private.interviews, rustforge_private.interview_submissions FROM PUBLIC;
REVOKE ALL ON FUNCTION rustforge_private.protect_frozen_interview() FROM PUBLIC;
COMMIT;
