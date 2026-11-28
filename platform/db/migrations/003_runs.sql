BEGIN;

ALTER TABLE rustforge_private.workspaces
  ADD CONSTRAINT workspaces_run_identity_unique UNIQUE (id, owner_id, challenge_id, version);

CREATE TABLE rustforge_private.runs (
  id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  owner_id uuid NOT NULL,
  request_key text NOT NULL CHECK (octet_length(request_key) BETWEEN 1 AND 128),
  workspace_id uuid NOT NULL,
  revision_id uuid NOT NULL,
  challenge_id text NOT NULL,
  version text NOT NULL,
  action text NOT NULL CHECK (action IN ('check', 'run', 'test')),
  status text NOT NULL DEFAULT 'queued' CHECK (status IN ('queued', 'leased', 'running', 'terminal')),
  terminal_reason text CHECK (terminal_reason IN
    ('passed', 'failed', 'invalid_request', 'compiler_error', 'test_failure', 'runtime_error', 'cancelled',
     'timed_out', 'output_limit', 'memory_limit', 'infrastructure_failure')),
  attempt integer NOT NULL DEFAULT 0 CHECK (attempt BETWEEN 0 AND 2),
  lease_token uuid,
  lease_expires_at timestamptz,
  cancel_requested boolean NOT NULL DEFAULT false,
  last_event_seq bigint NOT NULL DEFAULT 0,
  output_events integer NOT NULL DEFAULT 0 CHECK (output_events BETWEEN 0 AND 480),
  output_bytes integer NOT NULL DEFAULT 0 CHECK (output_bytes BETWEEN 0 AND 262144),
  created_at timestamptz NOT NULL DEFAULT clock_timestamp(),
  updated_at timestamptz NOT NULL DEFAULT clock_timestamp(),
  UNIQUE (owner_id, request_key),
  FOREIGN KEY (workspace_id, owner_id, challenge_id, version)
    REFERENCES rustforge_private.workspaces (id, owner_id, challenge_id, version),
  FOREIGN KEY (workspace_id, revision_id)
    REFERENCES rustforge_private.revisions (workspace_id, id),
  CHECK ((status IN ('leased', 'running')) = (lease_token IS NOT NULL AND lease_expires_at IS NOT NULL)),
  CHECK ((status = 'terminal') = (terminal_reason IS NOT NULL))
);

CREATE INDEX runs_claim_idx ON rustforge_private.runs (created_at, id)
  WHERE status IN ('queued', 'leased', 'running');

CREATE TABLE rustforge_private.run_events (
  run_id uuid NOT NULL REFERENCES rustforge_private.runs (id),
  seq bigint NOT NULL CHECK (seq > 0),
  kind text NOT NULL,
  payload jsonb NOT NULL,
  created_at timestamptz NOT NULL DEFAULT clock_timestamp(),
  PRIMARY KEY (run_id, seq)
);
CREATE TRIGGER run_events_immutable BEFORE UPDATE OR DELETE ON rustforge_private.run_events
  FOR EACH ROW EXECUTE FUNCTION rustforge_private.reject_immutable_change();

-- Callers already hold the run row lock, or own the just-inserted row.
CREATE FUNCTION rustforge_private._job_event(p_run uuid, p_kind text, p_payload jsonb)
RETURNS void LANGUAGE plpgsql SET search_path = pg_catalog, rustforge_private AS $$
DECLARE n bigint;
BEGIN
  UPDATE runs SET last_event_seq = last_event_seq + 1, updated_at = clock_timestamp()
    WHERE id = p_run RETURNING last_event_seq INTO n;
  INSERT INTO run_events (run_id, seq, kind, payload) VALUES (p_run, n, p_kind, p_payload);
END;
$$;

CREATE FUNCTION rustforge_private.job_enqueue(
  p_owner uuid, p_key text, p_workspace uuid, p_revision uuid, p_action text
) RETURNS TABLE(run_id uuid, created boolean)
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, rustforge_private AS $$
DECLARE w workspaces%ROWTYPE; r runs%ROWTYPE; inserted uuid;
BEGIN
  IF p_owner IS NULL OR p_key IS NULL OR octet_length(p_key) NOT BETWEEN 1 AND 128
     OR p_workspace IS NULL OR p_revision IS NULL OR p_action IS NULL
     OR p_action NOT IN ('check', 'run', 'test') THEN
    RAISE EXCEPTION 'invalid run request' USING ERRCODE = '22023';
  END IF;
  SELECT * INTO w FROM workspaces WHERE id = p_workspace AND owner_id = p_owner FOR KEY SHARE;
  IF NOT FOUND OR NOT EXISTS (SELECT 1 FROM revisions WHERE workspace_id = p_workspace AND id = p_revision) THEN
    RAISE EXCEPTION 'workspace or revision unavailable' USING ERRCODE = '22023';
  END IF;
  INSERT INTO runs (owner_id, request_key, workspace_id, revision_id, challenge_id, version, action)
    VALUES (p_owner, p_key, p_workspace, p_revision, w.challenge_id, w.version, p_action)
    ON CONFLICT (owner_id, request_key) DO NOTHING RETURNING id INTO inserted;
  IF inserted IS NOT NULL THEN
    PERFORM _job_event(inserted, 'queued', '{}'::jsonb);
    RETURN QUERY SELECT inserted, true;
    RETURN;
  END IF;
  SELECT * INTO r FROM runs WHERE owner_id = p_owner AND request_key = p_key;
  IF NOT FOUND OR r.workspace_id <> p_workspace OR r.revision_id <> p_revision OR r.action <> p_action THEN
    RAISE EXCEPTION 'idempotency key conflict' USING ERRCODE = '22023';
  END IF;
  RETURN QUERY SELECT r.id, false;
