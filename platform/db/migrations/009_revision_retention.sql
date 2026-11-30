BEGIN;

CREATE INDEX revisions_retention_order_idx ON rustforge_private.revisions (created_at, id);

-- The application has INSERT and SELECT only on revisions. Maintenance runs as
-- the database owner and can delete old revisions while updates stay forbidden.
DROP TRIGGER revisions_immutable ON rustforge_private.revisions;
CREATE TRIGGER revisions_immutable BEFORE UPDATE ON rustforge_private.revisions
  FOR EACH ROW EXECUTE FUNCTION rustforge_private.reject_immutable_change();

CREATE FUNCTION rustforge_private.prune_practice_revisions(
  p_limit integer DEFAULT 100, p_dry_run boolean DEFAULT true
) RETURNS integer
LANGUAGE plpgsql SECURITY INVOKER SET search_path = pg_catalog, rustforge_private, pg_temp AS $$
DECLARE
  candidates uuid[];
  run_filter text := '';
  removed integer;
BEGIN
  IF p_limit IS NULL OR p_limit NOT BETWEEN 1 AND 500 OR p_dry_run IS NULL THEN
    RAISE EXCEPTION 'Invalid revision retention arguments' USING ERRCODE = '22023';
  END IF;
  -- The practice database can exist before the optional runner migration.
  IF to_regclass('rustforge_private.runs') IS NOT NULL THEN
    run_filter := 'AND NOT EXISTS (SELECT 1 FROM rustforge_private.runs j
      WHERE (j.workspace_id, j.revision_id) = (r.workspace_id, r.id))';
  END IF;
  EXECUTE '
    SELECT ARRAY(
      SELECT r.id FROM rustforge_private.revisions r
      JOIN rustforge_private.workspaces w ON w.id = r.workspace_id
      WHERE r.created_at < statement_timestamp() - interval ''90 days''
        AND r.id <> w.head
        AND NOT EXISTS (SELECT 1 FROM rustforge_private.interviews i WHERE i.workspace_id = w.id)
        AND (r.created_at, r.id) < (
          SELECT newest.created_at, newest.id FROM rustforge_private.revisions newest
          WHERE newest.workspace_id = w.id
          ORDER BY newest.created_at DESC, newest.id DESC LIMIT 1 OFFSET 9
        )
        ' || run_filter || '
      ORDER BY r.created_at, r.id LIMIT $1 ' ||
      CASE WHEN p_dry_run THEN '' ELSE 'FOR UPDATE OF r SKIP LOCKED' END || ')'
    INTO candidates USING p_limit;

  IF p_dry_run THEN
    RETURN cardinality(candidates);
  END IF;
  -- Foreign keys also protect references created while this transaction runs.
  DELETE FROM rustforge_private.revisions WHERE id = ANY(candidates);
  GET DIAGNOSTICS removed = ROW_COUNT;
  RETURN removed;
END;
$$;
REVOKE ALL ON FUNCTION rustforge_private.prune_practice_revisions(integer, boolean) FROM PUBLIC;

COMMIT;
