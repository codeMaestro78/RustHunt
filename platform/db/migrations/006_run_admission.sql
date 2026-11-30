BEGIN;

-- This function does not enable the runner or grant application access. Its caller
-- must authenticate the owner and may use it only after host qualification.
CREATE FUNCTION rustforge_private.job_admit(
  p_owner uuid, p_key uuid, p_workspace uuid, p_revision uuid, p_action text
) RETURNS TABLE(run_id uuid, created boolean)
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, rustforge_private, pg_temp AS $$
DECLARE w workspaces%ROWTYPE; prior runs%ROWTYPE;
BEGIN
  IF p_owner IS NULL OR p_key IS NULL OR p_workspace IS NULL OR p_revision IS NULL
     OR p_action IS NULL OR p_action NOT IN ('check', 'test') THEN
    RAISE EXCEPTION 'invalid run request' USING ERRCODE = '22023';
  END IF;
  -- Each check must observe commits made by the previous lock holder.
  IF current_setting('transaction_isolation') <> 'read committed' THEN
    RAISE EXCEPTION 'run admission requires read committed isolation' USING ERRCODE = '25000';
  END IF;
  -- A transaction-level global lock makes the capacity checks and enqueue atomic
  -- across every cooperating application instance.
  PERFORM pg_advisory_xact_lock(1381320275, 1381320014);
  SELECT * INTO w FROM workspaces WHERE id = p_workspace AND owner_id = p_owner FOR UPDATE;
  IF NOT FOUND THEN RAISE EXCEPTION 'workspace unavailable' USING ERRCODE = '22023'; END IF;
  SELECT * INTO prior FROM runs WHERE owner_id = p_owner AND request_key = p_key::text;
  IF FOUND THEN
    IF prior.workspace_id <> p_workspace OR prior.revision_id <> p_revision OR prior.action <> p_action THEN
      RAISE EXCEPTION 'idempotency conflict' USING ERRCODE = '23505';
    END IF;
    RETURN QUERY SELECT prior.id, false;
    RETURN;
  END IF;
  IF w.head <> p_revision THEN RAISE EXCEPTION 'revision changed' USING ERRCODE = '40001'; END IF;
  IF NOT ((w.challenge_id = 'fundamentals/01-variables-and-mutability' AND w.version = '3bca2162545cf7ae40b41eabe6786ac7f296405d62800aec9527c9ade9616bc3') OR
          (w.challenge_id = 'beginner/01-calculator' AND w.version = 'c58551bcf22e494ca08f8627136fe3dfab80d55f3e6ea83f4dbaaf3217bd89b3')) THEN
    RAISE EXCEPTION 'challenge version unavailable' USING ERRCODE = '22023';
  END IF;
  IF EXISTS (SELECT 1 FROM interviews WHERE workspace_id = p_workspace) THEN
    RAISE EXCEPTION 'interview execution unavailable' USING ERRCODE = '22023';
  END IF;
  -- Quarantined jobs count against capacity: expiry is not proof of cleanup.
  IF EXISTS (SELECT 1 FROM runs WHERE owner_id = p_owner AND status <> 'terminal') THEN
    RAISE EXCEPTION 'account already has an active run' USING ERRCODE = '53300';
  END IF;
  IF (SELECT count(*) FROM runs WHERE status <> 'terminal') >= 4 THEN
    RAISE EXCEPTION 'run queue is full' USING ERRCODE = '53300';
  END IF;
  IF (SELECT count(*) FROM runs WHERE owner_id = p_owner AND created_at > clock_timestamp() - interval '1 hour') >= 20 THEN
    RAISE EXCEPTION 'run rate exceeded' USING ERRCODE = '54000';
  END IF;
  RETURN QUERY SELECT * FROM job_enqueue(p_owner, p_key::text, p_workspace, p_revision, p_action);
END;
$$;

-- Return only the caller's latest run for the workspace and the immutable overlay
-- used by that run. The application must have authenticated p_owner itself.
CREATE FUNCTION rustforge_private.job_recover(p_owner uuid, p_workspace uuid)
RETURNS TABLE(run_id uuid, revision_id uuid, challenge_id text, version text,
              action text, status text, files jsonb)
LANGUAGE plpgsql STABLE SECURITY DEFINER SET search_path = pg_catalog, rustforge_private, pg_temp AS $$
BEGIN
  IF p_owner IS NULL OR p_workspace IS NULL THEN
    RAISE EXCEPTION 'invalid recovery request' USING ERRCODE = '22023';
  END IF;
  IF (SELECT count(*) FROM runs r WHERE r.owner_id = p_owner AND r.workspace_id = p_workspace AND r.status <> 'terminal') > 1 THEN
    RAISE EXCEPTION 'ambiguous active runs' USING ERRCODE = '55000';
  END IF;
  RETURN QUERY SELECT r.id, r.revision_id, r.challenge_id, r.version, r.action, r.status, rev.files
    FROM runs r JOIN revisions rev ON rev.workspace_id = r.workspace_id AND rev.id = r.revision_id
    WHERE r.owner_id = p_owner AND r.workspace_id = p_workspace
    ORDER BY (r.status <> 'terminal') DESC, r.created_at DESC, r.id DESC LIMIT 1;
END;
$$;
REVOKE ALL ON FUNCTION rustforge_private.job_recover(uuid, uuid) FROM PUBLIC;

REVOKE ALL ON FUNCTION rustforge_private.job_admit(uuid, uuid, uuid, uuid, text) FROM PUBLIC;
-- Ensure the standard web role cannot bypass admission through the old function.
DO $$ BEGIN
  IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'rustforge_app') THEN
    REVOKE ALL ON FUNCTION rustforge_private.job_enqueue(uuid, text, uuid, uuid, text) FROM rustforge_app;
  END IF;
END $$;
COMMIT;
