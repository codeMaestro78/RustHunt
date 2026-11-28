---
goal: "Build RustForge Web with a browser IDE, native Rust execution, and mock interviews"
version: "1.0"
date_created: "2026-11-27"
last_updated: "2026-11-27"
owner: "RustForge maintainers"
status: "Planned"
tags: ["feature", "web", "rust", "education"]
---

# Introduction

![Status: Planned](https://img.shields.io/badge/status-Planned-blue)

Turn the existing Cargo curriculum into a browser product. Ship a working editor-to-runner slice first, then add timed interview practice and expand the catalog under tested runner profiles.

## 1. Requirements & Constraints

- **REQ-001** · Browse the catalog, open multi-file challenges, edit Rust sources, check, run, test, and inspect real Cargo results in the browser.
- **REQ-002** · Persist drafts, diffs, run history, journal notes, and practice progress.
- **REQ-003** · Support timed solo interviews with a server-owned deadline, frozen submission, and review based on evidence.
- **REQ-004** · Reuse existing briefs, prerequisites, specs, and progressive hints. Keep seeded defects for the learner to investigate.
- **SEC-001** · Treat compilation and execution as untrusted. Isolate both on dedicated Linux workers and set enforced quotas.
- **SEC-002** · Validate ownership of every private resource and serve learner output as plain text.
- **CON-001** · Enable challenges after the exported bundle matches the local starter baseline and its actions pass hosted-profile checks.
- **CON-002** · The design deliverable is Markdown. The paths below describe future implementation.
- **GUD-001** · Design for keyboard access, 1440 px and 390 px layouts, and reduced motion.
- **PAT-001** · Keep each run tied to an immutable challenge version and immutable source revision.

Paths are relative to the RustForge workspace. A phase depends on the prior phase unless a row specifies an earlier dependency. Initial runner limit values and operating rules live in the [architecture specification](../docs/web/architecture-and-runner.md).

## 2. Implementation Steps

### Implementation Phase 1

**GOAL-001** · Produce a reviewable product prototype and export two trusted challenge bundles.

| Task | Description | Completed | Date |
| --- | --- | --- | --- |
| TASK-001 | Create `web/src/app/page.tsx`, `web/src/app/challenges/page.tsx`, and workspace routes. Implement the asset-free sample diagnostic, layout, file navigation, and reduced motion using labeled fixture data. | Pending | Pending |
| TASK-002 | Implement `export_challenge` in `platform/catalog/src/export.rs`. Generate the minimal Cargo workspace, file ACL, locked dependencies, and version hash. Export the mutability exercise and calculator first. | Pending | Pending |
| TASK-003 | Add `web/e2e/design.spec.ts`. Check keyboard focus, diagnostic navigation, responsive layouts, and reduced-motion behavior. Capture 1440 px and 390 px screenshots for review. | Pending | Pending |

Exit gate · Both exported starters reproduce the local baseline under the pinned toolchain. The prototype exposes a usable end-to-end editing layout with fixture data explicitly labeled.

### Implementation Phase 2

**GOAL-002** · Host the two real Cargo challenges through an isolated development environment.

| Task | Description | Completed | Date |
| --- | --- | --- | --- |
| TASK-004 | Create `platform/db/migrations/001_workspaces.sql` and authenticate Next.js route handlers. Implement owner-scoped workspaces, immutable revisions, and compare-and-swap draft saves. | Pending | Pending |
| TASK-005 | Implement `claim_run`, `renew_lease`, and `finalize_run` in `platform/runner/src/jobs.rs`. Enforce idempotency, cancellation, bounded retries, and stale lease protection. | Pending | Pending |
| TASK-006 | Implement `execute_run` in `platform/runner/src/sandbox.rs`. Use approved action IDs, a fresh gVisor sandbox, offline Cargo, output caps, and teardown for every exit path. | Pending | Pending |
| TASK-007 | Connect `web/src/features/workspace/` to revision saves and run events. Render Cargo diagnostics, keep a raw log, and test source spans with Unicode and changed files. | Pending | Pending |
| TASK-008 | Add trust-boundary tests in `platform/runner/tests/isolation.rs` and route authorization tests in `web/e2e/workspace-access.spec.ts`. Assert allowed file operations, no external access, bounded work, and cross-user denial. | Pending | Pending |

Exit gate · A signed-in learner can edit, reload, check, run, test, and cancel in both real challenges. One fixture reaches the expected compiler error and the other shows expected failing tests. Isolation and ownership tests pass before any learner access.

### Implementation Phase 3

**GOAL-003** · Run a private six-challenge pilot with timed interviews and learning records.

| Task | Description | Completed | Date |
| --- | --- | --- | --- |
| TASK-009 | Implement `start_interview` and `freeze_submission` over `platform/db/migrations/002_interviews.sql`. Reserve evaluation admission when a session starts. Resolve save, submit, and expiry in transactions. | Pending | Pending |
| TASK-010 | Build `web/src/features/interview/` and `web/src/app/interview/[id]/review/page.tsx`. Implement clock, hint policy, frozen diff, evidence labels, and retry for infrastructure failure. | Pending | Pending |
| TASK-011 | Add journals, progressive hint reveals, progress, and editable source export. Wire add-test to `tests/learner_<name>.rs` and validate additions in the API and worker. | Pending | Pending |
| TASK-012 | Qualify the four remaining pilot bundles. In `web/e2e/interview.spec.ts`, exercise refresh, deadline, stale drafts, successful submit, and evaluation retry. Measure runner costs, queue delays, and resource peaks. | Pending | Pending |

Exit gate · All six pilot bundles pass same-profile checks. Deadline, retries, and concurrent saves preserve one frozen revision. At 10 simulated learners with one run each, verify bounded admission and cleanup and publish measured queue and execution results. Agree on supported browsers, retention, and capacity limits before the invite.

### Implementation Phase 4

**GOAL-004** · Expand the hosted catalog with explicit compatibility qualification.

| Task | Description | Completed | Date |
| --- | --- | --- | --- |
| TASK-013 | Extend `platform/catalog/tests/parity.rs` to cover all 52 challenge IDs. Record UI availability and verified actions in each release manifest. | Pending | Pending |
| TASK-014 | Add isolated loopback and nightly Miri runner profiles. Qualify bounds, cleanup, local-only networking, execution correctness, and toolchain versions for each. | Pending | Pending |
| TASK-015 | Enable approved challenges in batches. Check worker saturation and real browser behavior before expanding admission. Roll back availability flags without changing active challenge versions. | Pending | Pending |

Exit gate · All 52 challenges have explicit browser eligibility and evidence for every action offered. Challenges that require an unverified profile link to the current local workflow. Full browser coverage requires verified hosted support for all 52.

## 3. Alternatives

- **ALT-001** · In-browser WebAssembly compilation can suit small isolated examples. Native Linux workers match Cargo, file I/O, threads, and the multi-file projects in this curriculum.
- **ALT-002** · A public Rust snippet endpoint leaves execution limits and project features under a third party's control. The proposed runner owns its package formats, profiles, limits, and result model.
- **ALT-003** · An embedded cloud IDE could accelerate editor work. A purpose-built workspace can keep the candidate brief, diagnostics, revisions, and interview flow in one interface.
- **ALT-004** · A dedicated broker and live event streaming can follow measured demand. The pilot uses PostgreSQL leases and cursor-based polling.

## 4. Dependencies

- **DEP-001** · Next.js, React, TypeScript, Monaco, Playwright, and a pinned Node LTS.
- **DEP-002** · Managed PostgreSQL and Supabase Auth with verified server sessions.
- **DEP-003** · Dedicated Linux runner hosts with OCI and gVisor support. Validate loopback and resource enforcement on the actual host configuration.
- **DEP-004** · A pinned stable Rust image, reviewed dependency bundles, and versioned challenge releases.

## 5. Files

- **FILE-001** · `web/` for public pages, the IDE, private APIs, and browser tests.
- **FILE-002** · `platform/catalog/` for importer and parity tooling.
- **FILE-003** · `platform/runner/` for job leases, sandbox execution, and event handling.
- **FILE-004** · `platform/db/migrations/` for data and authorization policies.
- **FILE-005** · `docs/web/` for product, interview, and runner specifications.

## 6. Testing

- **TEST-001** · Verify both starter failure types and fixture parity offline. Assert that edited text can open the same compiled snapshot through a diagnostic span.
- **TEST-002** · Exercise build errors, failed assertions, cooldown or queue limits, cancellation, timeout, output caps, lost worker, and retry.
- **TEST-003** · Prove ownership enforcement, file boundaries, credential separation, resource cleanup, and cross-run isolation in a dedicated staging worker.
- **TEST-004** · Test timed submission with controlled time, refresh, disconnect, rejected late edits, and concurrent requests.
- **TEST-005** · Review desktop and mobile viewports with keyboard navigation, reduced motion, focus behavior, and run announcements. Validate a real mobile fallback before offering mobile editing.
- **TEST-006** · Confirm no auto-fix, validate progressive hints, and keep comparison against public tests separate from independent verifier evidence.

## 7. Risks & Assumptions

- **RISK-001** · Untrusted compilation and execution require a maintained isolation layer. Keep public admission closed until the isolation tests pass on the chosen hosts.
- **RISK-002** · Cold dependency builds and advanced labs can exceed a single resource profile. Measure before choosing quotas.
- **RISK-003** · Public tests and editable candidate Rust are appropriate for practice. High-stakes grading would require separate validation and review.
- **ASSUMPTION-001** · Solo interviews meet the pilot goal. Shared rooms, audio, and employer workflows are later features.
- **ASSUMPTION-002** · Deployment provider and spend depend on measured workload and operating budget. The plan defines service boundaries and starts with a small private cohort.

## 8. Related Specifications / Further Reading

- [Product design](../docs/web/product-and-design.md)
- [Mock interview design](../docs/web/interview-mode.md)
- [Architecture and runner](../docs/web/architecture-and-runner.md)
- [Existing curriculum](../docs/learning-roadmap.md)
