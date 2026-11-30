//! Durable, fenced job operations. This module does not start a worker or admit jobs.

use postgres::Client;
use serde_json::Value;

use crate::{Action, Result, RunnerError};

#[derive(Debug)]
pub struct Enqueued {
    pub run_id: String,
    pub created: bool,
}

#[derive(Clone, Debug)]
pub struct Lease {
    pub run_id: String,
    pub token: String,
    pub workspace_id: String,
    pub revision_id: String,
    pub challenge_id: String,
    pub version: String,
    pub action: Action,
    pub files: Value,
    pub attempt: i32,
}

#[derive(Debug)]
pub struct Event {
    pub seq: i64,
    pub kind: String,
    pub payload: Value,
}

#[derive(Debug)]
pub struct JobState {
    pub status: String,
    pub terminal_reason: Option<String>,
    pub cancel_requested: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TerminalReason {
    Passed,
    Failed,
    InvalidRequest,
    CompilerError,
    TestFailure,
    RuntimeError,
    Cancelled,
    TimedOut,
    OutputLimit,
    MemoryLimit,
    InfrastructureFailure,
}

impl TerminalReason {
    fn as_str(self) -> &'static str {
        match self {
            Self::Passed => "passed",
            Self::Failed => "failed",
            Self::InvalidRequest => "invalid_request",
            Self::CompilerError => "compiler_error",
            Self::TestFailure => "test_failure",
            Self::RuntimeError => "runtime_error",
            Self::Cancelled => "cancelled",
            Self::TimedOut => "timed_out",
            Self::OutputLimit => "output_limit",
            Self::MemoryLimit => "memory_limit",
            Self::InfrastructureFailure => "infrastructure_failure",
        }
    }
}

fn action_name(action: Action) -> &'static str {
    match action {
        Action::Check => "check",
        Action::Run => "run",
        Action::Test => "test",
    }
}

fn db_error(error: postgres::Error) -> RunnerError {
    RunnerError::new(format!("job database operation failed: {error}"))
}

/// The caller must authenticate `owner` before using this trusted-only operation.
pub fn enqueue(
    db: &mut Client,
    owner: &str,
    key: &str,
    workspace: &str,
    revision: &str,
    action: Action,
) -> Result<Enqueued> {
    let row = db.query_one(
        "SELECT run_id::text, created FROM rustforge_private.job_enqueue($1::text::uuid,$2,$3::text::uuid,$4::text::uuid,$5)",
        &[&owner, &key, &workspace, &revision, &action_name(action)],
    ).map_err(db_error)?;
    Ok(Enqueued {
        run_id: row.get(0),
        created: row.get(1),
    })
}

/// Claims one queued job. Expired leases are quarantined for operator reconciliation.
pub fn claim_run(db: &mut Client, lease_seconds: i32) -> Result<Option<Lease>> {
    let row = db.query_opt(
        "SELECT run_id::text, lease_token::text, workspace_id::text, revision_id::text, challenge_id, version, action, files::text, attempt FROM rustforge_private.job_claim($1)",
        &[&lease_seconds],
    ).map_err(db_error)?;
    decode_lease(row)
}

pub(crate) fn staging_claim(
    db: &mut Client,
    host: &crate::sandbox::StagingHost<'_>,
    image: &str,
    lease_seconds: i32,
) -> Result<Option<Lease>> {
    let row = db.query_opt(
        "SELECT run_id::text, lease_token::text, workspace_id::text, revision_id::text, challenge_id, version, action, files::text, attempt FROM rustforge_private.job_staging_claim($1,$2,$3,$4,$5)",
        &[&host.machine_id, &host.scratch_path, &host.scratch_inode, &image, &lease_seconds],
    ).map_err(db_error)?;
    decode_lease(row)
}

fn decode_lease(row: Option<postgres::Row>) -> Result<Option<Lease>> {
    row.map(|row| {
        let action: String = row.get(6);
        let action = match action.as_str() {
            "check" => Action::Check,
            "run" => Action::Run,
            "test" => Action::Test,
            _ => return Err(RunnerError::new("invalid job action")),
        };
        let files: String = row.get(7);
        Ok(Lease {
            run_id: row.get(0),
            token: row.get(1),
            workspace_id: row.get(2),
            revision_id: row.get(3),
            challenge_id: row.get(4),
            version: row.get(5),
            action,
            files: serde_json::from_str(&files)?,
            attempt: row.get(8),
        })
    })
    .transpose()
}

pub fn start_run(db: &mut Client, lease: &Lease) -> Result<bool> {
    let row = db
        .query_one(
            "SELECT rustforge_private.job_start($1::text::uuid,$2::text::uuid)",
            &[&lease.run_id, &lease.token],
        )
        .map_err(db_error)?;
    Ok(row.get(0))
}

/// `None` means the lease is lost; `Some(true)` means cancellation was requested.
pub fn renew_lease(db: &mut Client, lease: &Lease, seconds: i32) -> Result<Option<bool>> {
    let row = db
        .query_one(
            "SELECT rustforge_private.job_renew($1::text::uuid,$2::text::uuid,$3)",
            &[&lease.run_id, &lease.token, &seconds],
        )
        .map_err(db_error)?;
    Ok(row.get(0))
}

/// Returns false when fenced, cancelled, or the per-run output budget is exhausted.
pub fn append_output(db: &mut Client, lease: &Lease, kind: &str, text: &str) -> Result<bool> {
    let row = db
        .query_one(
            "SELECT rustforge_private.job_append($1::text::uuid,$2::text::uuid,$3,$4)",
            &[&lease.run_id, &lease.token, &kind, &text],
        )
        .map_err(db_error)?;
    Ok(row.get(0))
}

pub fn finalize_run(db: &mut Client, lease: &Lease, reason: TerminalReason) -> Result<bool> {
    let row = db
        .query_one(
            "SELECT rustforge_private.job_finalize($1::text::uuid,$2::text::uuid,$3)",
            &[&lease.run_id, &lease.token, &reason.as_str()],
        )
        .map_err(db_error)?;
    Ok(row.get(0))
}

/// The caller must authenticate `owner`; false means no owned run exists.
pub fn request_cancel(db: &mut Client, owner: &str, run: &str) -> Result<bool> {
    let row = db
        .query_one(
            "SELECT rustforge_private.job_cancel($1::text::uuid,$2::text::uuid)",
            &[&owner, &run],
        )
        .map_err(db_error)?;
    Ok(row.get(0))
}

/// Returns at most 100 events after the exclusive cursor.
pub fn events(db: &mut Client, owner: &str, run: &str, after: i64) -> Result<Vec<Event>> {
    let rows = db.query(
        "SELECT seq,kind,payload::text FROM rustforge_private.job_events($1::text::uuid,$2::text::uuid,$3)",
        &[&owner, &run, &after],
    ).map_err(db_error)?;
    rows.into_iter()
        .map(|row| {
            let payload: String = row.get(2);
            Ok(Event {
                seq: row.get(0),
                kind: row.get(1),
                payload: serde_json::from_str(&payload)?,
            })
        })
        .collect()
}

pub fn state(db: &mut Client, owner: &str, run: &str) -> Result<Option<JobState>> {
    let row = db.query_opt(
        "SELECT status,terminal_reason,cancel_requested FROM rustforge_private.job_get($1::text::uuid,$2::text::uuid)",
        &[&owner, &run],
    ).map_err(db_error)?;
    Ok(row.map(|row| JobState {
        status: row.get(0),
        terminal_reason: row.get(1),
        cancel_requested: row.get(2),
    }))
}
