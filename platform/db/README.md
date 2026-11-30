# Workspace persistence

For a new database, the web project provides an automated setup:

```sh
cd web
npm run db:migrate
```

Create `web/.env.migrate.local` privately before running it:

```dotenv
RUSTFORGE_MIGRATION_DATABASE_URL="postgresql://MIGRATION_USER:PASSWORD@HOST:5432/postgres?sslmode=verify-full"
RUSTFORGE_APP_DB_PASSWORD="64_LOWERCASE_HEX_CHARACTERS"
```

Use the Supabase session-pooler or direct connection for the migration role,
not the app role. Generate the application password with `openssl rand -hex 32`
and keep it private. Percent-encode any special characters in the migration URL
password. Both variables are required; the migration URL must verify the server
certificate and hostname. The script applies 001, 002, 005, and 008 in one transaction
and creates `rustforge_app` with a SCRAM verifier and the grants below. It checks
recorded migration hashes and refuses an existing unmanaged schema or role.
Running it again is safe, but it does not change an existing role password.
The migration credential is privileged: do not put it in `web/.env.local`, send
it to the browser, or retain it on the application host. Remove the private
migration environment file after setup using your normal secret-management
practice. Both `.env` files are ignored by Git.

For an isolated staging database, run `npm run db:migrate -- --staging-runs`
from `web/` using staging credentials. This extends the existing workspace
ledger with 003, 004, 006, and 007 and grants the web role only run status, event
history, recovery and cancellation. Reuse the same flag for staging reruns.
The web role cannot admit or claim jobs. This setup does not provision a worker
login or enable learner execution.

The run API integration suite uses a separate disposable, TLS-enabled local
database named `rusthunt_run_api_test`. Supply its administrator and restricted
application connection strings as `RUSTFORGE_RUN_TEST_ADMIN_URL` and
`RUSTFORGE_RUN_TEST_APP_URL`. The suite seeds the schema and creates the
`rustforge_run_test_app` role, then checks owner scoping and recovery with a
local authentication fixture. Run it from `web/` with
`npx playwright test -c playwright.runs.config.ts`.

For local development with a Supabase session-pooler URL, run
`npm run db:prepare-local` from `web/` after migration. It verifies the
restricted role and creates `web/.env.local` without overwriting an existing
file. Add the Supabase publishable key to `NEXT_PUBLIC_SUPABASE_ANON_KEY` in
that file; never use a secret or service-role key. It sets
`RUSTFORGE_APP_ORIGIN` to `http://127.0.0.1:3000`. Add the exact callback URL
below to Supabase's allowed redirects, and restart the web server after editing.

Workspace setup applies migrations 001, 002, 005, and 008. Apply the migrations before
starting the updated application. Existing revisions receive an empty journal and
zero revealed hints. The application connects as the separate `rustforge_app` role, which
receives only the following explicit grants:

```sql
GRANT USAGE ON SCHEMA rustforge_private TO rustforge_app;
GRANT SELECT, INSERT ON rustforge_private.challenge_versions, rustforge_private.workspaces,
  rustforge_private.revisions TO rustforge_app;
GRANT UPDATE (head) ON rustforge_private.workspaces TO rustforge_app;
GRANT SELECT, INSERT ON rustforge_private.interviews, rustforge_private.interview_submissions TO rustforge_app;
GRANT UPDATE (status, started_at, deadline, frozen_at, frozen_revision_id, frozen_reason)
  ON rustforge_private.interviews TO rustforge_app;
```

Do not expose `rustforge_private` through PostgREST, grant it to Supabase's
`anon` or `authenticated` roles, or use the migration, service-role, or
superuser credentials for the web server. The web server is the trusted
authorization boundary; all reads and writes explicitly scope by the verified
Supabase user ID. Revisions and challenge versions are immutable, and the head
foreign key and transactional row lock enforce workspace-local CAS.

Configure the web server with:

- `DATABASE_URL`: the app-role PostgreSQL connection string, with TLS and
  certificate verification required for remote databases (e.g. `sslmode=verify-full`).
- `DATABASE_CA_CERT` (optional): the full PEM CA certificate for the database endpoint,
  including BEGIN/END lines, when its CA is not trusted by Node by default. When set,
  it supplies the trusted CA for the connection and TLS hostname verification remains
  enabled. Do not combine it with client certificate or key URL parameters.
- `NEXT_PUBLIC_SUPABASE_URL`: the Supabase project HTTPS URL.
- `NEXT_PUBLIC_SUPABASE_ANON_KEY`: the project's publishable/anon key, **not**
  its service-role key.
- `RUSTFORGE_APP_ORIGIN`: exact public origin, e.g. `https://example.com`, with
  no trailing slash; HTTP is accepted only for localhost/loopback development.
