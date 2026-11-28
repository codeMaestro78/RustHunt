# Mock interview session design

## Session flow

1. Choose an interview-ready challenge and duration. Default to the configured time and offer extended time and an untimed rehearsal.
2. Load the brief, editor, and public tests before offering **Start timer**. Include the symptom, expected behavior, allowed tools, and evaluation rules.
3. Reproduce the issue, inspect code, edit, run tests, and write one regression. **Submit** freezes a revision for evaluation.
4. Review the submitted diff, recorded evidence, test results, and reflection prompts. **Retry in Practice** opens a new workspace for the same challenge.

Example brief for the calculator:

> A billing adjustment returns the wrong balance for some signed integer expressions. Reproduce the discrepancy, repair the calculation, and write one regression test. Explain how you handled arithmetic errors.

## Time and save rules

| Event | Rule |
| --- | --- |
| Start timer | Set start and deadline from server time in one transaction. Record the challenge version, duration, and hint policy. |
| Refresh or reconnect | Fetch the existing session and recompute remaining time. A refresh has no effect on the deadline. |
| Save | Accept only while the session is active and before the deadline. A stale base revision returns a conflict and preserves the local draft. |
| Submit | Atomically freeze the accepted revision. If the learner has unsynced edits, save and submit them in one request or show why the operation failed. |
| Deadline | Freeze the last accepted revision, or the starter if none arrived. Show which revision was captured. |
| Evaluation after deadline | Accept evaluation for the frozen revision. Queue and execution time have no effect on the captured source. |
| Worker unavailable | Show **Evaluation unavailable**, preserve the submitted source, and offer retry on the same revision. |
| Offline at deadline | Preserve the browser draft for recovery in Practice. The interview review uses the last revision the server accepted before the deadline. |

Give reminders at five minutes and one minute when those milestones apply. Let the learner hide the timer. Use text for urgency. Default interview hints to unavailable and show that rule before starting. If a future interview policy permits hints, log deliberate opens and show them in review without automatic deductions. Practice offers all three intentional reveals.

## Review

Separate verified evidence from learner reflection. Evaluate the candidate against the behavior contract. The starter baseline exists to support reproduction.

| Evidence | Review |
| --- | --- |
| Build | Compiler outcome, reported diagnostics, and infrastructure states |
| Behavior | Official public test outcomes and separate verifier checks where supported |
| Regression | Whether learner tests ran and their outcomes. The learner or interviewer reviews the quality of the cases. |
| Change | File diff, exact submitted revision, and links to source spans |
| Investigation | Reproduction, root cause, Rust concept, fix, and prevention |
| Session | Duration, captured revision, and opened hints if the policy permits them |

Use a four-part rubric covering reproduction, reasoning, correctness evidence, and regression coverage. Label observations **Evidence present**, **Needs evidence**, or **Self-review**. Practice gives support through diagnostics, tests, and progressive hints. The pilot provides a solo rehearsal and no automated hiring verdict.
