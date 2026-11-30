BEGIN;

CREATE INDEX revisions_workspace_created_idx ON rustforge_private.revisions (workspace_id, created_at DESC);

CREATE TABLE rustforge_private.otp_windows (
  window_start timestamptz NOT NULL,
  bucket text NOT NULL,
  used integer NOT NULL CHECK (used BETWEEN 1 AND 120),
  PRIMARY KEY (window_start, bucket)
);
REVOKE ALL ON rustforge_private.otp_windows FROM PUBLIC;

CREATE FUNCTION rustforge_private.take_otp_slot(p_recipient text) RETURNS boolean
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, rustforge_private, pg_temp AS $$
DECLARE
  current_window timestamptz;
BEGIN
  IF p_recipient IS NULL OR p_recipient !~ '^[0-9a-f]{64}$' THEN
    RETURN false;
  END IF;
  PERFORM pg_advisory_xact_lock(1381320275, 1330925601);
  current_window := date_bin(interval '15 minutes', clock_timestamp(), timestamptz '2000-01-01 00:00+00');
  DELETE FROM otp_windows WHERE window_start < current_window;
  IF EXISTS (SELECT 1 FROM otp_windows WHERE window_start = current_window AND
    ((bucket = 'global' AND used >= 120) OR (bucket = p_recipient AND used >= 3))) THEN
    RETURN false;
  END IF;
  INSERT INTO otp_windows (window_start, bucket, used)
    VALUES (current_window, 'global', 1), (current_window, p_recipient, 1)
    ON CONFLICT (window_start, bucket) DO UPDATE SET used = otp_windows.used + 1;
  RETURN true;
END;
$$;
REVOKE ALL ON FUNCTION rustforge_private.take_otp_slot(text) FROM PUBLIC;
COMMIT;
