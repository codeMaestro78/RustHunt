"use client";

import { memo, useEffect, useRef, useState } from "react";
import Link from "next/link";
import { signInLink } from "@/lib/sign-in-return";
import { useRouter } from "next/navigation";
import Markdown from "react-markdown";
import { Download, CloudUpload } from "lucide-react";
import { Button } from "@/components/ui/button";
import { useSessionStatus } from "@/features/auth/session";
import type { Preview, Sample, WorkspaceFile } from "@/lib/catalog";
import CodeEditor, { type SourceJump } from "./code-editor";
import StarterDiff from "./starter-diff";
import { useDraft } from "./use-draft";
import { api, draftPrefix, useAccountDraft, type AccountWorkspace } from "./account-draft";
import type { Draft } from "./use-draft";
import { parseCargoDiagnostics, type RunDiagnostic } from "@/lib/runs/cargo-diagnostics";
import styles from "./workspace.module.css";

type Panel = "Brief" | "Code" | "Output" | "Journal";
type ConsoleTab = "Problems" | "Output" | "Tests";
type Action = Sample["action"];
const actions = { check: "Check", run: "Run", test: "Test" } satisfies Record<Action, string>;
const panelNames: Panel[] = ["Brief", "Code", "Output", "Journal"];
const consoleTabs: ConsoleTab[] = ["Problems", "Output", "Tests"];
const learnerTestPath = /^tests\/learner_[a-z][a-z0-9_]{0,39}\.rs$/;

