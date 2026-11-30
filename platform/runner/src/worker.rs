//! Private, single-concurrency worker. Any uncertain execution is quarantined.

use std::{
    collections::BTreeMap,
    fs,
    path::Path,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
    time::{Duration, Instant},
};

use native_tls::{Certificate, TlsConnector};
use postgres::{
    Client, Config, NoTls,
    config::{Host, SslMode},
};
use postgres_native_tls::MakeTlsConnector;

use crate::{
    Edit, Result, RunRequest, RunResult, RunStatus, RunnerError, bundle,
    jobs::{self, Lease, TerminalReason},
    sandbox::{self, RunnerConfig},
};

const LEASE_SECONDS: i32 = 30;
const HEARTBEAT_INTERVAL: Duration = Duration::from_secs(2);
const HEARTBEAT_DEADLINE: Duration = Duration::from_secs(8);

#[derive(Clone)]
struct DatabaseConfig {
    config: Config,
    tls: Option<MakeTlsConnector>,
}

fn connect(config: &DatabaseConfig) -> Result<Client> {
    match &config.tls {
        Some(tls) => config.config.connect(tls.clone()),
        None => config.config.connect(NoTls),
    }
    .map_err(|e| RunnerError::new(format!("worker database unavailable: {e}")))
}

pub fn run(_config: RunnerConfig, _database_url: &str) -> Result<()> {
    Err(RunnerError::new(
        "execution disabled: use the dedicated staging worker",
    ))
}

pub fn start_staging(config: RunnerConfig, database_url: &str) -> Result<()> {
    let host = sandbox::StagingHost::acquire(&config)?;
    let ca = std::env::var_os("RUSTFORGE_DATABASE_CA_CERT");
    let db_config = database_config(database_url, ca.as_deref().map(Path::new))?;
    let mut db = connect(&db_config)?;
    loop {
        host.verify_clean()?;
        let Some(lease) = jobs::staging_claim(&mut db, &host, &config.image, LEASE_SECONDS)? else {
            thread::sleep(Duration::from_secs(1));
            continue;
        };
        let request = match preflight_lease(&lease) {
            Ok(request) => request,
            Err(_) => {
                if !jobs::finalize_run(&mut db, &lease, TerminalReason::InvalidRequest)? {
                    return Err(RunnerError::new(
                        "could not finalize invalid unstarted lease",
                    ));
                }
                continue;
            }
        };
        if !jobs::start_run(&mut db, &lease)? {
            // This may be cancellation or a lost lease; no sandbox has been started.
            if !jobs::finalize_run(&mut db, &lease, TerminalReason::Cancelled)? {
                return Err(RunnerError::new("could not finalize unstarted lease"));
            }
            continue;
        }
        execute_claim(&mut db, &db_config, &host, lease, request)?;
    }
}

fn database_config(database_url: &str, ca_file: Option<&Path>) -> Result<DatabaseConfig> {
    let mut db_config: Config = database_url
        .parse()
        .map_err(|e| RunnerError::new(format!("invalid database configuration: {e}")))?;
    if !db_config.get_hostaddrs().is_empty() || db_config.get_hosts().len() != 1 {
        return Err(RunnerError::new(
            "worker database must use one explicit host without hostaddr",
        ));
    }
    let tls = match &db_config.get_hosts()[0] {
        Host::Unix(_) => {
            if ca_file.is_some() {
                return Err(RunnerError::new(
                    "a database CA cannot be used with a Unix socket",
                ));
            }
            None
        }
        Host::Tcp(host) => {
            if host.is_empty() || db_config.get_ssl_mode() != SslMode::Require {
                return Err(RunnerError::new(
                    "TCP database connections require sslmode=require",
                ));
            }
            let mut builder = TlsConnector::builder();
            if let Some(path) = ca_file {
                let pem = fs::read(path).map_err(|e| {
                    RunnerError::new(format!("cannot read database CA certificate: {e}"))
                })?;
                let cert = Certificate::from_pem(&pem).map_err(|e| {
                    RunnerError::new(format!("invalid database CA certificate: {e}"))
                })?;
                builder.add_root_certificate(cert);
            }
            let connector = builder
                .build()
                .map_err(|e| RunnerError::new(format!("cannot configure database TLS: {e}")))?;
            Some(MakeTlsConnector::new(connector))
        }
    };
    db_config.connect_timeout(Duration::from_secs(3));
    db_config.options("-c statement_timeout=3000 -c lock_timeout=2000");
    Ok(DatabaseConfig {
        config: db_config,
        tls,
    })
}

