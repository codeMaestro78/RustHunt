# RustForge Web architecture and hosted runner

## Stack decision

| Layer | Proposed stack | Reason |
| --- | --- | --- |
| Web and API | Next.js App Router, React, TypeScript, Node runtime | One deployable app for public pages, private workspaces, and authenticated route handlers. Browser code and server credentials stay in separate modules. |
| Editor and presentation | Monaco on desktop, native textarea fallback, CSS variables and transitions | Desktop file models, diff, and markers with a mobile fallback. Browser-side code owns editing and rendering. |
| Database and identity | Managed PostgreSQL and Supabase Auth with email link sign-in | One managed data tier for sessions, drafts, progress, jobs, and expiring worker leases. Verify identity server-side on every private route. |
| Worker | Rust, Tokio, SQLx, a trusted daemon on a separate Linux VM pool | Runs the existing Cargo ecosystem and handles asynchronous job leases, timeouts, and result events. |
| Execution isolation | gVisor `runsc` with OCI containers on dedicated Linux worker hosts | Disposable sandboxes for compiling and executing learner code. Use the pilot to qualify the runtime against RustForge's actual challenges. |
| Delivery and tests | One Node deployment, managed database, private runner hosts, Playwright and Rust integration tests | Independent deployability for the user-facing app and execution workers. No public worker API. |

Commit a JavaScript lockfile and pin the Node LTS major. Pin Rust, Cargo image, target architecture, dependencies, and sandbox runtime in the runner release manifest. Use stable Rust for the first profile and reproduce the current Cargo baselines there. The catalog currently uses edition 2024, a declared Rust 1.89 floor, and workspace-level dependencies.

