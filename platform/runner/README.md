# RustForge runner

**Website execution is disabled.** The one-request CLI and `--worker`
remain disabled. The separate `--staging-worker` mode requires an explicitly
registered host, a dedicated staging database and a restricted worker role.
It must only be configured on a qualified dedicated host.

The runner contains only two embedded, byte-pinned catalog releases, out of the 54
workspace challenges. A Linux/amd64 dedicated worker and
a trusted local Docker daemon are required; do not expose its socket to learners.
The daemon must register the genuine gVisor `runsc` runtime under `runsc`, with
no runtime arguments, and report memory, swap, process and CPU quota support.
The daemon configuration,
runsc binary, image and host are trusted operator inputs. The runner checks the
runtime registration and the created container's runtime, but cannot prove a
malicious or misconfigured daemon provides isolation.

Preload a trusted linux/amd64 image referenced by an immutable `@sha256:` digest.
It must have no declared volumes and contain Rust 1.89.0 under rustup with
`/usr/local/cargo/bin/cargo`. Dependencies must be available offline; the two
current bundles have no external dependencies. Set:

```
RUSTFORGE_BUNDLE_ROOT=/absolute/path/to/platform/catalog/bundles
RUSTFORGE_SCRATCH_ROOT=/absolute/path/to/private/worker/scratch
RUSTFORGE_RUNNER_IMAGE=registry.example/image@sha256:<64-lowercase-hex-digits>
```

The scratch root must already exist, be owned by the worker's effective UID,
and have mode exactly `0700`. Every ancestor from `/` must be a real directory
(no symlinks), owned by root or the worker, and not group- or other-writable.
The worker's filesystem UID must equal its effective UID. The runner checks
these conditions before creating files and keeps each job directory private.
Use a local filesystem with Linux POSIX permission and ACL-mask semantics;
do not grant untrusted users the worker UID, root, DAC-bypass privileges,
access to the Docker daemon, or permission to change these directories.
The trusted daemon must be able to traverse the root and bind-mount the
workspace. The CLI connects only to `unix:///var/run/docker.sock`; it never
falls back to host execution or another OCI runtime. `--check-runtime` checks
runtime registration only, not the scratch root, image, resource enforcement
or isolation.

`action` is `check`, `run`, or `test`; `edits` defaults to `[]`. Fields not
shown are rejected. Edits replace exact release-ACL source paths or add at most
16 `tests/learner_<name>.rs` files, where `<name>` is 1–64 ASCII letters,
digits or underscores. Official tests and manifests cannot be edited. The total
edit content is limited to 256 KiB and the JSON request to 2 MiB. Run uses only
the release's fixed arguments; there is no user stdin or arbitrary argument API.

Execution captures a structured result internally:

```json
{"action":"test","status":"failed","exitCode":101,"stdout":"","stderr":""}
```

`status` is `passed`, `failed`, `timed_out`, `output_limit`, or `memory_limit`;
`exitCode` is an integer or null. Output is lossy UTF-8, jointly limited to
256 KiB. The worker terminates on uncertain runtime or cleanup errors and leaves
the lease quarantined for recovery.

Containers are non-root, network-disabled, capability-dropped, read-only,
offline and constrained to 2 CPUs, 768 MiB memory, 128 processes, 30 seconds
and bounded tmpfs storage. The temporary filesystem is explicitly executable
because Cargo must run compiled programs and test binaries; confinement relies
on the sandbox and the other isolation controls, not on `noexec`.
A successful operation removes the container and scratch
directory; an ownership label prevents cleanup of unrelated containers. Uncertain
errors preserve scratch for operator investigation. Cancellation for queued runs is persisted in PostgreSQL.

## Durable jobs

On a fresh database, a trusted migration owner applies
`001_workspaces.sql`, optionally `002_interviews.sql` if interviews are needed,
then `003_runs.sql`, then `004_runs_fail_closed.sql`, in that order. On a database
with the earlier 003 already applied, apply only 004 after the existing
migrations; never rerun 003. Before 004, stop and fence **all** old workers and
other claim/finalize/cancel callers, including in-flight transactions. Database
DDL alone cannot stop an already-running old function body from resuming. Keep
execution disabled after migration. 004 takes an exclusive table lock and
atomically replaces the constraint and functions without modifying rows, leases,
events, owners, or existing function grants. A schema with an unexpected
constraint name or unsupported historical terminal reason causes rollback; it
must be investigated, not silently normalized.

The functions are private. A staging worker role needs the grants documented
below. Keep table access, function ownership and administrative privileges with
the migration owner. Never expose queue functions through PostgREST or grant them
to anonymous/authenticated roles.

`jobs` accepts a caller-created PostgreSQL `Client`. The worker accepts one
explicit Unix socket on a trusted local server, or one TCP host using
`sslmode=require`. TCP uses TLS with certificate-chain and hostname validation;
unencrypted fallback, multiple hosts and `hostaddr` are rejected. The system
trust store is used by default. For a database using a private CA, set
`RUSTFORGE_DATABASE_CA_CERT` to its PEM certificate; it is added to the system
trust store. Protect the connection string and CA file on the worker host.
Enqueue keys are scoped to an owner and replay only an identical workspace,
revision and action. Claims are transactional, use `SKIP LOCKED`, and issue a
fresh token for the only attempt. Lease durations are 1–120
seconds. Every start, renewal, output append and finalize is fenced by that
token and the unexpired lease. Cancellation is persisted, overrides an
otherwise successful finalize, and is returned by renewal. Poll events with an
exclusive sequence cursor; a call returns at most 100. Output is capped at
480 events, 8 KiB per event and 256 KiB combined per run.
Output must be valid PostgreSQL text (no NUL). Lifecycle events are separate.