fn request_from_lease(lease: &Lease) -> Result<RunRequest> {
    let files: BTreeMap<String, String> = serde_json::from_value(lease.files.clone())
        .map_err(|_| RunnerError::new("invalid immutable revision files"))?;
    Ok(RunRequest {
        challenge_id: lease.challenge_id.clone(),
        version: lease.version.clone(),
        action: lease.action,
        edits: files
            .into_iter()
            .map(|(path, content)| Edit { path, content })
            .collect(),
    })
}

fn preflight_lease(lease: &Lease) -> Result<RunRequest> {
    let request = request_from_lease(lease)?;
    bundle::validate_request(&request)?;
    Ok(request)
}

fn execute_claim(
    db: &mut Client,
    db_config: &DatabaseConfig,
    host: &sandbox::StagingHost<'_>,
    lease: Lease,
    request: RunRequest,
) -> Result<()> {
    let cancel = Arc::new(AtomicBool::new(false));
    let done = Arc::new(AtomicBool::new(false));
    let (beats_tx, beats_rx) = mpsc::channel();
    let beat_lease = lease.clone();
    let beat_config = db_config.clone();
    let beat_done = Arc::clone(&done);
    thread::spawn(move || {
        let mut connection = match connect(&beat_config) {
            Ok(db) => db,
            Err(_) => {
                let _ = beats_tx.send(None);
                return;
            }
        };
        while !beat_done.load(Ordering::SeqCst) {
            let beat = jobs::renew_lease(&mut connection, &beat_lease, LEASE_SECONDS)
                .ok()
                .flatten();
            if beats_tx.send(beat).is_err() || beat.is_none() {
                break;
            }
            thread::sleep(HEARTBEAT_INTERVAL);
        }
    });

    let result = thread::scope(|scope| {
        let (result_tx, result_rx) = mpsc::channel();
        let job_cancel = Arc::clone(&cancel);
        let token = &lease.token;
        scope.spawn(move || {
            let _ = result_tx.send(host.execute_job(request, token, &job_cancel));
        });
        let outcome = monitor(&beats_rx, &result_rx, &cancel, HEARTBEAT_DEADLINE);
        done.store(true, Ordering::SeqCst);
        outcome
    })?;
    for (kind, text) in [
        ("stdout", result.stdout.as_str()),
        ("stderr", result.stderr.as_str()),
    ] {
        let text = text.replace('\0', "?");
        for chunk in text_chunks(&text, 8192) {
            if !jobs::append_output(db, &lease, kind, chunk)? {
                if jobs::renew_lease(db, &lease, LEASE_SECONDS)? == Some(true)
                    && jobs::finalize_run(db, &lease, TerminalReason::Cancelled)?
                {
                    return Ok(());
                }
                return Err(RunnerError::new(
                    "output was fenced or rejected; run quarantined",
                ));
            }
        }
    }
    let reason = terminal_reason(&result.status);
    if !jobs::finalize_run(db, &lease, reason)? {
        return Err(RunnerError::new("result was fenced; run quarantined"));
    }
    Ok(())
}

fn terminal_reason(status: &RunStatus) -> TerminalReason {
    match status {
        RunStatus::Passed => TerminalReason::Passed,
        RunStatus::Failed => TerminalReason::Failed,
        RunStatus::TimedOut => TerminalReason::TimedOut,
        RunStatus::OutputLimit => TerminalReason::OutputLimit,
        RunStatus::MemoryLimit => TerminalReason::MemoryLimit,
        RunStatus::Cancelled => TerminalReason::Cancelled,
    }
}

