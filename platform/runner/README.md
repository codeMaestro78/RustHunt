# RustForge runner

**Execution is disabled**, including both `--worker` and the one-request CLI.
Startup cannot prove exclusive ownership of the execution host, nor that all
previous sandboxes and in-flight daemon requests have been reconciled. A crashed
worker cannot enforce its wall timeout, so even a new job on the same host could
overlap an orphan. Neither an operator flag nor `--check-runtime` bypasses this
gate. The code below is a design under development, not an available execution
service. Do not grant execution-function privileges or enable admission.

The runner contains only two embedded, byte-pinned catalog releases, not all 52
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

For a one-request CLI invocation, write one UTF-8 JSON object to stdin and close it:

```json
{"challengeId":"beginner/01-calculator","version":"c58551bcf22e494ca08f8627136fe3dfab80d55f3e6ea83f4dbaaf3217bd89b3","action":"test","edits":[{"path":"tests/learner_example.rs","content":"#[test] fn example() {}"}]}
```

`action` is `check`, `run`, or `test`; `edits` defaults to `[]`. Fields not
shown are rejected. Edits replace exact release-ACL source paths or add at most
16 `tests/learner_<name>.rs` files, where `<name>` is 1–64 ASCII letters,
digits or underscores. Official tests and manifests cannot be edited. The total
edit content is limited to 256 KiB and the JSON request to 2 MiB. Run uses only
the release's fixed arguments; there is no user stdin or arbitrary argument API.

Successful CLI operation returns exit 0 and one JSON line:

```json
{"action":"test","status":"failed","exitCode":101,"stdout":"","stderr":""}
```

`status` is `passed`, `failed`, `timed_out`, `output_limit`, or `memory_limit`;
`exitCode` is an integer or null. Output is lossy UTF-8, jointly limited to
256 KiB. Invalid requests, runtime errors and cleanup errors return exit 1,
no result JSON, and a diagnostic on stderr.

Containers are non-root, network-disabled, capability-dropped, read-only,
offline and constrained to 2 CPUs, 768 MiB memory, 128 processes, 30 seconds
and bounded tmpfs storage. The temporary filesystem is explicitly executable
because Cargo must run compiled programs and test binaries; confinement relies
on the sandbox and the other isolation controls, not on `noexec`.
A successful operation removes the container and scratch
directory; an ownership label prevents cleanup of unrelated containers. Uncertain
errors preserve scratch for operator investigation. The CLI has no cancellation
interface. Independent grading and automatic orphan reconciliation are not implemented.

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

The functions are not public. For a future authorized deployment create distinct
non-owner, non-superuser roles and grant `USAGE` on `rustforge_private` to
each. Grant the trusted app role only `EXECUTE` on `job_enqueue`,
`job_cancel`, `job_events`, and `job_get`; grant the worker role only
`EXECUTE` on `job_claim`, `job_start`, `job_renew`, `job_append`, and
`job_finalize`. Do not grant direct table access or `_job_event`; do not
expose these functions through PostgREST or to anonymous/authenticated roles.
The app must authenticate the supplied owner ID itself. Function ownership,
the schema, migration role and database administrators remain trusted.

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

The disabled worker is intended to accept `RUSTFORGE_DATABASE_URL` as a libpq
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

**Quarantine is deliberate:** expired `leased`/`running` rows are never reclaimed,
even when cancellation was requested. Previously attempted `queued` rows, possible
under old 003 retry logic, are also never claimed or automatically finalized:
cancellation records intent without declaring cleanup. Infrastructure failures
are not retried.
A crash, database outage, daemon error or failed cleanup may leave an active
sandbox and a nonterminal run. No automatic reaper or reconciliation is provided.
An operator must first stop and fence the exact worker (including any pending
Docker requests), verify the trusted daemon and host, and inspect that run's
persisted lease token, when one remains. Earlier retry logic cleared prior tokens,
so previously attempted queued rows may have unidentifiable or multiple orphans;
do not infer cleanup from their queued state or assume the current token identifies
all prior attempts. Leave them quarantined unless an operator can independently
prove every relevant sandbox and pending operation is gone. For the present worker,
the corresponding container and private scratch directory
are named `rustforge-<lease-token-without-hyphens>`; the container must also
carry the matching `org.rustforge.token` label. Verify host, name, label and
ownership before removing that exact container and scratch directory; never
bulk-delete by label or touch unrelated containers. If the daemon or absence of
pending requests cannot be verified, leave the run quarantined. After verified
cleanup, an authorized database operator may mark the run terminal as
`infrastructure_failure` (or `cancelled` when requested), clearing lease fields
and appending a `finished` event transactionally using the private `_job_event`
function. This is an administrative action, not a worker permission. Never reset
the row to queued. Admission limits and a public run API are not implemented.
The gate must remain in place until an implementation actually verifies exclusive
host ownership and reconciliation, including pending daemon operations, before
every startup and claim, and holds ownership through cleanup. It also needs
independently qualified real gVisor, image, failure behavior and recovery.

Run `cargo test --manifest-path platform/runner/Cargo.toml` for unit tests.
The ignored `jobs` integration test requires `RUSTFORGE_TEST_DATABASE_URL`
pointing to a fresh, disposable local PostgreSQL cluster; it creates schema and
roles and must never run against an existing or production cluster. Run it
with `cargo test --manifest-path platform/runner/Cargo.toml --test jobs -- --ignored`.
The ignored runsc smoke test cannot pass while execution is disabled; it is not
a mechanism for overriding the gate.
The separate ignored `trusted_binary_can_execute_in_runner_tmpfs` test uses only
the configured trusted Rust image, and can be run on a dedicated test host with
`RUSTFORGE_RUNNER_IMAGE` set to its pinned digest. It does not bypass the worker
gate or qualify isolation.
Before admitting learners, independently qualify the actual host and image:
network and metadata denial, filesystem and credential separation, hostile
build scripts/proc macros, quotas, timeouts, output flooding, teardown, daemon
failure and restart/orphan handling. The smoke test is not an isolation audit.
