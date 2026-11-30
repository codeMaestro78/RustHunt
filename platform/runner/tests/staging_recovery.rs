use postgres::{Client, NoTls};
use rustforge_web_runner::{Action, jobs};

const HOST: &str = "0123456789abcdef0123456789abcdef";
const SCRATCH: &str = "/var/lib/rustforge/scratch";
const INODE: &str = "123";
const OWNER: &str = "11111111-1111-4111-8111-111111111111";
const WORKSPACE: &str = "33333333-3333-4333-8333-333333333333";
const REVISION: &str = "44444444-4444-4444-8444-444444444444";
const CLAIM: &str = "SELECT run_id::text, lease_token::text FROM rustforge_private.job_staging_claim($1,$2,$3,$4,30)";

#[test]
#[ignore = "requires a fresh disposable local PostgreSQL database via RUSTFORGE_TEST_DATABASE_URL"]
fn registered_worker_recovers_only_expired_owned_leases() {
    let url = std::env::var("RUSTFORGE_TEST_DATABASE_URL").unwrap();
    let mut db = Client::connect(&url, NoTls).unwrap();
    for migration in [
        include_str!("../../db/migrations/001_workspaces.sql"),
        include_str!("../../db/migrations/003_runs.sql"),
        include_str!("../../db/migrations/004_runs_fail_closed.sql"),
        include_str!("../../db/migrations/007_staging_worker_recovery.sql"),
    ] {
        db.batch_execute(migration).unwrap();
    }
    db.batch_execute(&format!(
        "BEGIN;
        INSERT INTO rustforge_private.challenge_versions (challenge_id,version,editable_paths,protected_paths)
          VALUES ('challenge',repeat('a',64),'[]','[]');
        INSERT INTO rustforge_private.workspaces (id,owner_id,challenge_id,version,head)
          VALUES ('{WORKSPACE}','{OWNER}','challenge',repeat('a',64),'{REVISION}');
        INSERT INTO rustforge_private.revisions (id,workspace_id,files)
          VALUES ('{REVISION}','{WORKSPACE}','{{}}');
        CREATE ROLE staging_recovery_worker NOLOGIN;
        GRANT USAGE ON SCHEMA rustforge_private TO staging_recovery_worker;
        COMMIT;"
    ))
    .unwrap();
    let image = format!("rust@sha256:{}", "a".repeat(64));
    let args: [&(dyn postgres::types::ToSql + Sync); 4] = [&HOST, &SCRATCH, &INODE, &image];
    assert!(db.query_opt(CLAIM, &args).is_err());
    db.execute("INSERT INTO rustforge_private.staging_worker_host (machine_id,scratch_path,scratch_inode,image) VALUES ($1,$2,$3,$4)", &args).unwrap();
    assert!(
        db.query_opt(CLAIM, &[&HOST, &SCRATCH, &"888", &image])
            .is_err()
    );
    assert!(
        db.query_opt(CLAIM, &[&HOST, &SCRATCH, &INODE, &"other"])
            .is_err()
    );

    let mut repeatable = db
        .build_transaction()
        .isolation_level(postgres::IsolationLevel::RepeatableRead)
        .start()
        .unwrap();
    let error = repeatable.query_opt(CLAIM, &args).unwrap_err();
    assert_eq!(error.code().unwrap().code(), "25000");
    repeatable.rollback().unwrap();

    let first = jobs::enqueue(&mut db, OWNER, "first", WORKSPACE, REVISION, Action::Check).unwrap();
    let second =
        jobs::enqueue(&mut db, OWNER, "second", WORKSPACE, REVISION, Action::Test).unwrap();
    // A staged role without an explicit grant cannot claim or inspect the registration.
    db.batch_execute("SET ROLE staging_recovery_worker")
        .unwrap();
    assert!(db.query_opt(CLAIM, &args).is_err());
    db.batch_execute("RESET ROLE; GRANT EXECUTE ON FUNCTION rustforge_private.job_staging_claim(text,text,text,text,integer) TO staging_recovery_worker; SET ROLE staging_recovery_worker").unwrap();
    assert!(
        db.query("SELECT * FROM rustforge_private.staging_worker_host", &[])
            .is_err()
    );
    assert!(jobs::claim_run(&mut db, 30).is_err());
    let claimed = db.query_one(CLAIM, &args).unwrap();
    assert_eq!(claimed.get::<_, String>(0), first.run_id);
    let token: String = claimed.get(1);
    assert!(db.query_opt(CLAIM, &args).unwrap().is_none());
    db.batch_execute("RESET ROLE").unwrap();

    assert_eq!(db.execute("UPDATE rustforge_private.runs SET status='running', lease_expires_at=clock_timestamp()-interval '1 second', staging_worker_id=NULL WHERE id=$1::text::uuid", &[&first.run_id]).unwrap(), 1);
    assert!(db.query_opt(CLAIM, &args).is_err());
    assert_eq!(
        jobs::state(&mut db, OWNER, &first.run_id)
            .unwrap()
            .unwrap()
            .status,
        "running"
    );
    db.execute(
        "UPDATE rustforge_private.runs SET staging_worker_id=$2 WHERE id=$1::text::uuid",
        &[&first.run_id, &HOST],
    )
    .unwrap();

    let claimed = db.query_one(CLAIM, &args).unwrap();
    assert_eq!(claimed.get::<_, String>(0), second.run_id);
    let state = jobs::state(&mut db, OWNER, &first.run_id).unwrap().unwrap();
    assert_eq!(state.status, "terminal");
    assert_eq!(
        state.terminal_reason.as_deref(),
        Some("infrastructure_failure")
    );
    assert!(
        !db.query_one(
            "SELECT rustforge_private.job_finalize($1::text::uuid,$2::text::uuid,'passed')",
            &[&first.run_id, &token]
        )
        .unwrap()
        .get::<_, bool>(0)
    );
    assert!(jobs::request_cancel(&mut db, OWNER, &second.run_id).unwrap());
    db.execute("UPDATE rustforge_private.runs SET lease_expires_at=clock_timestamp()-interval '1 second' WHERE id=$1::text::uuid", &[&second.run_id]).unwrap();
    assert!(db.query_opt(CLAIM, &args).unwrap().is_none());
    assert!(db.query_opt(CLAIM, &args).unwrap().is_none());
    let events = jobs::events(&mut db, OWNER, &second.run_id, 0).unwrap();
    let finished: Vec<_> = events
        .iter()
        .filter(|event| event.kind == "finished")
        .collect();
    assert_eq!(finished.len(), 1);
    assert_eq!(finished[0].payload["reason"], "cancelled");

    for key in ["competing-first", "competing-second"] {
        jobs::enqueue(&mut db, OWNER, key, WORKSPACE, REVISION, Action::Check).unwrap();
    }
    let barrier = std::sync::Barrier::new(2);
    let claimed_count = std::thread::scope(|scope| {
        let contenders: Vec<_> = (0..2)
            .map(|_| {
                scope.spawn(|| {
                    let mut contender = Client::connect(&url, NoTls).unwrap();
                    barrier.wait();
                    contender.query_opt(CLAIM, &args).unwrap().is_some()
                })
            })
            .collect();
        contenders
            .into_iter()
            .map(|contender| usize::from(contender.join().unwrap()))
            .sum::<usize>()
    });
    assert_eq!(claimed_count, 1);
}
