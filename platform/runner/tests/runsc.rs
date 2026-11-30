use rustforge_web_runner::{Action, RunRequest, RunnerConfig, execute_run};

#[test]
fn direct_requests_require_the_registered_staging_worker() {
    let config = RunnerConfig {
        bundle_root: "/nonexistent/bundles".into(),
        scratch_root: "/nonexistent/scratch".into(),
        image: format!("rust@sha256:{}", "a".repeat(64)),
    };
    let error = execute_run(
        &config,
        RunRequest {
            challenge_id: "fundamentals/01-variables-and-mutability".into(),
            version: "3bca2162545cf7ae40b41eabe6786ac7f296405d62800aec9527c9ade9616bc3".into(),
            action: Action::Check,
            edits: Vec::new(),
        },
    )
    .expect_err("direct requests must fail before touching the host");
    assert!(error.to_string().contains("direct execution disabled"));
}
