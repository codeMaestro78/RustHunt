use std::{
    sync::{Arc, Barrier},
    thread,
    time::Duration,
};

use postgres::{Client, NoTls};
use rustforge_web_runner::{
    Action,
    jobs::{self, TerminalReason},
};

const OWNER: &str = "11111111-1111-4111-8111-111111111111";
const OTHER: &str = "22222222-2222-4222-8222-222222222222";
const WORKSPACE: &str = "33333333-3333-4333-8333-333333333333";
const REVISION: &str = "44444444-4444-4444-8444-444444444444";
const OTHER_WORKSPACE: &str = "55555555-5555-4555-8555-555555555555";
const OTHER_REVISION: &str = "66666666-6666-4666-8666-666666666666";

fn connect(url: &str) -> Client {
    Client::connect(url, NoTls).unwrap()
}

fn replace_once(source: String, from: &str, to: &str) -> String {
    assert_eq!(source.matches(from).count(), 1);
    source.replacen(from, to, 1)
}

fn legacy_migration() -> String {
    let mut sql = include_str!("../../db/migrations/003_runs.sql").to_owned();
    sql = replace_once(
        sql,
        "WHERE status = 'queued' AND runs.attempt = 0",
        "WHERE status = 'queued' OR (status IN ('leased', 'running') AND lease_expires_at <= clock_timestamp())",
    );
    sql = replace_once(
        sql,
        "IF r.status = 'queued' AND r.attempt = 0 THEN",
        "IF r.status = 'queued' THEN",
    );
    sql = sql.replace("'passed', 'failed', 'invalid_request',", "'passed',");
    sql = replace_once(
        sql,
        "('cancelled', 'invalid_request', 'infrastructure_failure')",
        "('cancelled', 'infrastructure_failure')",
    );
    replace_once(
        sql,
        "  UPDATE runs SET status = 'terminal', terminal_reason = reason,\n    lease_token = NULL, lease_expires_at = NULL WHERE id = p_run;\n  PERFORM _job_event(p_run, 'finished', jsonb_build_object('reason', reason));",
        "  IF reason = 'infrastructure_failure' AND r.attempt < 2 THEN\n    UPDATE runs SET status = 'queued', lease_token = NULL, lease_expires_at = NULL WHERE id = p_run;\n    PERFORM _job_event(p_run, 'retrying', '{}'::jsonb);\n  ELSE\n    UPDATE runs SET status = 'terminal', terminal_reason = reason,\n      lease_token = NULL, lease_expires_at = NULL WHERE id = p_run;\n    PERFORM _job_event(p_run, 'finished', jsonb_build_object('reason', reason));\n  END IF;",
    )
}

