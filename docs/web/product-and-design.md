# RustForge Web product and interaction design

**Status** · Design proposal

RustForge Web is a browser workspace for debugging real Rust projects and rehearsing technical interviews. A learner opens a broken project, reproduces the symptom with Cargo, edits across files, adds a regression, and explains the fix. The workspace supports untimed practice. Timed mock interviews still require evaluation admission. The [54-challenge curriculum](../learning-roadmap.md) supplies the problems, tests, hints, and prerequisites.

See the [interview design](interview-mode.md), [execution architecture](architecture-and-runner.md), and [implementation plan](../../plan/feature-rustforge-web-1.md).

## Pages

| Route | Primary job |
| --- | --- |
| `/` | Introduce debugging practice. Offer Browse challenges and Mock interview. |
| `/challenges` | Search and filter by level, skill, time, starter failure type, and browser availability. |
| `/challenges/[level]/[slug]` | Read expectations, prerequisites, supported actions, and time estimate. |
| `/workspaces/[id]` | Edit, check, run, test, capture evidence, and submit a revision. |
| `/interview` | Choose a challenge and duration. See hint rules and what gets evaluated before starting. |
| `/interview/[id]/review` | Review a frozen revision, diff, run outcomes, and investigation notes. |
| `/progress` | Resume a draft or find the next challenge. Show practice completion and interviews separately. |

Visitors can browse without an account. Require sign-in before saving a workspace, using hosted compute, or starting an interview during the pilot. Challenges awaiting hosted validation stay visible with an availability label and a link to their local exercise.

## Visual direction

Put a light brief next to a graphite-blue editor. The signature interaction is opening a diagnostic and landing on its exact source span. The landing page has one **Play example** control that demonstrates this with labeled sample data. The demo needs no hosted run.

| Token | Role |
| --- | --- |
| #F6F8FC Paper | Catalog and brief surfaces |
| #17243A Ink | Text on light surfaces |
| #121B2B Editor | Source and console surface |
| #E7EDF7 Editor text | Text on dark surfaces |
| #294F9B Action blue | Primary controls and focus on light surfaces |
| #9CB9FF Focus blue | Selection and focus on dark surfaces |

Use **Instrument Sans** for briefs, navigation, and labels and **IBM Plex Mono** for source, diagnostics, and elapsed time. Align heading and reading columns to a common left edge. Cap brief paragraphs near 72 characters per line. Apply borders where panels separate tasks. Use icons and text for run states, and verify contrast before shipping the tokens.

### Desktop workspace

```text
RustForge / CLI calculator       Saved           [Check] [Run] [Test] [Submit]
──────────────────────────────────────────────────────────────────────────────
 Brief | Hints | Journal      Files            src/arithmetic.rs | tests/…
                              src
 Expected behavior               main.rs       13 │ pub fn …
 Reproduction                    arithmetic.rs 14 │ …
 Constraints                  tests
                                 integration…  ◄ current diagnostic
──────────────────────────────────────────────────────────────────────────────
 Runs | Problems | Output | Tests         Revision 12 · Check
 src/arithmetic.rs:14                    Open source span
```

At 1440 px, make the brief collapsible and the source and output panels resizable with pointer and keyboard controls. At 390 px, use **Brief**, **Code**, **Output**, and **Journal** tabs with an action menu. Preserve active files, drafts, and logs across tab changes. Provide a plain text editor with line numbers and source navigation on mobile or when Monaco fails to load. Monaco's maintainers list mobile browsers as unsupported. [Monaco Editor FAQ](https://github.com/microsoft/monaco-editor#faq)

### Editor and run behavior

- Keep one editor model per file so undo history and cursors survive tab switches. Label read-only tests, manifests, and fixtures. **Add regression test** creates a new editable test file.
- **Check** runs Cargo check. **Run** executes an approved example with optional bounded arguments or stdin for selected challenges. **Test** runs official and learner tests. **Submit** evaluates an immutable revision. **Cancel run** stops queued or active work.
- **Problems** shows compiler codes, paths, and primary and secondary spans. When a file changed after the run, open the exact run snapshot. Offer a separate action to open the current file.
- **Output** renders stdout and stderr as plain text. **Tests** shows identifiable case outcomes, with raw logs available. Distinguish compiler errors, assertion failures, time or resource limits, cancellation, and service errors.
- Show **Saving**, **Saved**, **Offline draft**, or **Save conflict**. Keep unsynced edits available. Offer a diff when two tabs save conflicting revisions.
- Make each hint a deliberate reveal. Preserve the seven journal prompts. Offer a starter-to-current diff and export of editable files.

### Motion and accessibility

| Trigger | Motion | Reduced motion |
| --- | --- | --- |
| Play example | Reveal one sample diagnostic, then highlight its source | Show the completed example |
| Open a diagnostic | Highlight its source for about 180 ms | Show a static focus indicator |
| Open console or hint | 150 ms opacity transition | Show immediately |
| Run state changes | Update text and icon, with optional brief opacity change | Update immediately |

Keep focus stable when results arrive. Provide a keyboard route out of the editor, labeled resize controls, visible focus, and shortcut customization. Announce final results and occasional timer milestones. Keep automatic output scrolling controllable. Honor the OS motion preference and offer an app setting. [W3C animation guidance](https://www.w3.org/WAI/WCAG22/Understanding/animation-from-interactions.html)

## Rollout

1. **First working slice** · Warehouse stock adjustment and CLI calculator exercise both compiler diagnostics and multi-file test failures.
2. **Private pilot** · Add Journaled key-value database, Bounded Tokio job queue, Generational memory pool, and Fragmented telemetry frames. Add interviews, review, and progress.
3. **Catalog rollout** · Enable the remaining hosted challenges in validated batches. Loopback networking challenges require an appropriate runner profile. The Miri exercise can retain its guided local audit until the nightly runner is verified.
4. **Later product work** · Explore interviewer rooms, collaboration, rust-analyzer support, narrated walks through the code, and playlists.
