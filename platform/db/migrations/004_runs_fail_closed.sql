BEGIN;

-- Stop and fence all old workers and function callers before applying this migration.
-- Do not rewrite any run, lease, or event: earlier retries may still have sandboxes.
LOCK TABLE rustforge_private.runs IN ACCESS EXCLUSIVE MODE;

ALTER TABLE rustforge_private.runs DROP CONSTRAINT runs_terminal_reason_check;
ALTER TABLE rustforge_private.runs ADD CONSTRAINT runs_terminal_reason_check
  CHECK (terminal_reason IN
    ('passed', 'failed', 'invalid_request', 'compiler_error', 'test_failure', 'runtime_error', 'cancelled',
     'timed_out', 'output_limit', 'memory_limit', 'infrastructure_failure'));

CREATE OR REPLACE FUNCTION rustforge_private.job_claim(p_lease_seconds integer)
RETURNS TABLE(run_id uuid, lease_token uuid, workspace_id uuid, revision_id uuid,
              challenge_id text, version text, action text, files jsonb, attempt integer)
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, rustforge_private AS $$
DECLARE r runs%ROWTYPE; token uuid; tries integer := 0;
BEGIN
  IF p_lease_seconds IS NULL OR p_lease_seconds NOT BETWEEN 1 AND 120 THEN
    RAISE EXCEPTION 'invalid lease duration' USING ERRCODE = '22023';
  END IF;
  LOOP
    tries := tries + 1;
    IF tries > 100 THEN RETURN; END IF;
    SELECT * INTO r FROM runs
      WHERE status = 'queued' AND runs.attempt = 0
      ORDER BY created_at, id FOR UPDATE SKIP LOCKED LIMIT 1;
    IF NOT FOUND THEN RETURN; END IF;
    IF r.cancel_requested OR r.attempt >= 2 THEN
      UPDATE runs SET status = 'terminal',
        terminal_reason = CASE WHEN r.cancel_requested THEN 'cancelled' ELSE 'infrastructure_failure' END,
        lease_token = NULL, lease_expires_at = NULL WHERE id = r.id;
      PERFORM _job_event(r.id, 'finished', jsonb_build_object('reason',
        CASE WHEN r.cancel_requested THEN 'cancelled' ELSE 'infrastructure_failure' END));
      CONTINUE;
    END IF;
    token := gen_random_uuid();
    UPDATE runs SET status = 'leased', attempt = runs.attempt + 1, lease_token = token,
      lease_expires_at = clock_timestamp() + make_interval(secs => p_lease_seconds)
      WHERE id = r.id;
    PERFORM _job_event(r.id, 'leased', jsonb_build_object('attempt', r.attempt + 1));
    RETURN QUERY SELECT r.id, token, r.workspace_id, r.revision_id, r.challenge_id,
      r.version, r.action, rev.files, r.attempt + 1
      FROM revisions rev WHERE rev.workspace_id = r.workspace_id AND rev.id = r.revision_id;
    RETURN;
  END LOOP;
END;
$$;

CREATE OR REPLACE FUNCTION rustforge_private.job_finalize(p_run uuid, p_token uuid, p_reason text)
RETURNS boolean LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, rustforge_private AS $$
DECLARE r runs%ROWTYPE; reason text;
BEGIN
  IF p_reason IS NULL OR p_reason NOT IN ('passed', 'failed', 'invalid_request', 'compiler_error', 'test_failure', 'runtime_error',
    'cancelled', 'timed_out', 'output_limit', 'memory_limit', 'infrastructure_failure') THEN
    RAISE EXCEPTION 'invalid terminal reason' USING ERRCODE = '22023';
  END IF;
  SELECT * INTO r FROM runs WHERE id = p_run FOR UPDATE;
  IF NOT FOUND OR r.status NOT IN ('leased', 'running') OR r.lease_token IS DISTINCT FROM p_token
     OR r.lease_expires_at <= clock_timestamp() THEN RETURN false; END IF;
  reason := CASE WHEN r.cancel_requested THEN 'cancelled' ELSE p_reason END;
  IF r.status = 'leased' AND reason NOT IN ('cancelled', 'invalid_request', 'infrastructure_failure') THEN
    RAISE EXCEPTION 'run has not started' USING ERRCODE = '22023';
  END IF;
  UPDATE runs SET status = 'terminal', terminal_reason = reason,
    lease_token = NULL, lease_expires_at = NULL WHERE id = p_run;
  PERFORM _job_event(p_run, 'finished', jsonb_build_object('reason', reason));
  RETURN true;
END;
$$;

CREATE OR REPLACE FUNCTION rustforge_private.job_cancel(p_owner uuid, p_run uuid)
RETURNS boolean LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, rustforge_private AS $$
DECLARE r runs%ROWTYPE;
BEGIN
  SELECT * INTO r FROM runs WHERE id = p_run AND owner_id = p_owner FOR UPDATE;
  IF NOT FOUND THEN RETURN false; END IF;
  IF r.status = 'terminal' OR r.cancel_requested THEN RETURN true; END IF;
  IF r.status = 'queued' AND r.attempt = 0 THEN
    UPDATE runs SET status = 'terminal', terminal_reason = 'cancelled', cancel_requested = true WHERE id = p_run;
    PERFORM _job_event(p_run, 'finished', jsonb_build_object('reason', 'cancelled'));
  ELSE
    UPDATE runs SET cancel_requested = true WHERE id = p_run;
    PERFORM _job_event(p_run, 'cancel_requested', '{}'::jsonb);
  END IF;
  RETURN true;
END;
$$;

COMMIT;
