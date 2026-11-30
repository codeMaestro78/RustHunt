//! Run only against a fresh disposable PostgreSQL database; creates private schema.
use postgres::{Client, Config, NoTls, config::Host};
use std::{
    sync::{Arc, Barrier},
    thread,
};

#[test]
#[ignore = "requires RUSTFORGE_TEST_DATABASE_URL for a fresh disposable PostgreSQL cluster"]
fn admission_limits_and_revision_ownership_are_atomic() {
    let url = std::env::var("RUSTFORGE_TEST_DATABASE_URL").unwrap();
    let config: Config = url.parse().expect("valid test database URL");
    assert!(
        config.get_hostaddrs().is_empty()
            && matches!(config.get_hosts(), [Host::Tcp(host)] if host == "127.0.0.1" || host == "::1"),
        "admission tests require a disposable loopback database"
    );
    let mut db = Client::connect(&url, NoTls).unwrap();
    let empty: bool = db
        .query_one("SELECT to_regnamespace('rustforge_private') IS NULL", &[])
        .unwrap()
        .get(0);
    assert!(empty, "admission tests require a fresh database");
    db.batch_execute(include_str!("../../db/migrations/001_workspaces.sql"))
        .unwrap();
    db.batch_execute(include_str!("../../db/migrations/002_interviews.sql"))
        .unwrap();
    db.batch_execute(include_str!("../../db/migrations/003_runs.sql"))
        .unwrap();
    db.batch_execute(include_str!("../../db/migrations/004_runs_fail_closed.sql"))
        .unwrap();
    db.batch_execute(include_str!("../../db/migrations/006_run_admission.sql"))
        .unwrap();
    let version = "3bca2162545cf7ae40b41eabe6786ac7f296405d62800aec9527c9ade9616bc3";
    db.execute("INSERT INTO rustforge_private.challenge_versions (challenge_id,version,editable_paths,protected_paths) VALUES ('fundamentals/01-variables-and-mutability',$1,'[]','[]')", &[&version]).unwrap();
    for n in 1..=6 {
        let owner = format!("00000000-0000-4000-8000-{n:012}");
        let workspace = format!("10000000-0000-4000-8000-{n:012}");
        let revision = format!("20000000-0000-4000-8000-{n:012}");
        let mut tx = db.transaction().unwrap();
        tx.execute("INSERT INTO rustforge_private.workspaces (id,owner_id,challenge_id,version,head) VALUES ($1::text::uuid,$2::text::uuid,'fundamentals/01-variables-and-mutability',$3,$4::text::uuid)", &[&workspace,&owner,&version,&revision]).unwrap();
        tx.execute("INSERT INTO rustforge_private.revisions (id,workspace_id,files) VALUES ($1::text::uuid,$2::text::uuid,'{}')", &[&revision,&workspace]).unwrap();
        tx.commit().unwrap();
    }
    let query = "SELECT run_id::text,created FROM rustforge_private.job_admit($1::text::uuid,$2::text::uuid,$3::text::uuid,$4::text::uuid,'check')";
    let owner = "00000000-0000-4000-8000-000000000001";
    let workspace = "10000000-0000-4000-8000-000000000001";
    let revision = "20000000-0000-4000-8000-000000000001";
    let key = "30000000-0000-4000-8000-000000000001";
    assert!(
        db.query_opt(
            query,
            &[
                &"00000000-0000-4000-8000-000000000002",
                &key,
                &workspace,
                &revision
            ]
        )
        .is_err()
    );
    assert!(
        db.query_opt(
            query,
            &[
                &owner,
                &key,
                &workspace,
                &"20000000-0000-4000-8000-000000000002"
            ]
        )
        .is_err()
    );
    db.batch_execute("CREATE ROLE rustforge_admission_test_app NOLOGIN; GRANT USAGE ON SCHEMA rustforge_private TO rustforge_admission_test_app; GRANT EXECUTE ON FUNCTION rustforge_private.job_admit(uuid,uuid,uuid,uuid,text) TO rustforge_admission_test_app; SET ROLE rustforge_admission_test_app;").unwrap();
    let direct = db.query_one("SELECT * FROM rustforge_private.job_enqueue($1::text::uuid,$2,$3::text::uuid,$4::text::uuid,'check')", &[&owner,&key,&workspace,&revision]).unwrap_err();
    assert_eq!(direct.code().unwrap().code(), "42501");
    db.batch_execute("RESET ROLE").unwrap();
    db.batch_execute("BEGIN; SET LOCAL ROLE rustforge_admission_test_app")
        .unwrap();
    assert!(
        db.query_one(query, &[&owner, &key, &workspace, &revision])
            .unwrap()
            .get::<_, bool>(1)
    );
    db.batch_execute("ROLLBACK").unwrap();
    db.batch_execute("BEGIN ISOLATION LEVEL REPEATABLE READ")
        .unwrap();
    let error = db
        .query_one(query, &[&owner, &key, &workspace, &revision])
        .unwrap_err();
    assert_eq!(error.code().unwrap().code(), "25000");
    db.batch_execute("ROLLBACK").unwrap();

    // A queued run must read its own snapshot even if a newer edit is saved
    // before the worker claims the job or the editor reconnects.
    let mut tx = db.transaction().unwrap();
    let run: String = tx
        .query_one(query, &[&owner, &key, &workspace, &revision])
        .unwrap()
        .get(0);
    let next_revision = "20000000-0000-4000-8000-999999999999";
    tx.execute(
        "INSERT INTO rustforge_private.revisions (id,workspace_id,files) VALUES ($1::text::uuid,$2::text::uuid,jsonb_build_object('src/lib.rs','new edit'::text))",
        &[&next_revision, &workspace],
    ).unwrap();
    tx.execute(
        "UPDATE rustforge_private.workspaces SET head=$1::text::uuid WHERE id=$2::text::uuid",
        &[&next_revision, &workspace],
    )
    .unwrap();
    let claimed = tx.query_one(
        "SELECT run_id::text, revision_id::text, files::text FROM rustforge_private.job_claim(30)",
        &[],
    ).unwrap();
    let recovered = tx.query_one(
        "SELECT run_id::text, revision_id::text, files::text FROM rustforge_private.job_recover($1::text::uuid,$2::text::uuid)",
        &[&owner, &workspace],
    ).unwrap();
    for row in [claimed, recovered] {
        assert_eq!(row.get::<_, String>(0), run);
        assert_eq!(row.get::<_, String>(1), revision);
        assert_eq!(row.get::<_, String>(2), "{}");
    }
    tx.rollback().unwrap();

    let barrier = Arc::new(Barrier::new(6));
    let workers: Vec<_> = (1..=6)
        .map(|n| {
            let barrier = barrier.clone();
            let url = url.clone();
            thread::spawn(move || {
                let mut db = Client::connect(&url, NoTls).unwrap();
                let owner = format!("00000000-0000-4000-8000-{n:012}");
                let workspace = format!("10000000-0000-4000-8000-{n:012}");
                let revision = format!("20000000-0000-4000-8000-{n:012}");
                let key = format!("30000000-0000-4000-8000-{n:012}");
                barrier.wait();
                db.query_one(query, &[&owner, &key, &workspace, &revision])
                    .is_ok()
            })
        })
        .collect();
    assert_eq!(
        workers
            .into_iter()
            .map(|t| t.join().unwrap())
            .filter(|ok| *ok)
            .count(),
        4
    );
    let row = db.query_one("SELECT owner_id::text,workspace_id::text,revision_id::text,request_key FROM rustforge_private.runs LIMIT 1", &[]).unwrap();
    let (owner, workspace, revision, key): (String, String, String, String) =
        (row.get(0), row.get(1), row.get(2), row.get(3));
    assert!(
        !db.query_one(query, &[&owner, &key, &workspace, &revision])
            .unwrap()
            .get::<_, bool>(1)
    );
    assert!(
        db.query_one(
            query,
            &[
                &owner,
                &"30000000-0000-4000-8000-999999999999",
                &workspace,
                &revision
            ]
        )
        .is_err()
    );
    // Completed jobs count toward the hourly limit; idempotent retries do not.
    db.batch_execute(
        "UPDATE rustforge_private.runs SET status='terminal', terminal_reason='passed'",
    )
    .unwrap();
    for n in 1..=19 {
        let next_key = format!("40000000-0000-4000-8000-{n:012}");
        assert!(
            db.query_one(query, &[&owner, &next_key, &workspace, &revision])
                .unwrap()
                .get::<_, bool>(1)
        );
        db.batch_execute("UPDATE rustforge_private.runs SET status='terminal', terminal_reason='passed' WHERE status='queued'").unwrap();
    }
    let limited = db
        .query_one(
            query,
            &[
                &owner,
                &"50000000-0000-4000-8000-000000000001",
                &workspace,
                &revision,
            ],
        )
        .unwrap_err();
    assert_eq!(limited.code().unwrap().code(), "54000");
    assert!(
        !db.query_one(query, &[&owner, &key, &workspace, &revision])
            .unwrap()
            .get::<_, bool>(1)
    );
}