- `RUSTFORGE_INTERVIEW_EXPIRY_SECRET`: at least 32 bytes of cryptographically
  random secret for the expiry scheduler. This is separate from all auth keys.
  If absent, the scheduler endpoint fails closed; owner requests still expire
  their own sessions lazily.

Enable email-link authentication and allow exactly
`<RUSTFORGE_APP_ORIGIN>/api/auth/callback` in Supabase redirect configuration.
The link must be opened in the browser that requested it, because PKCE uses a
same-browser verifier cookie. Configure email delivery and rate limits at
Supabase and the deployment edge. Reverse proxies must preserve cookies and
serve the configured origin over HTTPS. No credentials belong in this repo.

## HTTP contract

All responses have `Cache-Control: private, no-store`. Every POST/PUT requires an
`Origin` header exactly equal to `RUSTFORGE_APP_ORIGIN`; JSON bodies require
`Content-Type: application/json`. Private endpoints verify the Supabase session
with `getUser()` on every request. IDs and heads are UUIDs.

- `POST /api/auth/sign-in` accepts `{"email":"learner@example.com"}` and
  returns `200 {"ok":true}` when the provider accepts the request.
- `GET /api/auth/callback?code=...` exchanges the PKCE code, sets session
  cookies, and redirects with 303 to `/`. Invalid/expired callbacks return JSON.
- `POST /api/auth/sign-out` returns `200 {"ok":true}` after sign-out.
- `POST /api/workspaces` accepts `{"challengeId":"fundamentals/01-variables-and-mutability","version":"<64-character bundle hash>"}`.
  Only currently published browser workspaces can be opened. Returns `201 {"workspace":...}`.
  Opening a workspace does not enable hosted execution.
- `GET /api/workspaces?cursor=<workspace UUID>` lists up to 20 owned practice
  workspaces, newest created first; omit the cursor for the first page. It returns
  `{"workspaces":[{"id":"...","challengeId":"...","title":"...","createdAt":"...","updatedAt":"..."}],"nextCursor":null}`.
  Supply the returned `nextCursor` for the next page. Interview workspaces are
  excluded; the listing does not contain source files.
- `GET /api/workspaces/{id}` returns `200 {"workspace":...}` for the owner.
- `PUT /api/workspaces/{id}/draft` accepts
  `{"expectedHead":"<current revision UUID>","files":{"src/lib.rs":"..."}}`
  and returns `200 {"workspace":...}`. `files` is the complete overlay,
  not a patch; omit an entry to revert that file to its starter. The initial
  overlay is `{}`. Permitted paths are the pinned version's editable paths and
  paths matching `^tests/learner_[a-z][a-z0-9_]{0,39}\.rs$` (up to 16). The overlay is
  limited to 128 files and 256 KiB of UTF-8 path and content bytes; request
  JSON is limited to 350 KiB, and invalid UTF-8, NUL, unpaired surrogates,
  duplicate keys, and unapproved paths are rejected.

Workspace shape: `{"id":"...","challengeId":"...","version":"...","head":"...","files":{},"journal":"","hintsRevealed":0,"createdAt":"<ISO-8601>"}`.

Workspace saves may additionally include `journal` and `hintsRevealed` together.
The journal is limited to 64 KiB of valid UTF-8 and hint state is an integer from
0 through 3. Both values are stored in the same immutable CAS revision as files.
Older clients that submit only files retain the prior journal and hint state.
Non-owned and missing workspaces both return 404. Concurrent saves with the
same head yield one success and one `409` (`conflict`); reload and merge before
retrying. Errors are `{"error":{"code":"...","message":"..."}}`; other
statuses include 400, 401, 403, 404, 413, 415 and 503. No run API is provided
by this persistence slice. A workspace stays pinned to its original version;
the deployment must retain that bundle separately to reconstruct its starter.

## Interview API

The interview start endpoint is intentionally unavailable: there is currently
no integrated durable evaluation queue or real reserved worker capacity. No
timer starts and no evaluation is queued or simulated. A future queue
integration must reserve evaluation capacity and start the timer atomically.
The API otherwise implements and tests the freeze invariants for active records.

All interview user routes use the same verified Supabase session, origin,
private-cache and error conventions as workspaces.

- `POST /api/interviews` accepts `{"challengeId":"...","version":"...","durationSeconds":3600}`.
  Omit `durationSeconds` to use the challenge's configured time in minutes.
  Otherwise it must be an integer from 60 through 14400, or `null` for untimed
  rehearsal. Returns `201 {"interview":...,"workspace":...}` with a new,
  pinned, empty-overlay workspace and hints disabled.