const Readme = memo(function Readme({ content }: { content: string }) {
  return (
    <div className={styles.markdown}>
      <Markdown components={{
        a: ({ href, children }) => href?.startsWith("https://")
          ? <a href={href} rel="noreferrer">{children}</a>
          : <span>{children}</span>,
      }}>{content.replace(/^# [^\n]+\n+/, "")}</Markdown>
    </div>
  );
});

function resultLabel(status: string) {
  return ({
    passed: "Passed",
    compile_error: "Compiler error",
    test_failure: "Tests failed",
    runtime_error: "Runtime error",
  } as Record<string, string>)[status] ?? status.replaceAll("_", " ");
}

export default function Workspace({ preview, account, practiceActions }: { preview: Preview; account?: AccountWorkspace; practiceActions?: React.ReactNode }) {
  return account ? <AccountEditor preview={preview} account={account} /> : <PreviewEditor preview={preview} practiceActions={practiceActions} />;
}

function PreviewEditor({ preview, practiceActions }: { preview: Preview; practiceActions?: React.ReactNode }) {
  const local = useDraft(preview.challenge.id, preview.version);
  const session = useSessionStatus();
  const latest = useRef(local.draft);
  const router = useRouter();
  useEffect(() => { latest.current = local.draft; }, [local.draft]);
  const [message, setMessage] = useState("");
  const [busy, setBusy] = useState(false);
  const [createdId, setCreatedId] = useState("");
  async function create() {
    setBusy(true); setMessage("");
    try {
      const { workspace } = await api("/api/workspaces", "POST", { challengeId: preview.challenge.id, version: preview.version });
      setCreatedId(workspace.id);
      localStorage.setItem(draftPrefix(workspace.id) + crypto.randomUUID(), JSON.stringify({ draft: latest.current, head: workspace.head, version: preview.version }));
      router.push(`/saved/${workspace.id}`);
    } catch (error) {
      setMessage((error as { status?: number }).status === 401 ? "Sign in before creating an account workspace." : `${error instanceof Error ? error.message : "Network error."} Your preview draft remains here; export it as a backup.`);
      setBusy(false);
    }
  }
  return <WorkspaceEditor preview={preview} practiceActions={practiceActions} {...local} update={(apply) => {
    local.update((previous) => { const next = apply(previous); latest.current = next; return next; });
  }} persistence={<div className={styles.persistence}>
    <Button variant="outline" disabled={busy} onClick={create}><CloudUpload aria-hidden="true" data-icon="inline-start" />{busy ? "Creating…" : "Create account workspace"}</Button>
    {session === "signed-out" && <Link href={signInLink(`/workspaces/${preview.challenge.id}`)}>Sign in</Link>}
    <p>Account saves sync files, journal, and hints. This browser draft stays here.</p>
    {local.recoveries.length > 0 && <details><summary>Recover a preview draft ({local.recoveries.length})</summary>
      <p>These browser-only copies are preserved when another tab or session edits the preview. Export before switching if needed.</p>
      {local.recoveries.map((key, index) => <button key={key} disabled={!local.saved} className={styles.utility} onClick={() => local.recover(key)}>Recover preview draft {index + 1}</button>)}
    </details>}
    {message && <p role="alert">{message}</p>}
    {createdId && !busy && <p>Workspace created, but the local copy could not be transferred. <Link href={`/saved/${createdId}`}>Open the empty account workspace</Link> after exporting your preview draft.</p>}
  </div>} />;
}

function AccountEditor({ preview, account }: { preview: Preview; account: AccountWorkspace }) {
  const local = useAccountDraft(account);
  const conflict = local.conflict;
  const comparison = conflict ? [...new Set([...Object.keys(local.draft.files), ...Object.keys(conflict.files)])].map((path) => {
    const starter = preview.files.find((file) => file.path === path)?.content ?? "";
    const content = local.draft.files[path] ?? starter;
    const remote = conflict.files[path] ?? starter;
    const localHasFile = Object.hasOwn(local.draft.files, path);
    const accountHasFile = Object.hasOwn(conflict.files, path);
    const presenceChanged = learnerTestPath.test(path) && localHasFile !== accountHasFile;
    return { path, content, remote, editable: true, accountHasFile, presenceChanged };
  }) : [];
  return <WorkspaceEditor preview={preview} {...local} accountSync={local.dirty ? "pending" : "synced"} execution={{ workspaceId: account.id, revisionId: local.base, blocked: local.dirty || local.busy || Boolean(local.conflict) }} persistence={<div className={styles.persistence}>
    <div className={styles.persistenceActions}>
      <button className={styles.primary} disabled={local.busy || !local.dirty || Boolean(local.conflict)} onClick={local.save}>{local.busy ? "Saving…" : "Save workspace to account"}</button>
      <Link href="/progress">My workspaces</Link>
    </div>
    <p>Find this workspace under My workspaces. Saving syncs files, journal notes, and revealed hints. Local drafts may be visible to others using this browser.</p>
    {local.initial.length > 0 && <details><summary>Recover a local draft ({local.initial.length})</summary>
      <p>Recovery copies are kept separately and are never deleted automatically. Export your current work before switching drafts.</p>
      {local.initial.map((item, index) => <button key={item.key} disabled={!local.saved || local.busy} className={styles.utility} onClick={() => local.recover(item.value)}>Recover draft {index + 1} {item.value.head === account.head ? "(current revision)" : "(older revision)"}</button>)}
    </details>}
    {local.conflict && <div>
      <p role="alert">The account revision changed. Your draft is intact. Compare the latest files and notes below, merge them into your draft, then acknowledge the merge before saving. Saving replaces the complete account workspace.</p>
      <StarterDiff files={comparison} edits={Object.fromEntries(comparison.map(({ path, remote }) => [path, remote]))} summary="Compare browser draft with account files" />
      <details><summary>Review account copies and notes</summary>
        {comparison.filter(({ remote, content, presenceChanged }) => remote !== content || presenceChanged).map(({ path, remote, presenceChanged, accountHasFile }) => (
          <button key={path} type="button" className={styles.utility} onClick={() => local.update((draft) => {
            const files = { ...draft.files };
            if (presenceChanged && !accountHasFile) delete files[path];
            else files[path] = remote;
            return { ...draft, files };
          })}>{presenceChanged && !accountHasFile ? `Remove ${path} from draft` : `Use account copy of ${path}`}</button>
        ))}
        <h2>Account journal</h2>
        <pre className={styles.remoteFiles}>{local.conflict.journal || "No notes saved."}</pre>
        <p>Hints revealed in account revision: {local.conflict.hintsRevealed ?? 0}</p>
      </details>
      <button className={styles.utility} onClick={local.merged}>I have merged the latest workspace into my draft</button>
    </div>}
    {local.message && <p role="status">{local.message}</p>}
  </div>} />;
}

type ExecutionContext = { workspaceId: string; revisionId: string; blocked: boolean };
type LiveRun = { id: string; revisionId: string; action: "check" | "test"; snapshot: Record<string, string>; status: string; reason: string | null; cancelRequested: boolean; output: string; diagnostics: RunDiagnostic[]; error: string };

function WorkspaceEditor({ preview, draft, update, saved, persistence, practiceActions, accountSync, execution }: { preview: Preview; draft: Draft; update: (apply: (previous: Draft) => Draft) => void; saved: boolean; persistence: React.ReactNode; practiceActions?: React.ReactNode; accountSync?: "pending" | "synced"; execution?: ExecutionContext }) {
  const { challenge } = preview;
  useEffect(() => {
    if (saved) return;
    const warn = (event: BeforeUnloadEvent) => { event.preventDefault(); };
    window.addEventListener("beforeunload", warn);
    return () => window.removeEventListener("beforeunload", warn);
  }, [saved]);
  const files = [
    ...preview.files,
    ...Object.keys(draft.files)
      .filter((path) => learnerTestPath.test(path) && !preview.files.some((file) => file.path === path))
      .sort()
      .map((path) => ({ path, content: "", editable: true })),
  ];
  const first = files.find((file) => file.path === "src/lib.rs")
    ?? files.find((file) => file.editable)
    ?? files[0];
  const [filePath, setFilePath] = useState(first.path);
  const [sample, setSample] = useState<Sample | null>(null);
  const [original, setOriginal] = useState(false);
  const [fromRun, setFromRun] = useState(false);
  const [liveRun, setLiveRun] = useState<LiveRun | null>(null);
  const [runError, setRunError] = useState("");
  const [recoveryState, setRecoveryState] = useState<"ready" | "checking" | "failed">(execution && challenge.executionAvailable ? "checking" : "ready");
  const [recoveryAttempt, setRecoveryAttempt] = useState(0);
  const [submitting, setSubmitting] = useState(false);
  const [cancelling, setCancelling] = useState(false);
  const submittingRef = useRef(false);
  const requestKey = useRef<{ signature: string; key: string } | null>(null);
  const [panel, setPanel] = useState<Panel>("Code");
  const [consoleTab, setConsoleTab] = useState<ConsoleTab>("Problems");
  const [briefTab, setBriefTab] = useState<"Brief" | "Hints">("Brief");
  const [jump, setJump] = useState<SourceJump | null>(null);
  const [sideWidth, setSideWidth] = useState(266);
  const [outputHeight, setOutputHeight] = useState(234);
  const [showBrief, setShowBrief] = useState(true);
  const [addingTest, setAddingTest] = useState(false);
  const [testName, setTestName] = useState("");
  const [testError, setTestError] = useState("");
  const hintCount = Math.min(draft.hintsRevealed, preview.hints.length);
  const hasRecordings = Boolean(preview.sample || Object.keys(preview.samples ?? {}).length);

  const file = files.find((entry) => entry.path === filePath) ??
    (fromRun && liveRun && Object.hasOwn(liveRun.snapshot, filePath)
      ? { path: filePath, content: liveRun.snapshot[filePath], editable: false } : first);
  const changed = files.some((entry) =>
    entry.editable && Object.hasOwn(draft.files, entry.path)
      && (learnerTestPath.test(entry.path) || draft.files[entry.path] !== entry.content));
  const text = !original && file.editable
    ? draft.files[file.path] ?? file.content
    : fromRun ? liveRun?.snapshot[file.path] ?? file.content : file.content;
  const diagnosticCount = sample?.diagnostics.length ?? liveRun?.diagnostics.length ?? 0;
  const runActive = Boolean(liveRun && liveRun.status !== "terminal");
  const pollingId = liveRun?.status === "pending" || liveRun?.status === "queued" || liveRun?.status === "leased" || liveRun?.status === "running" || liveRun?.status === "loading_output" ? liveRun.id : null;

  useEffect(() => {
    if (!execution?.workspaceId || !challenge.executionAvailable) return;
    const controller = new AbortController();
    api(`/api/workspaces/${encodeURIComponent(execution.workspaceId)}/active-run`, "GET", undefined, controller.signal)
      .then((result) => {
        if (controller.signal.aborted) return;
        if (result.run !== null) {
          const run = result.run;
          const idPattern = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i;
          if (!run || typeof run !== "object" || !idPattern.test(run.id) || !idPattern.test(run.revisionId) ||
              run.challengeId !== challenge.id || run.version !== preview.version ||
              (run.action !== "check" && run.action !== "test") ||
              !["queued", "leased", "running", "terminal"].includes(run.status) ||
              !run.files || typeof run.files !== "object" || Array.isArray(run.files)) throw new Error("Invalid recovery response");
          const editable = new Set(preview.files.filter((file) => file.editable).map((file) => file.path));
          const overlay = Object.entries(run.files) as [string, unknown][];
          if (overlay.length > 128 || overlay.some(([path, value]) => typeof value !== "string" || (!editable.has(path) && !learnerTestPath.test(path)))) throw new Error("Invalid recovery response");
          const snapshot = Object.fromEntries(preview.files.map((file) => [file.path, file.content]));
          for (const [path, value] of overlay) snapshot[path] = value as string;
          setSample(null);
          setLiveRun({ id: run.id, revisionId: run.revisionId, action: run.action, snapshot, status: "pending", reason: null, cancelRequested: false, output: "", diagnostics: [], error: "" });
        }
        setRecoveryState("ready");
      })
      .catch(() => { if (!controller.signal.aborted) setRecoveryState("failed"); });
    return () => controller.abort();
  }, [execution?.workspaceId, challenge.executionAvailable, challenge.id, preview.version, preview.files, recoveryAttempt]);

  useEffect(() => {
    if (!runActive) return;
    const warn = (event: BeforeUnloadEvent) => { event.preventDefault(); };
    window.addEventListener("beforeunload", warn);
    return () => window.removeEventListener("beforeunload", warn);
  }, [runActive]);

  useEffect(() => {
    if (!pollingId) return;
    const runId = pollingId;
    const controller = new AbortController();
    let timer: ReturnType<typeof setTimeout> | undefined;
    let cursor = 0;
    let stdout = "";
    let stderr = "";
    let cancelled = false;
    async function poll() {
      try {
        const result = await api(`/api/runs/${encodeURIComponent(runId)}?after=${cursor}`, "GET", undefined, controller.signal);
        if (!result.run || !Array.isArray(result.events) || !Number.isSafeInteger(result.nextCursor) || result.nextCursor < cursor || typeof result.hasMore !== "boolean" || !["queued", "leased", "running", "terminal"].includes(result.run.status)) throw new Error("Invalid run response.");
        for (const event of result.events) {
          if (!Number.isSafeInteger(event.seq) || event.seq <= cursor || !event.payload || typeof event.payload !== "object") throw new Error("Invalid run response.");
          cursor = event.seq;
          if (event.kind === "stdout" && typeof event.payload.text === "string") stdout += event.payload.text;
          if (event.kind === "stderr" && typeof event.payload.text === "string") stderr += event.payload.text;
          if (stdout.length + stderr.length > 300_000) throw new Error("Run output exceeded the display limit.");
        }
        if (result.nextCursor !== cursor || (result.hasMore && result.events.length === 0)) throw new Error("Invalid run response.");
        if (cancelled) return;
        setLiveRun((old) => old?.id === pollingId ? { ...old, status: result.run.status === "terminal" && result.hasMore ? "loading_output" : result.run.status, reason: typeof result.run.terminalReason === "string" ? result.run.terminalReason : null, cancelRequested: old.cancelRequested || result.run.cancelRequested === true, output: stdout + (stderr ? `\n${stderr}` : ""), diagnostics: parseCargoDiagnostics(stdout, old.snapshot) } : old);
        if (result.run.status !== "terminal" || result.hasMore) timer = setTimeout(poll, result.hasMore ? 50 : 1000);
      } catch (error) {
        if (!cancelled) setLiveRun((old) => old?.id === pollingId ? { ...old, status: "unavailable", error: error instanceof Error && error.message === "Run output exceeded the display limit." ? error.message : "Unable to retrieve run results. Your saved workspace is unchanged." } : old);
      }
    }
    void poll();
    return () => { cancelled = true; controller.abort(); if (timer) clearTimeout(timer); };
  }, [pollingId]);

  async function startRun(action: "check" | "test") {
    if (!execution || execution.blocked || !challenge.executionAvailable || recoveryState !== "ready" || submittingRef.current || runActive) return;
    submittingRef.current = true; setSubmitting(true); setRunError("");
    const signature = `${execution.workspaceId}:${execution.revisionId}:${action}`;
    if (requestKey.current?.signature !== signature) requestKey.current = { signature, key: crypto.randomUUID() };
    const snapshot = Object.fromEntries(files.map((entry) => [entry.path, entry.editable ? draft.files[entry.path] ?? entry.content : entry.content]));
    try {
      const result = await api("/api/runs", "POST", { workspaceId: execution.workspaceId, revisionId: execution.revisionId, action, requestKey: requestKey.current.key });
      if (typeof result.runId !== "string" || !/^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i.test(result.runId)) throw new Error("Invalid run response.");
      setSample(null); setOriginal(false); setFromRun(false); setConsoleTab("Problems"); setPanel("Output");
      setLiveRun({ id: result.runId, revisionId: execution.revisionId, action, snapshot, status: "pending", reason: null, cancelRequested: false, output: "", diagnostics: [], error: "" });
      requestKey.current = null;
    } catch (error) { setRunError(error instanceof Error && error.message !== "Invalid run response." ? error.message : "Unable to confirm the run request. Your saved workspace is unchanged."); }
    finally { submittingRef.current = false; setSubmitting(false); }
  }

  async function cancelRun() {
    if (!liveRun || !runActive || liveRun.status === "loading_output" || cancelling) return;
    setCancelling(true);
    try {
      const result = await api(`/api/runs/${encodeURIComponent(liveRun.id)}/cancel`, "POST", {});
      if (result.ok !== true) throw new Error("Invalid cancellation response.");
      setLiveRun((old) => old?.id === liveRun.id ? { ...old, cancelRequested: true } : old);
    } catch {
      setRunError("Unable to request cancellation. Check the run status and try again.");
    } finally { setCancelling(false); }
  }

  function openFile(entry: WorkspaceFile) {
    setFilePath(entry.path);
    setOriginal(false);
    setFromRun(false);
    setJump(null);
  }

  function addTest() {
    const path = `tests/learner_${testName}.rs`;
    if (!learnerTestPath.test(path)) {
      setTestError("Use lowercase letters, numbers, or underscores, starting with a letter.");
      return;
    }
    if (files.some((entry) => entry.path === path)) {
      setTestError("A test with this name already exists.");
      return;
    }
    if (files.filter((entry) => learnerTestPath.test(entry.path)).length >= 16) {
      setTestError("A workspace can contain at most 16 regression tests.");
      return;
    }
    update((previous) => ({ ...previous, files: { ...previous.files, [path]: "" } }));
    setFilePath(path);
    setOriginal(false);
    setJump(null);
    setPanel("Code");
    setAddingTest(false);
    setTestName("");
    setTestError("");
  }

  function showSample(action: Action) {
    const captured = preview.samples?.[action] ?? (preview.sample?.action === action ? preview.sample : null);
    if (!captured) return;
    setSample(captured);
    setConsoleTab(captured.diagnostics.length ? "Problems" : captured.tests.length ? "Tests" : "Output");
    setPanel("Output");
  }

  function openDiagnostic(diagnostic: Sample["diagnostics"][number] | RunDiagnostic, runSnapshot = false) {
    const entry = files.find(({ path }) => path === diagnostic.path);
    if (!entry && !(runSnapshot && liveRun && Object.hasOwn(liveRun.snapshot, diagnostic.path))) return;
    setFilePath(diagnostic.path);
    setOriginal(true);
    setFromRun(runSnapshot);
    setJump({ ...diagnostic });
    setPanel("Code");
  }

  function exportDraft() {
    const contents = JSON.stringify({
      challenge: challenge.id,
      version: preview.version,
      files: Object.fromEntries(files.filter((entry) => entry.editable).map((entry) => [
        entry.path, draft.files[entry.path] ?? entry.content,
      ])),
      journal: draft.journal,
      hintsRevealed: hintCount,
    }, null, 2);
    const url = URL.createObjectURL(new Blob([contents], { type: "application/json" }));
    const link = document.createElement("a");
    link.href = url;
    link.download = `rustforge-${challenge.id.split("/").at(-1)}.json`;
    link.click();
    setTimeout(() => URL.revokeObjectURL(url), 1000);
  }

  return (
    <main id="main" className={styles.workspace} tabIndex={-1}>
      <header className={styles.top}>
        <div>
          <Link href={`/challenges/${challenge.id}`} className={styles.back}>← Challenge brief</Link>
          <h1>{challenge.title}</h1>
        </div>
        <div className={styles.controls}>
          <span className={styles.save} role="status">
            <span aria-hidden="true" className={saved ? styles.savedDot : styles.unsavedDot} />
            {accountSync === "synced" ? "Account revision up to date"
              : accountSync === "pending" ? (saved ? "Workspace has unsynced changes · saved in this browser" : "Workspace has unsynced changes · draft in memory only")
              : saved ? changed || draft.journal || hintCount ? "Draft saved in this browser" : "Starter open" : "Draft in memory only"}
          </span>
          <Button type="button" variant="outline" onClick={exportDraft}><Download aria-hidden="true" data-icon="inline-start" />Export</Button>
        </div>
      </header>
      {practiceActions}
      {persistence}
      <div className={styles.runBar}>
        <p>{hasRecordings
          ? <><strong>Starter recordings.</strong> Captured results use the original starter; your edits and regression tests are not run.</>
          : <><strong>Browser execution unavailable.</strong> Edit and save locally; no starter results have been recorded for this challenge.</>}</p>
        <div className={styles.runActions}>
          {(Object.keys(actions) as Action[])
            .filter((action) => preview.samples?.[action] || preview.sample?.action === action)
            .map((action) => (
              <button key={action} type="button"
                className={action === preview.sample?.action ? styles.primary : styles.utility}
                onClick={() => showSample(action)}
              >{actions[action]} starter</button>
            ))}
          <details className={styles.localCommands}>
            <summary>Check and test locally</summary>
            <p>From a checkout of RustHunt, apply your edits to the challenge files, then run:</p>
            <pre tabIndex={0}>{`cargo run --locked -p rustforge -- check ${challenge.id}\ncargo run --locked -p rustforge -- test ${challenge.id}`}</pre>
          </details>
          {execution && <div className={styles.liveActions}>
            <div className={styles.runActions} aria-label="Check saved code">
              <button type="button" className={styles.primary} disabled={!challenge.executionAvailable || execution.blocked || submitting || runActive || recoveryState !== "ready"}
                onClick={() => void startRun("check")}>{submitting ? "Starting…" : "Check saved code"}</button>
              <button type="button" className={styles.utility} disabled={!challenge.executionAvailable || execution.blocked || submitting || runActive || recoveryState !== "ready"}
                onClick={() => void startRun("test")}>Test saved code</button>
              {runActive && liveRun?.status !== "loading_output" && <button type="button" className={styles.utility} disabled={cancelling || liveRun?.cancelRequested}
                onClick={() => void cancelRun()}>{cancelling ? "Cancelling…" : liveRun?.cancelRequested ? "Cancellation requested" : "Cancel run"}</button>}
            </div>
            {!challenge.executionAvailable
              ? <small>Code execution is unavailable for this challenge.</small>
              : <small>Runs the saved revision, not unsaved edits. {execution.blocked ? "Save and resolve conflicts first." : ""}</small>}
            {recoveryState === "checking" && <small role="status">Checking for an existing run…</small>}
            {recoveryState === "failed" && <p role="alert">Unable to check for an existing run. <button type="button" className={styles.utility} onClick={() => { setRecoveryState("checking"); setRecoveryAttempt((attempt) => attempt + 1); }}>Try again</button></p>}
            {runError && <p role="alert">{runError}</p>}
          </div>}
        </div>
      </div>
      <nav className={styles.mobileNav} aria-label="Workspace panels">
        {panelNames.map((name) => (
          <button key={name} type="button" aria-pressed={panel === name} aria-controls={name === "Code" ? "workspace-source" : name === "Output" ? "workspace-output" : "workspace-brief"} onClick={() => setPanel(name)}>{name}</button>
        ))}
      </nav>
      <div className={styles.bench} data-brief={showBrief}
        style={{ "--brief-width": `${sideWidth}px`, "--output-height": `${outputHeight}px` } as React.CSSProperties}>
        <aside id="workspace-brief" className={styles.brief} data-visible={panel === "Brief" || panel === "Journal"} data-journal={panel === "Journal"}>
          <nav className={styles.briefNav} aria-label="Brief and hint controls">
            {(["Brief", "Hints", "Journal"] as const).map((name) => (
              <button key={name} type="button"
                aria-pressed={panel === "Journal" ? name === "Journal" : briefTab === name}
                onClick={() => {
                  if (name === "Journal") setPanel("Journal");
                  else { setBriefTab(name); setPanel("Brief"); }
                }}>{name}</button>
            ))}
          </nav>
          <div className={styles.briefBody} role="region" aria-label="Challenge information" tabIndex={0}>
            {panel === "Journal" ? (
              <div className={styles.journal}>
                <h2>Investigation journal</h2>
                <p>Record the command or input that reproduced the problem and the result after your fix. Consider:</p>
                <ol className={styles.journalPrompts}>
                  <li>Observed problem: what happened?</li>
                  <li>Expected behavior: what should have happened?</li>
                  <li>Root cause: why did the code fail?</li>
                  <li>Rust concept: what did you misunderstand?</li>
                  <li>Fix: what did you change?</li>
                  <li>Prevention: how could you avoid this bug?</li>
                  <li>Lessons learned: what did you learn?</li>
                </ol>
                <textarea aria-label="Investigation notes" value={draft.journal}
                  onChange={(event) => {
                    const journal = event.currentTarget.value;
                    update((previous) => ({ ...previous, journal }));
                  }} placeholder="What did you observe?" />
                <StarterDiff files={files} edits={draft.files} />
              </div>
            ) : briefTab === "Brief" ? <Readme content={challenge.brief} /> : (
              <div>
                <h2>Hints</h2>
                {hintCount === 0 && <p>Reveal one hint at a time as you investigate.</p>}
                {preview.hints.slice(0, hintCount).map((hint, index) => (
                  <section key={index} className={styles.hint}><h3>Hint {index + 1}</h3><Readme content={hint} /></section>
                ))}
                {hintCount < preview.hints.length && (
                  <button type="button" className={styles.utility} onClick={() =>
                    update((previous) => ({ ...previous, hintsRevealed: Math.min(previous.hintsRevealed + 1, preview.hints.length) }))
                  }>Reveal hint {hintCount + 1}</button>
                )}
              </div>
            )}
          </div>
        </aside>
        {showBrief && <div className={styles.verticalSplit}>
          <input type="range" aria-label="Brief width" min="220" max="360" value={sideWidth}
            onChange={(event) => setSideWidth(event.target.valueAsNumber)} />
        </div>}
        <section id="workspace-source" className={styles.source} aria-label="Code workspace" data-visible={panel === "Code"}>
          <aside className={styles.files}>
            <div className={styles.filesHeading}>Files</div>
            {files.map((entry) => (
              <button key={entry.path} type="button" className={styles.file}
                aria-pressed={entry.path === file.path} onClick={() => openFile(entry)}
                title={entry.editable ? entry.path : `${entry.path} (read-only)`}>
                <span aria-hidden="true" className={styles.fileGlyph}>{entry.path.endsWith(".rs") ? "rs" : "≡"}</span>
                <span>{entry.path}</span>
                {!entry.editable && <><span className={styles.lock} aria-hidden="true">⌑</span><span className={styles.srOnly}>Read-only</span></>}
              </button>
            ))}
          </aside>
          <div className={styles.editColumn}>
            <div className={styles.editorTitle}>
              <button type="button" className={styles.briefToggle} aria-expanded={showBrief}
                onClick={() => setShowBrief(!showBrief)}>{showBrief ? "Hide brief" : "Show brief"}</button>
              <label className={styles.filePicker}><span className={styles.srOnly}>Source file</span>
                <select value={file.path} onChange={(event) => {
                  const entry = files.find((candidate) => candidate.path === event.target.value);
                  if (entry) openFile(entry);
                }}>
                  {files.map((entry) => <option key={entry.path} value={entry.path}>{entry.path}{entry.editable ? "" : " (read-only)"}</option>)}
                  {fromRun && !files.some((entry) => entry.path === file.path) && <option value={file.path}>{file.path} (run revision)</option>}
                </select>
              </label>
              <button id="editor-exit" type="button" className={styles.sourcePath}
                onClick={() => document.querySelector<HTMLElement>("[aria-label='Source editor, " + file.path + "']")?.focus()}>
                {file.path}
              </button>
              <span className={styles.readState}>{original ? (fromRun ? "Run revision" : "Starter revision") : !file.editable ? "Read-only" : "Editable"}</span>
              <button type="button" className={styles.addTest} aria-expanded={addingTest}
                onClick={() => { setAddingTest(!addingTest); setTestError(""); }}>Add regression test</button>
              {original && <button type="button" className={styles.returnButton} onClick={() => {
                setOriginal(false); setFromRun(false); setJump(null);
              }}>Open current file</button>}
              {addingTest && <form className={styles.testForm} onSubmit={(event) => { event.preventDefault(); addTest(); }}>
                <label htmlFor="learner-test-name">Test file name</label>
                <span>tests/learner_</span>
                <input id="learner-test-name" value={testName} maxLength={40}
                  aria-describedby={testError ? "learner-test-help learner-test-error" : "learner-test-help"}
                  aria-invalid={Boolean(testError)} onChange={(event) => setTestName(event.currentTarget.value)} />
                <span>.rs</span>
                <button type="submit">Create</button>
                <small id="learner-test-help">Start with a lowercase letter; use lowercase letters, numbers, and underscores.</small>
                {testError && <span id="learner-test-error" role="alert">{testError}</span>}
              </form>}
            </div>
            <CodeEditor path={file.path} modelKey={`${file.path}:${original ? (fromRun ? `run-${liveRun?.id}` : "starter") : "draft"}`}
              text={text} readOnly={original || !file.editable} jump={jump}
              onChange={(value) => {
                if (!file.editable || original) return;
                update((previous) => ({ ...previous, files: { ...previous.files, [file.path]: value } }));
              }} />
            <footer className={styles.editorFoot}><span>Rust · UTF-8</span><span>Escape exits the enhanced editor</span></footer>
          </div>
        </section>
        <section id="workspace-output" className={styles.console} aria-label="Run results" data-visible={panel === "Output"}>
          <div className={styles.horizontalSplit}>
            <input type="range" aria-label="Output panel height" min="180" max="420" value={outputHeight}
              onChange={(event) => setOutputHeight(event.target.valueAsNumber)} />
          </div>
          <header className={styles.consoleHeader}>
            <nav aria-label="Run result views">
              {consoleTabs.map((name) => (
                <button key={name} type="button" aria-pressed={consoleTab === name}
                  onClick={() => setConsoleTab(name)}
                >{name}{name === "Problems" && diagnosticCount > 0 ? ` (${diagnosticCount})` : ""}</button>
              ))}
            </nav>
            <span role="status" className={styles.outcome}>
              {sample ? `${actions[sample.action]} starter · ${resultLabel(sample.status)}` : liveRun ? `${actions[liveRun.action]} · ${liveRun.status === "terminal" ? resultLabel(liveRun.reason ?? "failed") : resultLabel(liveRun.status)}` : "No recording open"}
            </span>
          </header>
          <div className={styles.consoleBody}>
            {sample && <p className={styles.recordingNotice} role="note">
              <strong>Recorded starter result — not a check of your code.</strong>{" "}
              {changed ? "You have edited this workspace; this result will not change when you fix the code. " : "This result was captured before any edits. "}
              Browser execution is not available yet. Run <code>cargo check</code> or <code>cargo test</code> locally to verify changes.
            </p>}
            {!sample && liveRun ? <div>
              <p>Saved revision <code>{liveRun.revisionId}</code>{execution && execution.revisionId !== liveRun.revisionId ? " · an older revision" : ""}.</p>
              {liveRun.error && <p role="alert">{liveRun.error} <button type="button" className={styles.utility} onClick={() => setLiveRun((old) => old ? { ...old, status: "pending", error: "" } : old)}>Retry results</button></p>}
              {liveRun.diagnostics.length > 0 && <ul className={styles.problems}>{liveRun.diagnostics.map((diagnostic, index) => <li key={index}><button type="button" onClick={() => openDiagnostic(diagnostic, true)}><span className={styles.diagnosticCode}>{diagnostic.code ?? diagnostic.severity}</span><span>{diagnostic.message}</span><code>{diagnostic.path}:{diagnostic.line}:{diagnostic.column}</code></button></li>)}</ul>}
              {liveRun.output && <><h3 className={styles.outputHeading}>Run output</h3><pre className={styles.output} tabIndex={0}>{liveRun.output}</pre></>}
              {liveRun.status !== "terminal" && !liveRun.error && <p role="status">Waiting for run results…</p>}
              {liveRun.status === "terminal" && !liveRun.output && !liveRun.diagnostics.length && <p>No output was returned.</p>}
            </div> : !sample ? <div className={styles.empty}>
              <strong>{hasRecordings ? "Inspect the starter’s behavior." : "No recorded results."}</strong>
              <p>{preview.sample ? `Choose ${actions[preview.sample.action]} starter to open the recorded Cargo output.` : "Browser execution is not available for this challenge yet."}</p>
            </div> : consoleTab === "Problems" ? (
              sample.diagnostics.length ? <>
                <ul className={styles.problems}>
                  {sample.diagnostics.map((diagnostic, index) => (
                    <li key={index}>
                      <button type="button" onClick={() => openDiagnostic(diagnostic)}>
                        <span className={styles.diagnosticCode}>{diagnostic.code ?? "Diagnostic"}</span>
                        <span>{diagnostic.message}</span>
                        <code>{diagnostic.path}:{diagnostic.line}:{diagnostic.column}</code>
                      </button>
                    </li>
                  ))}
                </ul>
                {sample.output && <>
                  <h3 className={styles.outputHeading}>Recorded compiler output</h3>
                  <pre className={styles.output} tabIndex={0}>{sample.output}</pre>
                </>}
              </> : <p>No compiler diagnostics in this recording.</p>
            ) : consoleTab === "Tests" ? (
              sample.tests.length ? <>
                <ul className={styles.tests}>
                  {sample.tests.map((test, index) => (
                    <li key={index}><code>{test.name}</code><span data-result={test.status}>{resultLabel(test.status)}</span></li>
                  ))}
                </ul>
                {sample.status === "test_failure" && sample.output && <>
                  <h3 className={styles.outputHeading}>Recorded failure details</h3>
                  <pre className={styles.output} tabIndex={0}>{sample.output.slice(Math.max(0, sample.output.indexOf("\nfailures:\n")))}</pre>
                </>}
              </> : <p>No test case results in this recording.</p>
            ) : <pre className={styles.output} tabIndex={0}>{sample.output || "Cargo did not produce output."}</pre>}
          </div>
        </section>
      </div>
    </main>
  );
}
