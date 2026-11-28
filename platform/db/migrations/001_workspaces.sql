BEGIN;

CREATE SCHEMA IF NOT EXISTS rustforge_private;
REVOKE ALL ON SCHEMA rustforge_private FROM PUBLIC;

CREATE TABLE rustforge_private.challenge_versions (
  challenge_id text NOT NULL,
  version text NOT NULL CHECK (version ~ '^[0-9a-f]{64}$'),
  editable_paths jsonb NOT NULL CHECK (jsonb_typeof(editable_paths) = 'array'),
  protected_paths jsonb NOT NULL CHECK (jsonb_typeof(protected_paths) = 'array'),
  created_at timestamptz NOT NULL DEFAULT now(),
  PRIMARY KEY (challenge_id, version)
);

CREATE TABLE rustforge_private.workspaces (
  id uuid PRIMARY KEY,
  owner_id uuid NOT NULL,
  challenge_id text NOT NULL,
  version text NOT NULL,
  head uuid NOT NULL,
  created_at timestamptz NOT NULL DEFAULT now(),
  FOREIGN KEY (challenge_id, version)
    REFERENCES rustforge_private.challenge_versions (challenge_id, version)
);
CREATE INDEX workspaces_owner_id_idx ON rustforge_private.workspaces (owner_id, id);

CREATE TABLE rustforge_private.revisions (
  id uuid PRIMARY KEY,
  workspace_id uuid NOT NULL REFERENCES rustforge_private.workspaces (id),
  files jsonb NOT NULL CHECK (jsonb_typeof(files) = 'object'),
  created_at timestamptz NOT NULL DEFAULT now(),
  UNIQUE (workspace_id, id)
);
ALTER TABLE rustforge_private.workspaces ADD CONSTRAINT workspace_head_fk
  FOREIGN KEY (id, head) REFERENCES rustforge_private.revisions (workspace_id, id)
  DEFERRABLE INITIALLY DEFERRED;

CREATE FUNCTION rustforge_private.reject_immutable_change() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
  RAISE EXCEPTION 'immutable record';
END;
$$;
CREATE TRIGGER revisions_immutable BEFORE UPDATE OR DELETE ON rustforge_private.revisions
  FOR EACH ROW EXECUTE FUNCTION rustforge_private.reject_immutable_change();
CREATE TRIGGER versions_immutable BEFORE UPDATE OR DELETE ON rustforge_private.challenge_versions
  FOR EACH ROW EXECUTE FUNCTION rustforge_private.reject_immutable_change();

REVOKE ALL ON ALL TABLES IN SCHEMA rustforge_private FROM PUBLIC;
REVOKE ALL ON ALL FUNCTIONS IN SCHEMA rustforge_private FROM PUBLIC;
COMMIT;