- `GET /api/interviews/{id}` returns `200 {"interview":...}`. Missing and
  non-owned IDs both return 404. A due active interview is frozen first.
- `POST /api/interviews/{id}/start` takes no body. A prepared interview returns
  `503 {"error":{"code":"evaluation_unavailable","message":"Evaluation admission is unavailable; interview was not started."}}`;
  other states return 409. It never sets a timer without reservation.
- `POST /api/interviews/{id}/submit` accepts `{"expectedHead":"<UUID>"}` or
  `{"expectedHead":"<UUID>","files":{"src/lib.rs":"..."}}`. The optional
  complete overlay is validated and saved atomically with freezing. Returns
  `200 {"interview":...}`. A stale head returns `409 conflict`; a prepared or
  frozen interview returns `409 interview_not_active` or `interview_closed`.
  A due interview freezes its last accepted head and returns
  `409 interview_expired`. Concurrent operations are serialized on the workspace.
- `POST /api/interviews/expire` is for a trusted scheduler, not browser users:
  send `Authorization: Bearer <RUSTFORGE_INTERVIEW_EXPIRY_SECRET>`. It returns
  `200 {"frozen":N}` after examining up to 50 due sessions. Schedule repeated
  calls externally; no scheduler is deployed by this repository. Missing or
  wrong credentials fail closed.

Interview shape: `{"id":"...","workspaceId":"...","challengeId":"...","version":"...","status":"prepared|active|submitted","durationSeconds":3600,"hintPolicy":"disabled","createdAt":"<ISO-8601>","startedAt":null,"deadline":null,"frozenAt":null,"frozenRevision":null,"frozenReason":null,"serverNow":"<ISO-8601>","evaluation":"unavailable"}`.
Nullable timestamps and frozen fields become ISO timestamps/UUID/reason
(`submitted` or `deadline`) as applicable. `serverNow` is database time.
Workspace `PUT /draft` retains its existing body/response but adds the 409
interview errors above for linked workspaces. Workspace GET also lazily freezes
a due interview. Revisions, submissions and submitted interviews are immutable.

## API tests

Use an isolated, disposable PostgreSQL instance; apply the migration and grant
the app-role permissions above. Then, from `web/`, run
`RUSTFORGE_TEST_DATABASE_URL="$DATABASE_URL" npx playwright test -c playwright.persistence.config.ts`.
The test starts a local fake Supabase HTTP provider and the Next development
server. It must never be pointed at a real Supabase project or production
database. The fake exists only in the test process and the application still
verifies each session through the provider's user endpoint.

Interview tests use separate ports 3423/3424 and isolated artifacts. Point
`RUSTFORGE_TEST_DATABASE_URL` and `RUSTFORGE_TEST_DATABASE_ADMIN_URL` only at
the app role and administrator of an isolated test database with migrations
001, 002, 005, and 008 applied. The administrator is used solely to seed active rows because actual
start intentionally fails closed. The test runs the current web source with
a separate Next.js artifact directory.

```sh
cd web
RUSTFORGE_TEST_DATABASE_URL="..." RUSTFORGE_TEST_DATABASE_ADMIN_URL="..." npx playwright test -c playwright.interviews.config.ts
```

Use a local fake provider and a disposable database for these fixtures.


### Practice write limits

Account writes allow up to 200 saved workspaces and 300 new practice revisions
in a rolling 24-hour period per account. An identical save preserves the current
revision. The limits apply to the application write path. They do not grant
permission to delete historical revisions.

Email sign-in requires migration 008 and the server-only
`RUSTFORGE_OTP_RATE_SECRET`. Generate 32 random bytes as 64 lowercase hexadecimal
characters. This key protects recipient fingerprints in the temporary limiter
table. The database applies a fixed 15-minute window with three attempts per
recipient and 120 total. Google OAuth does not use the email limiter.
Before release, verify the project's actual email and OTP settings in Supabase
under Authentication → Rate Limits. The [Management API](https://supabase.com/docs/reference/api/v1-get-auth-service-config)
can also read these with `auth:read` or `auth_config_read` access. Filter the
response to rate-limit settings before displaying or logging it.

### Practice revision retention

Migration 009 installs an operator-only maintenance function. Applying the
migration does not delete history. The policy keeps the current head, the ten
newest revisions, revisions from the last 90 days, all interview history, and
any run input. The application has no permission to invoke the function or
delete revisions.

Use the migration owner on a backed-up database. Preview a batch first and
repeat the delete call only while more work is needed. Schedule these calls
through an operator-controlled job after validating the policy on staging.
Suspend the job to stop retention. Recovery of a deleted revision requires a
backup.

```sql
SELECT rustforge_private.prune_practice_revisions(100, true);
SELECT rustforge_private.prune_practice_revisions(100, false);
```