END;
$$;

CREATE FUNCTION rustforge_private.job_claim(p_lease_seconds integer)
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

CREATE FUNCTION rustforge_private.job_start(p_run uuid, p_token uuid)
RETURNS boolean LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, rustforge_private AS $$
DECLARE r runs%ROWTYPE;
BEGIN
  SELECT * INTO r FROM runs WHERE id = p_run FOR UPDATE;
  IF NOT FOUND OR r.status <> 'leased' OR r.lease_token IS DISTINCT FROM p_token
     OR r.lease_expires_at <= clock_timestamp() OR r.cancel_requested THEN RETURN false; END IF;
  UPDATE runs SET status = 'running' WHERE id = p_run;
  PERFORM _job_event(p_run, 'running', '{}'::jsonb);
  RETURN true;
END;
$$;

-- NULL means the lease is lost; otherwise the boolean is persisted cancellation intent.
CREATE FUNCTION rustforge_private.job_renew(p_run uuid, p_token uuid, p_lease_seconds integer)
RETURNS boolean LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, rustforge_private AS $$
DECLARE r runs%ROWTYPE;
BEGIN
  IF p_lease_seconds IS NULL OR p_lease_seconds NOT BETWEEN 1 AND 120 THEN
    RAISE EXCEPTION 'invalid lease duration' USING ERRCODE = '22023';
  END IF;
  SELECT * INTO r FROM runs WHERE id = p_run FOR UPDATE;
  IF NOT FOUND OR r.status NOT IN ('leased', 'running') OR r.lease_token IS DISTINCT FROM p_token
     OR r.lease_expires_at <= clock_timestamp() THEN RETURN NULL; END IF;
  UPDATE runs SET lease_expires_at = clock_timestamp() + make_interval(secs => p_lease_seconds),
    updated_at = clock_timestamp() WHERE id = p_run;
  RETURN r.cancel_requested;
END;
$$;

CREATE FUNCTION rustforge_private.job_append(p_run uuid, p_token uuid, p_kind text, p_text text)
RETURNS boolean LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, rustforge_private AS $$
DECLARE r runs%ROWTYPE;
BEGIN
  IF p_kind IS NULL OR p_kind NOT IN ('stdout', 'stderr', 'diagnostic')
     OR p_text IS NULL OR octet_length(p_text) > 8192 THEN
    RAISE EXCEPTION 'invalid output event' USING ERRCODE = '22023';
  END IF;
  SELECT * INTO r FROM runs WHERE id = p_run FOR UPDATE;
  IF NOT FOUND OR r.status <> 'running' OR r.lease_token IS DISTINCT FROM p_token
     OR r.lease_expires_at <= clock_timestamp() OR r.cancel_requested OR r.output_events >= 480
     OR r.output_bytes + octet_length(p_text) > 262144 THEN RETURN false; END IF;
  UPDATE runs SET output_events = output_events + 1, output_bytes = output_bytes + octet_length(p_text)
    WHERE id = p_run;
  PERFORM _job_event(p_run, p_kind, jsonb_build_object('text', p_text));
  RETURN true;
END;
$$;

CREATE FUNCTION rustforge_private.job_finalize(p_run uuid, p_token uuid, p_reason text)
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

CREATE FUNCTION rustforge_private.job_cancel(p_owner uuid, p_run uuid)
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

CREATE FUNCTION rustforge_private.job_events(p_owner uuid, p_run uuid, p_after bigint)
RETURNS TABLE(seq bigint, kind text, payload jsonb)
LANGUAGE sql STABLE SECURITY DEFINER SET search_path = pg_catalog, rustforge_private AS $$
  SELECT e.seq, e.kind, e.payload FROM run_events e JOIN runs r ON r.id = e.run_id
    WHERE r.id = p_run AND r.owner_id = p_owner AND e.seq > greatest(p_after, 0)
    ORDER BY e.seq LIMIT 100;
$$;

CREATE FUNCTION rustforge_private.job_get(p_owner uuid, p_run uuid)
RETURNS TABLE(status text, terminal_reason text, cancel_requested boolean)
LANGUAGE sql STABLE SECURITY DEFINER SET search_path = pg_catalog, rustforge_private AS $$
  SELECT r.status, r.terminal_reason, r.cancel_requested FROM runs r
    WHERE r.id = p_run AND r.owner_id = p_owner;
$$;

REVOKE ALL ON rustforge_private.runs, rustforge_private.run_events FROM PUBLIC;
REVOKE ALL ON FUNCTION rustforge_private._job_event(uuid,text,jsonb) FROM PUBLIC;
REVOKE ALL ON FUNCTION rustforge_private.job_enqueue(uuid,text,uuid,uuid,text) FROM PUBLIC;
REVOKE ALL ON FUNCTION rustforge_private.job_claim(integer) FROM PUBLIC;
REVOKE ALL ON FUNCTION rustforge_private.job_start(uuid,uuid) FROM PUBLIC;
REVOKE ALL ON FUNCTION rustforge_private.job_renew(uuid,uuid,integer) FROM PUBLIC;
REVOKE ALL ON FUNCTION rustforge_private.job_append(uuid,uuid,text,text) FROM PUBLIC;
REVOKE ALL ON FUNCTION rustforge_private.job_finalize(uuid,uuid,text) FROM PUBLIC;
REVOKE ALL ON FUNCTION rustforge_private.job_cancel(uuid,uuid) FROM PUBLIC;
REVOKE ALL ON FUNCTION rustforge_private.job_events(uuid,uuid,bigint) FROM PUBLIC;
REVOKE ALL ON FUNCTION rustforge_private.job_get(uuid,uuid) FROM PUBLIC;
COMMIT;
