BEGIN;

-- The migration owner registers exactly one dedicated host in a staging database
-- after qualification. A fresh installation has no registration or worker grants.
CREATE TABLE rustforge_private.staging_worker_host (
  singleton boolean PRIMARY KEY DEFAULT true CHECK (singleton),
  machine_id text NOT NULL CHECK (machine_id ~ '^[0-9a-f]{32}$' AND machine_id <> repeat('0', 32)),
  scratch_path text NOT NULL CHECK (left(scratch_path, 1) = '/' AND length(scratch_path) > 1),
  scratch_inode text NOT NULL CHECK (scratch_inode ~ '^[1-9][0-9]*$'),
  image text NOT NULL CHECK (image ~ '^.+@sha256:[a-f0-9]{64}$')
);
ALTER TABLE rustforge_private.runs ADD COLUMN staging_worker_id text;
REVOKE ALL ON rustforge_private.staging_worker_host FROM PUBLIC;

-- Resolve unqualified relations in the private schema before any session-local
-- relations when a restricted role calls a queue function.
ALTER FUNCTION rustforge_private._job_event(uuid,text,jsonb)
  SET search_path = pg_catalog, rustforge_private, pg_temp;
ALTER FUNCTION rustforge_private.job_enqueue(uuid,text,uuid,uuid,text)
  SET search_path = pg_catalog, rustforge_private, pg_temp;
ALTER FUNCTION rustforge_private.job_claim(integer)
  SET search_path = pg_catalog, rustforge_private, pg_temp;
ALTER FUNCTION rustforge_private.job_start(uuid,uuid)
  SET search_path = pg_catalog, rustforge_private, pg_temp;
ALTER FUNCTION rustforge_private.job_renew(uuid,uuid,integer)
  SET search_path = pg_catalog, rustforge_private, pg_temp;
ALTER FUNCTION rustforge_private.job_append(uuid,uuid,text,text)
  SET search_path = pg_catalog, rustforge_private, pg_temp;
ALTER FUNCTION rustforge_private.job_finalize(uuid,uuid,text)
  SET search_path = pg_catalog, rustforge_private, pg_temp;
ALTER FUNCTION rustforge_private.job_cancel(uuid,uuid)
  SET search_path = pg_catalog, rustforge_private, pg_temp;
ALTER FUNCTION rustforge_private.job_events(uuid,uuid,bigint)
  SET search_path = pg_catalog, rustforge_private, pg_temp;
ALTER FUNCTION rustforge_private.job_get(uuid,uuid)
  SET search_path = pg_catalog, rustforge_private, pg_temp;

CREATE FUNCTION rustforge_private.job_staging_claim(
  p_machine_id text, p_scratch_path text, p_scratch_inode text, p_image text, p_lease_seconds integer
) RETURNS TABLE(run_id uuid, lease_token uuid, workspace_id uuid, revision_id uuid,
                challenge_id text, version text, action text, files jsonb, attempt integer)
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, rustforge_private, pg_temp AS $$
DECLARE
  stale record;
  claimed record;
  reason text;
BEGIN
  IF p_lease_seconds IS NULL OR p_lease_seconds NOT BETWEEN 1 AND 120 THEN
    RAISE EXCEPTION 'invalid lease duration' USING ERRCODE = '22023';
  END IF;

  IF current_setting('transaction_isolation') <> 'read committed' THEN
    RAISE EXCEPTION 'staging claims require read committed isolation' USING ERRCODE = '25000';
  END IF;

  -- Serialize staging recovery and claims. Operators must fence legacy claimers
  -- and give the trusted staging worker access only through this entry point.
  PERFORM 1 FROM staging_worker_host h
    WHERE h.singleton AND h.machine_id = p_machine_id AND h.scratch_path = p_scratch_path
      AND h.scratch_inode = p_scratch_inode AND h.image = p_image
    FOR UPDATE;
  IF NOT FOUND THEN
    RAISE EXCEPTION 'staging worker host is not registered' USING ERRCODE = '55000';
  END IF;
  IF EXISTS (SELECT 1 FROM runs r
    WHERE (r.status IN ('leased', 'running') AND r.staging_worker_id IS DISTINCT FROM p_machine_id)
       OR (r.status = 'queued' AND r.attempt <> 0)) THEN
    RAISE EXCEPTION 'unattributed run requires operator reconciliation' USING ERRCODE = '55000';
  END IF;

  -- The trusted runner holds the same host lock and has reconciled its Docker
  -- and persistent scratch inventory before calling. Expiry alone is insufficient.
  FOR stale IN
    SELECT r.id, r.cancel_requested FROM runs r
    WHERE r.status IN ('leased', 'running') AND r.staging_worker_id = p_machine_id
      AND r.lease_expires_at <= clock_timestamp()
    FOR UPDATE
  LOOP
    reason := CASE WHEN stale.cancel_requested THEN 'cancelled' ELSE 'infrastructure_failure' END;
    UPDATE runs SET status = 'terminal', terminal_reason = reason,
      lease_token = NULL, lease_expires_at = NULL WHERE id = stale.id;
    PERFORM _job_event(stale.id, 'finished', jsonb_build_object('reason', reason));
  END LOOP;

  IF EXISTS (SELECT 1 FROM runs r WHERE r.status IN ('leased', 'running')) THEN
    RETURN;
  END IF;
  SELECT * INTO claimed FROM job_claim(p_lease_seconds);
  IF NOT FOUND THEN RETURN; END IF;
  UPDATE runs SET staging_worker_id = p_machine_id WHERE id = claimed.run_id;
  RETURN QUERY SELECT claimed.run_id, claimed.lease_token, claimed.workspace_id, claimed.revision_id,
    claimed.challenge_id, claimed.version, claimed.action, claimed.files, claimed.attempt;
END;
$$;

REVOKE ALL ON FUNCTION rustforge_private.job_staging_claim(text, text, text, text, integer) FROM PUBLIC;

COMMIT;
