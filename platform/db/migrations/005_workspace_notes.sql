BEGIN;

ALTER TABLE rustforge_private.revisions
  ADD COLUMN journal text NOT NULL DEFAULT '',
  ADD COLUMN hints_revealed integer NOT NULL DEFAULT 0 CHECK (hints_revealed BETWEEN 0 AND 3);

COMMIT;
