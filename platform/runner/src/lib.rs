#![forbid(unsafe_code)]

mod bundle;
pub mod host_lock;
pub mod jobs;
mod process;
mod sandbox;
pub mod worker;

use std::{error::Error, fmt};

use serde::{Deserialize, Serialize};

pub use sandbox::{RunnerConfig, check_host, check_runtime, execute_run, recover_host};

pub const MAX_EDIT_BYTES: usize = 256 * 1024;
pub const MAX_REQUEST_BYTES: usize = 2 * 1024 * 1024;

pub type Result<T> = std::result::Result<T, RunnerError>;

#[derive(Debug)]
pub struct RunnerError(String);

impl RunnerError {
    pub(crate) fn new(message: impl Into<String>) -> Self {
        Self(message.into())
    }
}

impl fmt::Display for RunnerError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl Error for RunnerError {}

impl From<std::io::Error> for RunnerError {
    fn from(error: std::io::Error) -> Self {
        Self(error.to_string())
    }
}

impl From<serde_json::Error> for RunnerError {
    fn from(error: serde_json::Error) -> Self {
        Self(error.to_string())
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Action {
    Check,
    Run,
    Test,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct RunRequest {
    pub challenge_id: String,
    pub version: String,
    pub action: Action,
    #[serde(default)]
    pub edits: Vec<Edit>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Edit {
    pub path: String,
    pub content: String,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum RunStatus {
    Passed,
    Failed,
    TimedOut,
    OutputLimit,
    MemoryLimit,
    Cancelled,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RunResult {
    pub action: Action,
    pub status: RunStatus,
    pub exit_code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
}