fn test_legacy_upgrade(db: &mut Client) {
    db.batch_execute(include_str!("../../db/migrations/001_workspaces.sql"))
        .unwrap();
    db.batch_execute(&legacy_migration()).unwrap();
    db.batch_execute(&format!(r#"
        BEGIN;
        INSERT INTO rustforge_private.challenge_versions (challenge_id,version,editable_paths,protected_paths)
          VALUES ('challenge',repeat('a',64),'[]','[]');
        INSERT INTO rustforge_private.workspaces (id,owner_id,challenge_id,version,head)
          VALUES ('{WORKSPACE}','{OWNER}','challenge',repeat('a',64),'{REVISION}');
        INSERT INTO rustforge_private.revisions (id,workspace_id,files)
          VALUES ('{REVISION}','{WORKSPACE}','{{}}');
        COMMIT;
        CREATE ROLE rustforge_upgrade_test_worker NOLOGIN;
        GRANT EXECUTE ON FUNCTION rustforge_private.job_claim(integer),
          rustforge_private.job_finalize(uuid,uuid,text),
          rustforge_private.job_cancel(uuid,uuid) TO rustforge_upgrade_test_worker;
    "#)).unwrap();

    let retry = jobs::enqueue(db, OWNER, "old-retry", WORKSPACE, REVISION, Action::Test).unwrap();
    let old = jobs::claim_run(db, 90).unwrap().unwrap();
    assert_eq!(old.run_id, retry.run_id);
    assert!(jobs::finalize_run(db, &old, TerminalReason::InfrastructureFailure).unwrap());
    assert_eq!(
        jobs::state(db, OWNER, &retry.run_id)
            .unwrap()
            .unwrap()
            .status,
        "queued"
    );
    let active = jobs::enqueue(db, OWNER, "old-active", WORKSPACE, REVISION, Action::Test).unwrap();
    db.execute("UPDATE rustforge_private.runs SET status='running', attempt=1, lease_token=gen_random_uuid(), lease_expires_at=clock_timestamp()-interval '1 second' WHERE id=$1::text::uuid", &[&active.run_id]).unwrap();
    let leased = jobs::enqueue(db, OWNER, "old-leased", WORKSPACE, REVISION, Action::Test).unwrap();
    db.execute("UPDATE rustforge_private.runs SET status='leased', attempt=1, lease_token=gen_random_uuid(), lease_expires_at=clock_timestamp()+interval '10 minutes' WHERE id=$1::text::uuid", &[&leased.run_id]).unwrap();
    let terminal =
        jobs::enqueue(db, OWNER, "old-terminal", WORKSPACE, REVISION, Action::Test).unwrap();
    db.batch_execute("ALTER TABLE rustforge_private.runs DROP CONSTRAINT runs_terminal_reason_check; ALTER TABLE rustforge_private.runs ADD CONSTRAINT runs_terminal_reason_check CHECK (terminal_reason IS NULL OR terminal_reason IN ('passed', 'custom_legacy'));").unwrap();
    db.execute("UPDATE rustforge_private.runs SET status='terminal', terminal_reason='custom_legacy' WHERE id=$1::text::uuid", &[&terminal.run_id]).unwrap();
    let old_claim: String = db
        .query_one(
            "SELECT pg_get_functiondef('rustforge_private.job_claim(integer)'::regprocedure)",
            &[],
        )
        .unwrap()
        .get(0);
    assert!(
        db.batch_execute(include_str!("../../db/migrations/004_runs_fail_closed.sql"))
            .is_err()
    );
    db.batch_execute("ROLLBACK").unwrap();
    let claim_after_rollback: String = db
        .query_one(
            "SELECT pg_get_functiondef('rustforge_private.job_claim(integer)'::regprocedure)",
            &[],
        )
        .unwrap()
        .get(0);
    assert_eq!(old_claim, claim_after_rollback);
    assert_eq!(
        jobs::state(db, OWNER, &terminal.run_id)
            .unwrap()
            .unwrap()
            .terminal_reason
            .as_deref(),
        Some("custom_legacy")
    );
    db.execute(
        "UPDATE rustforge_private.runs SET terminal_reason='passed' WHERE id=$1::text::uuid",
        &[&terminal.run_id],
    )
    .unwrap();
    let queued = jobs::enqueue(db, OWNER, "never-run", WORKSPACE, REVISION, Action::Test).unwrap();
    let before: String = db.query_one(
        "SELECT jsonb_build_object('runs', (SELECT jsonb_agg(to_jsonb(r) ORDER BY id) FROM rustforge_private.runs r), 'events', (SELECT jsonb_agg(to_jsonb(e) ORDER BY run_id,seq) FROM rustforge_private.run_events e))::text", &[]
    ).unwrap().get(0);
    let acl_before: String = db.query_one(
        "SELECT string_agg(proacl::text, ',' ORDER BY proname) FROM pg_proc WHERE oid IN ('rustforge_private.job_claim(integer)'::regprocedure,'rustforge_private.job_finalize(uuid,uuid,text)'::regprocedure,'rustforge_private.job_cancel(uuid,uuid)'::regprocedure)", &[]
    ).unwrap().get(0);
    db.batch_execute(include_str!("../../db/migrations/004_runs_fail_closed.sql"))
        .unwrap();
    let after: String = db.query_one(
        "SELECT jsonb_build_object('runs', (SELECT jsonb_agg(to_jsonb(r) ORDER BY id) FROM rustforge_private.runs r), 'events', (SELECT jsonb_agg(to_jsonb(e) ORDER BY run_id,seq) FROM rustforge_private.run_events e))::text", &[]
    ).unwrap().get(0);
    assert_eq!(
        before, after,
        "upgrade must not alter runs, leases, or events"
    );
    let acl_after: String = db.query_one(
        "SELECT string_agg(proacl::text, ',' ORDER BY proname) FROM pg_proc WHERE oid IN ('rustforge_private.job_claim(integer)'::regprocedure,'rustforge_private.job_finalize(uuid,uuid,text)'::regprocedure,'rustforge_private.job_cancel(uuid,uuid)'::regprocedure)", &[]
    ).unwrap().get(0);
    assert_eq!(acl_before, acl_after);
    assert!(jobs::request_cancel(db, OWNER, &retry.run_id).unwrap());
    let state = jobs::state(db, OWNER, &retry.run_id).unwrap().unwrap();
    assert_eq!(state.status, "queued");
    assert!(state.cancel_requested);
    let claimed = jobs::claim_run(db, 90).unwrap().unwrap();
    assert_eq!(claimed.run_id, queued.run_id);
    assert!(jobs::finalize_run(db, &claimed, TerminalReason::InfrastructureFailure).unwrap());
    assert!(jobs::claim_run(db, 90).unwrap().is_none());
    assert_eq!(
        jobs::state(db, OWNER, &active.run_id)
            .unwrap()
            .unwrap()
            .status,
        "running"
    );
    assert_eq!(
        jobs::state(db, OWNER, &leased.run_id)
            .unwrap()
            .unwrap()
            .status,
        "leased"
    );
    assert_eq!(
        jobs::state(db, OWNER, &queued.run_id)
            .unwrap()
            .unwrap()
            .terminal_reason
            .as_deref(),
        Some("infrastructure_failure")
    );
    // This schema and role were created by this test in an explicitly disposable cluster.
    db.batch_execute(
        "DROP SCHEMA rustforge_private CASCADE; DROP ROLE rustforge_upgrade_test_worker;",
    )
    .unwrap();
}

// Only run against a fresh, disposable local PostgreSQL cluster.
#[test]
#[ignore = "requires RUSTFORGE_TEST_DATABASE_URL for a fresh disposable PostgreSQL cluster"]
fn durable_jobs_and_fencing() {
    let url = std::env::var("RUSTFORGE_TEST_DATABASE_URL").unwrap();
    let mut db = connect(&url);
    let existing: Option<String> = db
        .query_one("SELECT to_regnamespace('rustforge_private')::text", &[])
        .unwrap()
        .get(0);
    assert!(existing.is_none(), "test database must be empty");
    test_legacy_upgrade(&mut db);
    db.batch_execute(include_str!("../../db/migrations/001_workspaces.sql"))
        .unwrap();
    db.batch_execute(include_str!("../../db/migrations/003_runs.sql"))
        .unwrap();
    let definition_before: String = db.query_one(
        "SELECT string_agg(pg_get_functiondef(oid), E'\\n' ORDER BY proname) FROM pg_proc WHERE oid IN ('rustforge_private.job_claim(integer)'::regprocedure,'rustforge_private.job_finalize(uuid,uuid,text)'::regprocedure,'rustforge_private.job_cancel(uuid,uuid)'::regprocedure)", &[]
    ).unwrap().get(0);
    db.batch_execute(include_str!("../../db/migrations/004_runs_fail_closed.sql"))
        .unwrap();
    let definition_after: String = db.query_one(
        "SELECT string_agg(pg_get_functiondef(oid), E'\\n' ORDER BY proname) FROM pg_proc WHERE oid IN ('rustforge_private.job_claim(integer)'::regprocedure,'rustforge_private.job_finalize(uuid,uuid,text)'::regprocedure,'rustforge_private.job_cancel(uuid,uuid)'::regprocedure)", &[]
    ).unwrap().get(0);
    assert_eq!(definition_before, definition_after);
    db.batch_execute(&format!(r#"
        BEGIN;
        INSERT INTO rustforge_private.challenge_versions (challenge_id,version,editable_paths,protected_paths)
          VALUES ('challenge',repeat('a',64),'[]','[]');
        INSERT INTO rustforge_private.workspaces (id,owner_id,challenge_id,version,head) VALUES
          ('{WORKSPACE}','{OWNER}','challenge',repeat('a',64),'{REVISION}'),
          ('{OTHER_WORKSPACE}','{OTHER}','challenge',repeat('a',64),'{OTHER_REVISION}');
        INSERT INTO rustforge_private.revisions (id,workspace_id,files) VALUES
          ('{REVISION}','{WORKSPACE}','{{"src/lib.rs":"draft"}}'),
          ('{OTHER_REVISION}','{OTHER_WORKSPACE}','{{}}');
        COMMIT;
    "#)).unwrap();

    let barrier = Arc::new(Barrier::new(2));
    let handles: Vec<_> = (0..2)
        .map(|_| {
            let url = url.clone();
            let barrier = barrier.clone();
            thread::spawn(move || {
                let mut db = connect(&url);
                barrier.wait();
                jobs::enqueue(
                    &mut db,
                    OWNER,
                    "same-key",
                    WORKSPACE,
                    REVISION,
                    Action::Test,
                )
                .unwrap()
            })
        })
        .collect();
    let results: Vec<_> = handles.into_iter().map(|h| h.join().unwrap()).collect();
    assert_eq!(results[0].run_id, results[1].run_id);
    assert_ne!(results[0].created, results[1].created);
    let first = &results[0].run_id;
    assert!(jobs::enqueue(&mut db, OWNER, "same-key", WORKSPACE, REVISION, Action::Run).is_err());
    assert!(jobs::enqueue(&mut db, OTHER, "other", WORKSPACE, REVISION, Action::Test).is_err());
    assert!(
        jobs::enqueue(
            &mut db,
            OWNER,
            "wrong-revision",
            WORKSPACE,
            OTHER_REVISION,
            Action::Test
        )
        .is_err()
    );
    assert!(jobs::state(&mut db, OTHER, first).unwrap().is_none());
    assert!(jobs::events(&mut db, OTHER, first, 0).unwrap().is_empty());

    let second = jobs::enqueue(&mut db, OWNER, "second", WORKSPACE, REVISION, Action::Run).unwrap();
    let mut locker = connect(&url);
    locker.batch_execute("BEGIN").unwrap();
    locker
        .query_one(
            "SELECT id FROM rustforge_private.runs WHERE id=$1::text::uuid FOR UPDATE",
            &[first],
        )
        .unwrap();
    let lease2 = jobs::claim_run(&mut db, 90).unwrap().unwrap();
    assert_eq!(lease2.run_id, second.run_id);
    locker.batch_execute("COMMIT").unwrap();
    let lease1 = jobs::claim_run(&mut db, 90).unwrap().unwrap();
    assert_eq!(lease1.run_id, *first);
    assert_eq!(lease1.files["src/lib.rs"], "draft");
    assert!(jobs::start_run(&mut db, &lease1).unwrap());
    assert!(jobs::start_run(&mut db, &lease2).unwrap());

    let barrier = Arc::new(Barrier::new(8));
    let handles: Vec<_> = (0..8)
        .map(|n| {
            let url = url.clone();
            let barrier = barrier.clone();
            let lease = lease2.clone();
            thread::spawn(move || {
                let mut db = connect(&url);
                barrier.wait();
                jobs::append_output(&mut db, &lease, "stdout", &format!("line {n}")).unwrap()
            })
        })
        .collect();
    assert!(handles.into_iter().all(|h| h.join().unwrap()));
    assert!(!jobs::request_cancel(&mut db, OTHER, &second.run_id).unwrap());
    assert!(jobs::request_cancel(&mut db, OWNER, &second.run_id).unwrap());
    assert_eq!(jobs::renew_lease(&mut db, &lease2, 90).unwrap(), Some(true));
    assert!(!jobs::append_output(&mut db, &lease2, "stdout", "late").unwrap());
    assert!(jobs::finalize_run(&mut db, &lease2, TerminalReason::Passed).unwrap());
    assert_eq!(
        jobs::state(&mut db, OWNER, &second.run_id)
            .unwrap()
            .unwrap()
            .terminal_reason
            .as_deref(),
        Some("cancelled")
    );
    let events = jobs::events(&mut db, OWNER, &second.run_id, 0).unwrap();
    assert_eq!(events.iter().filter(|e| e.kind == "stdout").count(), 8);
    assert!(
        events
            .iter()
            .enumerate()
            .all(|(i, e)| e.seq == i as i64 + 1)
    );
    assert_eq!(
        jobs::events(&mut db, OWNER, &second.run_id, 3).unwrap()[0].seq,
        4
    );
    assert!(
        db.execute(
            "UPDATE rustforge_private.run_events SET kind='changed' WHERE run_id=$1::text::uuid",
            &[&second.run_id]
        )
        .is_err()
    );

    db.execute("UPDATE rustforge_private.runs SET lease_expires_at=clock_timestamp()-interval '1 second' WHERE id=$1::text::uuid", &[first]).unwrap();
    assert!(jobs::claim_run(&mut db, 90).unwrap().is_none());
    assert_eq!(jobs::renew_lease(&mut db, &lease1, 90).unwrap(), None);
    assert!(!jobs::append_output(&mut db, &lease1, "stdout", "stale").unwrap());
    assert!(!jobs::finalize_run(&mut db, &lease1, TerminalReason::Passed).unwrap());
    assert_eq!(
        jobs::state(&mut db, OWNER, first)
            .unwrap()
            .unwrap()
            .terminal_reason
            .as_deref(),
        None
    );

    let retry = jobs::enqueue(&mut db, OWNER, "retry", WORKSPACE, REVISION, Action::Check).unwrap();
    let a = jobs::claim_run(&mut db, 90).unwrap().unwrap();
    assert!(jobs::finalize_run(&mut db, &a, TerminalReason::InfrastructureFailure).unwrap());
    assert!(jobs::claim_run(&mut db, 90).unwrap().is_none());
    assert_eq!(
        jobs::state(&mut db, OWNER, &retry.run_id)
            .unwrap()
            .unwrap()
            .terminal_reason
            .as_deref(),
        Some("infrastructure_failure")
    );

    let bounded =
        jobs::enqueue(&mut db, OWNER, "bounded", WORKSPACE, REVISION, Action::Test).unwrap();
    let lease = jobs::claim_run(&mut db, 90).unwrap().unwrap();
    assert_eq!(lease.run_id, bounded.run_id);
    assert!(jobs::start_run(&mut db, &lease).unwrap());
    for _ in 0..32 {
        assert!(jobs::append_output(&mut db, &lease, "stdout", &"x".repeat(8192)).unwrap());
    }
    assert!(!jobs::append_output(&mut db, &lease, "stdout", "x").unwrap());
    assert!(jobs::append_output(&mut db, &lease, "stdout", &"x".repeat(8193)).is_err());
    assert!(jobs::finalize_run(&mut db, &lease, TerminalReason::OutputLimit).unwrap());

    let invalid =
        jobs::enqueue(&mut db, OWNER, "invalid", WORKSPACE, REVISION, Action::Run).unwrap();
    let invalid_lease = jobs::claim_run(&mut db, 90).unwrap().unwrap();
    assert_eq!(invalid_lease.run_id, invalid.run_id);
    assert!(jobs::finalize_run(&mut db, &invalid_lease, TerminalReason::InvalidRequest).unwrap());
    assert_eq!(
        jobs::state(&mut db, OWNER, &invalid.run_id)
            .unwrap()
            .unwrap()
            .terminal_reason
            .as_deref(),
        Some("invalid_request")
    );
    assert!(!jobs::start_run(&mut db, &invalid_lease).unwrap());

    let failed =
        jobs::enqueue(&mut db, OWNER, "failed", WORKSPACE, REVISION, Action::Test).unwrap();
    let failed_lease = jobs::claim_run(&mut db, 90).unwrap().unwrap();
    assert_eq!(failed_lease.run_id, failed.run_id);
    assert!(jobs::start_run(&mut db, &failed_lease).unwrap());
    assert!(jobs::finalize_run(&mut db, &failed_lease, TerminalReason::Failed).unwrap());
    assert_eq!(
        jobs::state(&mut db, OWNER, &failed.run_id)
            .unwrap()
            .unwrap()
            .terminal_reason
            .as_deref(),
        Some("failed")
    );

    let blocked =
        jobs::enqueue(&mut db, OWNER, "blocked", WORKSPACE, REVISION, Action::Test).unwrap();
    let blocked_lease = jobs::claim_run(&mut db, 90).unwrap().unwrap();
    assert!(jobs::start_run(&mut db, &blocked_lease).unwrap());
    db.execute("UPDATE rustforge_private.runs SET lease_expires_at=clock_timestamp()+interval '500 milliseconds' WHERE id=$1::text::uuid", &[&blocked.run_id]).unwrap();
    locker.batch_execute("BEGIN").unwrap();
    locker
        .query_one(
            "SELECT id FROM rustforge_private.runs WHERE id=$1::text::uuid FOR UPDATE",
            &[&blocked.run_id],
        )
        .unwrap();
    let barrier = Arc::new(Barrier::new(2));
    let thread_barrier = barrier.clone();
    let thread_url = url.clone();
    let handle = thread::spawn(move || {
        let mut db = connect(&thread_url);
        thread_barrier.wait();
        jobs::finalize_run(&mut db, &blocked_lease, TerminalReason::Passed).unwrap()
    });
    barrier.wait();
    thread::sleep(Duration::from_millis(800));
    locker.batch_execute("COMMIT").unwrap();
    assert!(
        !handle.join().unwrap(),
        "lease must be checked after acquiring the lock"
    );
    assert!(jobs::claim_run(&mut db, 90).unwrap().is_none());

    let abandoned = jobs::enqueue(
        &mut db,
        OWNER,
        "cancel-expired",
        WORKSPACE,
        REVISION,
        Action::Test,
    )
    .unwrap();
    let abandoned_lease = jobs::claim_run(&mut db, 90).unwrap().unwrap();
    assert!(jobs::start_run(&mut db, &abandoned_lease).unwrap());
    assert!(jobs::request_cancel(&mut db, OWNER, &abandoned.run_id).unwrap());
    db.execute(
        "UPDATE rustforge_private.runs SET lease_expires_at=clock_timestamp()-interval '1 second' WHERE id=$1::text::uuid",
        &[&abandoned.run_id],
    ).unwrap();
    assert!(jobs::claim_run(&mut db, 90).unwrap().is_none());
    assert_eq!(
        jobs::state(&mut db, OWNER, &abandoned.run_id)
            .unwrap()
            .unwrap()
            .terminal_reason
            .as_deref(),
        None
    );
    assert!(!jobs::finalize_run(&mut db, &abandoned_lease, TerminalReason::Passed).unwrap());

    let queued = jobs::enqueue(
        &mut db,
        OWNER,
        "queued-cancel",
        WORKSPACE,
        REVISION,
        Action::Test,
    )
    .unwrap();
    assert!(jobs::request_cancel(&mut db, OWNER, &queued.run_id).unwrap());
    assert!(jobs::claim_run(&mut db, 90).unwrap().is_none());
    assert_eq!(
        jobs::state(&mut db, OWNER, &queued.run_id)
            .unwrap()
            .unwrap()
            .terminal_reason
            .as_deref(),
        Some("cancelled")
    );
    db.batch_execute("CREATE ROLE rustforge_job_test_app NOLOGIN;
        CREATE ROLE rustforge_job_test_worker NOLOGIN;
        GRANT USAGE ON SCHEMA rustforge_private TO rustforge_job_test_app, rustforge_job_test_worker;
        GRANT EXECUTE ON FUNCTION rustforge_private.job_enqueue(uuid,text,uuid,uuid,text),
          rustforge_private.job_cancel(uuid,uuid), rustforge_private.job_events(uuid,uuid,bigint),
          rustforge_private.job_get(uuid,uuid) TO rustforge_job_test_app;
        GRANT EXECUTE ON FUNCTION rustforge_private.job_claim(integer), rustforge_private.job_start(uuid,uuid),
          rustforge_private.job_renew(uuid,uuid,integer), rustforge_private.job_append(uuid,uuid,text,text),
          rustforge_private.job_finalize(uuid,uuid,text) TO rustforge_job_test_worker;
        SET ROLE rustforge_job_test_app;").unwrap();
    let restricted = jobs::enqueue(
        &mut db,
        OWNER,
        "role-test",
        WORKSPACE,
        REVISION,
        Action::Test,
    )
    .unwrap();
    assert!(
        jobs::state(&mut db, OWNER, &restricted.run_id)
            .unwrap()
            .is_some()
    );
    assert!(jobs::claim_run(&mut db, 90).is_err());
    db.batch_execute("RESET ROLE; SET ROLE rustforge_job_test_worker;")
        .unwrap();
    assert!(
        db.query("SELECT * FROM rustforge_private.runs", &[])
            .is_err()
    );
    let restricted_lease = jobs::claim_run(&mut db, 90).unwrap().unwrap();
    assert_eq!(restricted_lease.run_id, restricted.run_id);
    assert!(jobs::start_run(&mut db, &restricted_lease).unwrap());
    assert!(jobs::append_output(&mut db, &restricted_lease, "stdout", "ok").unwrap());
    assert!(jobs::finalize_run(&mut db, &restricted_lease, TerminalReason::Passed).unwrap());
    assert!(
        db.query(
            "SELECT rustforge_private.job_cancel($1::text::uuid,$2::text::uuid)",
            &[&OWNER, &queued.run_id]
        )
        .is_err()
    );
}