[Next.js Route Handlers](https://nextjs.org/docs/app/getting-started/route-handlers) · [Monaco](https://github.com/microsoft/monaco-editor) · [Supabase SSR](https://supabase.com/docs/guides/auth/server-side/creating-a-client?framework=nextjs) · [gVisor security model](https://gvisor.dev/docs/architecture_guide/security/) · [Playwright projects](https://playwright.dev/docs/test-projects)

## Component flow

```mermaid
flowchart LR
    Browser["Browser IDE"] -->|HTTPS| App["Next.js app and API"]
    App --> Auth["Supabase Auth"]
    App --> DB["PostgreSQL"]
    Catalog["Trusted versioned challenge bundles"] --> App
    Catalog --> Worker["Rust worker on dedicated Linux hosts"]
    DB -->|Lease authorized job| Worker
    Worker -->|Fresh sandbox per job| Sandbox["gVisor sandbox with native Cargo"]
    Sandbox -->|Bounded output and exit status| Worker
    Worker -->|Run state and events| DB
    App -->|Polled events scoped to the caller| Browser
```

Start with cursor-based HTTP polling of the run event log every second while active, with backoff on service errors and slower polling in background tabs. Resume using the last event number. Add server-sent events later if measured latency or request volume justifies them. All learner-facing endpoints go through the web app.

## Reuse the Cargo catalog

Each challenge already has `.rustforge/challenge.toml`, a README, Cargo source, tests, and hints. The importer additionally reads `Cargo.toml` and target information. Use the full repository challenge ID as the stable key and a content hash as the immutable bundle version.

1. Import only reviewed, tracked files listed for a challenge. Parse metadata and validate the prerequisite graph. Render briefs and hints with raw HTML disabled.
2. Generate a minimal single-member workspace containing the selected package, its inherited package fields, and its dependency definitions. Preserve crate names, relative paths, fixtures, and Cargo targets. Build a per-bundle lockfile whose resolved dependency versions match the trusted root lockfile. Vendor dependencies during the trusted build, then verify the exported starter offline using `--locked --offline`.
3. Store a public manifest containing challenge ID, title, concepts, eligibility, file tree, and editable paths. Keep starter-verification fields and runner configuration in the trusted release manifest. Use the starter baselines for importer parity checks.
4. Mount manifests, dependencies, official tests, and fixtures read-only. Normal edits are restricted to approved Rust sources. New tests follow `tests/learner_<name>.rs`. Reject normalized path escapes, duplicates, symlinks, invalid encodings, unexpected files, and files over configured limits at the API and worker. Build from the immutable bundle with an overlay of the accepted revision. Cargo can write only to job-scoped build and temporary directories.
5. Keep practice and interview sessions pinned to the version they opened. Publishing a new bundle updates new sessions. Migrations for saved drafts require an explicit comparison.

Qualify a default runner profile with external networking disabled. Approve loopback-only tests using a separate profile after its own isolation tests. Add a nightly profile for Miri after validating the toolchain, execution limits, and compatibility. Expose supported actions per challenge, since some labs use a specialized tool. [Cargo vendor](https://doc.rust-lang.org/cargo/commands/cargo-vendor.html) · [gVisor networking](https://gvisor.dev/docs/user_guide/networking/)

## Execution and result model

The API accepts an action identifier, an immutable revision, and bounded text input when a bundle allows it. The worker maps each action to a known program and argument vector. User-provided arguments are passed as argument values after Cargo's separator. The initial UI exposes structured Run, Check, and Test commands through an output panel.

| User action | Execution |
| --- | --- |
| Check | Native Cargo check with JSON diagnostics |
| Run | Build the approved binary, then execute it with the bundle's example or validated arguments and stdin |
| Test | Build official and learner test targets, then run the package suite |
| Submit | Evaluate the selected revision using the bundle's approved test and verification policy |

Parse Cargo diagnostics from the build channel. Store revision, file path, span bytes, message, severity, and code. Convert bytes to editor positions using the exact UTF-8 source snapshot and test Unicode and CRLF handling. Keep raw logs for events the adapter cannot normalize. Learner output is untrusted text. A reported test line alone is insufficient to award completion. Require successful harness completion and coverage of the expected public cases. Cases compiled alongside candidate Rust can be inspected or imitated, even if their source is absent from the editor. Store independent verifier cases and expected outputs outside the learner sandbox and run supported programs through a narrow input/output adapter. Mark other results as practice evidence. [Cargo JSON messages](https://doc.rust-lang.org/cargo/reference/external-tools.html#json-messages)

Run lifecycle: `queued → leased → running → terminal`. Terminal reasons distinguish success, compiler error, test failure, runtime error, cancellation, limits, and infrastructure failure. Append numbered events without changing existing rows. Claim work with a short transaction using a row lock and `SKIP LOCKED`. Write a lease token, renew it while running, and include it in every state update. An expired worker cannot append events or finalize a result. Staging closes an expired lease only after the registered host verifies cleanup. The learner can submit a new run after recovery. Cancel through persisted intent so the worker can terminate the whole sandbox and release its lease. Make job creation idempotent per user and request key. [PostgreSQL locking clause](https://www.postgresql.org/docs/current/sql-select.html#SQL-FOR-UPDATE-SHARE)

## Persistence and API

| Record | Stores |
| --- | --- |
| `challenge_versions` | Stable ID, immutable hash, bundle metadata, approved action and runner profile |
| `workspaces` and `revisions` | Owner, version, current head, immutable file overlays, creation time |
| `runs` and `run_events` | Revision, action, lease, status, ordered bounded events, timings |
| `interviews` and `submissions` | Policy, timestamps, frozen revision, evaluation, retry state |
| `journals`, `hint_opens`, and `progress` | User notes, deliberate reveals, and verified completion per version |

- `POST /api/workspaces` opens a challenge version. `PUT /api/workspaces/[id]/draft` saves file overlays against an expected head and returns the new revision or a conflict.
- `POST /api/workspaces/[id]/runs` admits a run for an owned revision. `GET /api/runs/[id]/events?after=N` returns ordered events and status. `POST /api/runs/[id]/cancel` requests cancellation.
- `POST /api/interviews` prepares an owned, version-pinned workspace. `POST /api/interviews/[id]/start` creates the deadline. `POST /api/interviews/[id]/submit` freezes a revision. The server applies the same rule on expiry via a periodic task and on late private requests. One constraint guarantees a single frozen submission, even when timers and saves race.
- Require ownership checks for every private record and response. Scope database roles to the app, migrations, and worker. Use private tables and policies as appropriate. Verify session claims, validate mutation origins, use conservative cache headers for private pages, and redact operational logs. Local recovery drafts should be scoped to account and workspace, exportable, and cleared on sign-out on shared devices.

## Isolation and operating limits

- Run the web server, trusted worker, and learner sandbox with separate permissions. The trusted worker uses the container runtime. Learner code starts as an unprivileged user with no credentials, runtime socket, host filesystem, host networking, or writable shared caches. Disable external network and metadata access at the sandbox and host-network layers. Validate that the configured isolation runtime is in use and fail closed on startup errors.
- Set limits for CPU, wall time, memory, processes, writable space, and output. Destroy the sandbox and scratch space after success, failure, cancellation, or timeout. Reconcile orphaned sandboxes after worker restart. Streams and diagnostics are plain text data at the UI boundary.
- Start with one interactive run per account, one active interview, a bounded global queue, and a reserved evaluation slot for each started interview. Track worker queue age, build and run times, infrastructure failures, and cleanup failures. Pause admission when the pool is unhealthy.
- Pilot test values are 2 vCPU, 768 MiB RAM, 128 processes, 30 seconds wall time, and 256 KiB combined output per job. Limit draft overlays to 256 KiB. These are starting parameters. Measure cold builds, memory high-water marks, and challenge parity before selecting per-profile limits.
- Proposed retention is seven days for raw run output and 14 days for a private pilot's closed run records, with saved drafts and reviews kept until deletion. Retain only evidence needed to reconstruct a review. Confirm policy and expose deletion before inviting real users.

Track active jobs, CPU seconds per accepted run, and time the worker pool is idle. Estimate costs from measured compute, storage, and network usage before opening registration. Size the trial to a bounded cohort before expanding capacity.