The staging worker accepts `RUSTFORGE_DATABASE_URL` as a libpq
connection string with an explicit host. Its claim path validates the immutable
revision against the two pinned releases and ACL before starting a sandbox;
unsupported versions or invalid edits finalize as `invalid_request` while still
leased. Enqueue itself does not validate runner support. The worker applies the immutable revision map through the bundle
ACL, renews on a separate connection, requests sandbox termination on cancellation
or a missing heartbeat, removes the sandbox and scratch, then appends buffered
output and finalizes. NUL output bytes are replaced with `?`; stdout and stderr
are separate events and ordering between streams is not preserved. Unsuccessful
check, test and run actions report generic `failed`: a Cargo exit status alone
cannot distinguish compilation failure from test or runtime failure.
The worker exits on uncertain errors instead of claiming further jobs.

## Crash recovery and staging worker startup

Apply `007_staging_worker_recovery.sql` after 004 in a dedicated staging database.
The migration creates no worker registration and grants no worker or web
privileges. The web migration command does not apply this migration. Fence every
legacy claimant and revoke any legacy claim grants before configuring the staging
worker. Legacy active jobs and previously attempted queued jobs require
independent operator reconciliation and block the staging worker.

The dedicated VM must run a single trusted Docker daemon. Keep its Linux machine
ID and private scratch root persistent across reboots, and reserve both the root
and Docker namespace for this worker. Record the actual `/etc/machine-id`, the
canonical absolute scratch directory, its inode from `stat -c %i`, and the
qualified Rust image digest in the singleton `staging_worker_host` row. Register
only after the host and pinned image have been qualified. Do not reuse this
registration or the worker credential on a different host.

Grant the trusted, non-owner staging role only schema usage and these functions.
Use a distinct credential and keep it on the dedicated worker host.

```sql
GRANT USAGE ON SCHEMA rustforge_private TO rustforge_staging_worker;
GRANT EXECUTE ON FUNCTION
  rustforge_private.job_staging_claim(text,text,text,text,integer),
  rustforge_private.job_start(uuid,uuid),
  rustforge_private.job_renew(uuid,uuid,integer),
  rustforge_private.job_append(uuid,uuid,text,text),
  rustforge_private.job_finalize(uuid,uuid,text)
TO rustforge_staging_worker;
```

`--staging-worker` takes the host lock, reconciles the scratch and Docker
inventories, and verifies the pinned image before connecting to PostgreSQL. It
keeps the lock for its lifetime and checks the inventories again before each
claim. The claim function verifies the registration, fences concurrent claims,
and closes only expired staging leases assigned to that registered host. It
records cancellation or infrastructure failure once. Recovered jobs are never
retried automatically. A live lease blocks claiming until it expires.

The runner fsyncs a boot marker before contacting Docker. When the marker
belongs to the current boot, startup stops because Docker may still be handling
a request from the old process. With the worker stopped, reboot the dedicated
VM and restart the staging worker. You can also run `--recover-host` for
host-only cleanup or `--check-host` for read-only inventory checks. Recovery
checks the matching container ID, name, labels, runtime and workspace bind
mount before deleting it. Unknown evidence blocks startup and needs an operator.

Run `cargo test --manifest-path platform/runner/Cargo.toml` for unit tests.
The ignored `jobs` integration test requires `RUSTFORGE_TEST_DATABASE_URL`
pointing to a fresh, disposable local PostgreSQL cluster; it creates schema and
roles and must never run against an existing or production cluster. Run it
with `cargo test --manifest-path platform/runner/Cargo.toml --test jobs -- --ignored`.
The ignored runsc smoke test cannot pass while execution is disabled; it is not
a mechanism for overriding the gate. The staging recovery database test uses a separate fresh disposable cluster and runs with `--test staging_recovery -- --ignored`.
The separate ignored `trusted_binary_can_execute_in_runner_tmpfs` test uses only
the configured trusted Rust image, and can be run on a dedicated test host with
`RUSTFORGE_RUNNER_IMAGE` set to its pinned digest. It does not bypass the worker
gate or qualify isolation.
Before admitting learners, independently qualify the actual host and image:
network and metadata denial, filesystem and credential separation, hostile
build scripts/proc macros, quotas, timeouts, output flooding, teardown, daemon
failure and restart/orphan handling. The smoke test is not an isolation audit.

## Admission foundation (not enabled)

`006_run_admission.sql` adds an ungranted `job_admit` function for the two pinned
releases. It serializes admissions, checks workspace ownership and the current
saved revision, accepts only `check` or `test`, allows one nonterminal run per
account, four globally, and 20 new runs per account per hour. Idempotent retries
return the existing run. Its ungranted `job_recover` function returns an
owner-scoped latest run and its immutable revision overlay; the UI must
reconstruct it from the matching pinned challenge version. Nonterminal expired
jobs still consume capacity until an operator proves cleanup. The limits are
conservative initial values, not measured production capacity.

The opt-in `npm run db:migrate -- --staging-runs` setup installs this migration
in the staging ledger and grants status, events, cancellation and recovery.
Admission is ungranted. Before use, integrate its migration ordering and ledger,
ensure the trusted application has no direct or inherited access to
`job_enqueue` or the runs tables, audit every other grantee, and add worker
health-aware admission. The function accepts an owner ID from its caller; only a
service that verified that identity may receive execution rights. The web route
remains unconditionally unavailable and the runner safety gate remains in force.
This function alone cannot establish host isolation or recovery.

`cargo test --manifest-path platform/runner/Cargo.toml --test admission -- --ignored`
requires `RUSTFORGE_TEST_DATABASE_URL` pointing to a **fresh disposable**
PostgreSQL cluster. It creates the private schema and must never target
production.