fn monitor(
    beats: &mpsc::Receiver<Option<bool>>,
    result: &mpsc::Receiver<Result<RunResult>>,
    cancel: &AtomicBool,
    deadline: Duration,
) -> Result<RunResult> {
    let mut last_beat = Instant::now();
    let mut lost = false;
    loop {
        while let Ok(beat) = beats.try_recv() {
            match beat {
                Some(false) => last_beat = Instant::now(),
                Some(true) => {
                    last_beat = Instant::now();
                    cancel.store(true, Ordering::SeqCst);
                }
                None => {
                    lost = true;
                    cancel.store(true, Ordering::SeqCst);
                }
            }
        }
        if last_beat.elapsed() >= deadline {
            lost = true;
            cancel.store(true, Ordering::SeqCst);
        }
        match result.recv_timeout(Duration::from_millis(50)) {
            Ok(outcome) => {
                if lost {
                    return Err(RunnerError::new("lease heartbeat lost; run quarantined"));
                }
                return outcome;
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                return Err(RunnerError::new(
                    "executor stopped unexpectedly; run quarantined",
                ));
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {}
        }
    }
}

fn text_chunks(text: &str, max: usize) -> impl Iterator<Item = &str> {
    let mut remaining = text;
    std::iter::from_fn(move || {
        if remaining.is_empty() {
            return None;
        }
        let mut end = remaining.len().min(max);
        while !remaining.is_char_boundary(end) {
            end -= 1;
        }
        let (chunk, rest) = remaining.split_at(end);
        remaining = rest;
        Some(chunk)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Action;
    use serde_json::json;

    #[test]
    fn database_connections_require_explicit_host_and_tls() {
        assert!(database_config("host=/run/postgresql user=worker", None).is_ok());
        assert!(database_config("host=localhost user=worker", None).is_err());
        assert!(database_config("host=localhost user=worker sslmode=require", None).is_ok());
        assert!(database_config("host=localhost user=worker sslmode=disable", None).is_err());
        assert!(
            database_config("host=/run/postgresql hostaddr=127.0.0.1 user=worker", None).is_err()
        );
        assert!(database_config("user=worker", None).is_err());
        assert!(database_config("host=first,second user=worker sslmode=require", None).is_err());
        assert!(
            database_config(
                "host=/run/postgresql user=worker",
                Some(Path::new("/nonexistent"))
            )
            .is_err()
        );
        assert!(
            database_config(
                "host=localhost user=worker sslmode=require",
                Some(Path::new("/nonexistent"))
            )
            .is_err()
        );
    }

    #[test]
    #[ignore = "requires a disposable PostgreSQL TLS server and test CA"]
    fn remote_database_verifies_certificate_and_hostname() {
        let port = std::env::var("RUSTFORGE_TEST_TLS_PORT").unwrap();
        let ca = std::env::var("RUSTFORGE_TEST_TLS_CA").unwrap();
        let url =
            format!("host=localhost port={port} user=worker_tls dbname=postgres sslmode=require");
        let mut db = connect(&database_config(&url, Some(Path::new(&ca))).unwrap()).unwrap();
        let ssl: bool = db
            .query_one(
                "SELECT ssl FROM pg_stat_ssl WHERE pid = pg_backend_pid()",
                &[],
            )
            .unwrap()
            .get(0);
        assert!(ssl);
        assert!(connect(&database_config(&url, None).unwrap()).is_err());
        let wrong_host =
            format!("host=127.0.0.1 port={port} user=worker_tls dbname=postgres sslmode=require");
        assert!(connect(&database_config(&wrong_host, Some(Path::new(&ca))).unwrap()).is_err());
    }

    #[test]
    fn worker_is_disabled_before_connect_or_claim() {
        let config = RunnerConfig {
            bundle_root: "/nonexistent".into(),
            scratch_root: "/nonexistent".into(),
            image: String::new(),
        };
        assert!(
            run(config, "invalid")
                .unwrap_err()
                .to_string()
                .contains("execution disabled")
        );
    }

    #[test]
    fn only_pinned_versions_and_valid_revision_edits_pass_preflight() {
        let mut lease = Lease {
            run_id: "run".into(),
            token: "token".into(),
            workspace_id: "workspace".into(),
            revision_id: "revision".into(),
            challenge_id: "beginner/01-calculator".into(),
            version: "c58551bcf22e494ca08f8627136fe3dfab80d55f3e6ea83f4dbaaf3217bd89b3".into(),
            action: Action::Test,
            files: json!({"src/lib.rs": "snapshot"}),
            attempt: 1,
        };
        assert!(preflight_lease(&lease).is_ok());
        lease.version.push('0');
        assert!(preflight_lease(&lease).is_err());
        lease.version.pop();
        lease.challenge_id = "other/challenge".into();
        assert!(preflight_lease(&lease).is_err());
        lease.challenge_id = "beginner/01-calculator".into();
        lease.files = json!({"Cargo.toml": "malicious"});
        assert!(preflight_lease(&lease).is_err());
        lease.files = json!({"src/lib.rs": 123});
        assert!(preflight_lease(&lease).is_err());
    }

    #[test]
    fn cargo_failure_is_generic_for_all_actions() {
        for action in [Action::Check, Action::Run, Action::Test] {
            let run = RunResult {
                action,
                status: RunStatus::Failed,
                ..result()
            };
            assert_eq!(terminal_reason(&run.status), TerminalReason::Failed);
        }
    }

    fn result() -> RunResult {
        RunResult {
            action: Action::Check,
            status: RunStatus::Passed,
            exit_code: Some(0),
            stdout: String::new(),
            stderr: String::new(),
        }
    }

    #[test]
    fn revision_is_a_string_map_not_a_mutable_workspace() {
        let mut lease = Lease {
            run_id: "run".into(),
            token: "token".into(),
            workspace_id: "workspace".into(),
            revision_id: "revision".into(),
            challenge_id: "challenge".into(),
            version: "version".into(),
            action: Action::Check,
            files: json!({"src/lib.rs": "snapshot"}),
            attempt: 1,
        };
        assert_eq!(
            request_from_lease(&lease).unwrap().edits[0].content,
            "snapshot"
        );
        lease.files = json!({"src/lib.rs": 42});
        assert!(request_from_lease(&lease).is_err());
    }

    #[test]
    fn cancellation_and_lost_heartbeat_stop_fake_executor() {
        for beat in [Some(true), None] {
            let (beat_tx, beat_rx) = mpsc::channel();
            let (result_tx, result_rx) = mpsc::channel();
            let cancel = Arc::new(AtomicBool::new(false));
            let executor_cancel = Arc::clone(&cancel);
            let executor = thread::spawn(move || {
                while !executor_cancel.load(Ordering::SeqCst) {
                    thread::sleep(Duration::from_millis(1));
                }
                result_tx.send(Ok(result())).unwrap();
            });
            beat_tx.send(beat).unwrap();
            let outcome = monitor(&beat_rx, &result_rx, &cancel, Duration::from_secs(2));
            executor.join().unwrap();
            assert!(cancel.load(Ordering::SeqCst));
            assert_eq!(outcome.is_err(), beat.is_none());
        }
    }

    #[test]
    fn stalled_heartbeat_quarantines_even_if_executor_cleans_up() {
        let (_beat_tx, beat_rx) = mpsc::channel();
        let (result_tx, result_rx) = mpsc::channel();
        let cancel = Arc::new(AtomicBool::new(false));
        let executor_cancel = Arc::clone(&cancel);
        let executor = thread::spawn(move || {
            while !executor_cancel.load(Ordering::SeqCst) {
                thread::sleep(Duration::from_millis(1));
            }
            result_tx.send(Ok(result())).unwrap();
        });
        assert!(monitor(&beat_rx, &result_rx, &cancel, Duration::from_millis(10)).is_err());
        executor.join().unwrap();
    }

    #[test]
    fn output_chunks_preserve_unicode_and_budget() {
        let text = "é".repeat(9000);
        let chunks: Vec<_> = text_chunks(&text, 8192).collect();
        assert!(chunks.iter().all(|chunk| chunk.len() <= 8192));
        assert_eq!(chunks.concat(), text);
    }
}
