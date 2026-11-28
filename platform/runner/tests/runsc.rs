use rustforge_web_runner::{
    Action, RunRequest, RunStatus, RunnerConfig, check_runtime, execute_run,
};

// Run only on a dedicated, qualified host with the documented environment configured.
#[test]
#[ignore = "requires a provisioned gVisor Docker runtime and pinned Rust image"]
fn starters_execute_in_real_runsc() {
    check_runtime().unwrap();
    let config = RunnerConfig::from_env().unwrap();
    for (challenge_id, version, action) in [
        (
            "fundamentals/01-variables-and-mutability",
            "3bca2162545cf7ae40b41eabe6786ac7f296405d62800aec9527c9ade9616bc3",
            Action::Check,
        ),
        (
            "beginner/01-calculator",
            "c58551bcf22e494ca08f8627136fe3dfab80d55f3e6ea83f4dbaaf3217bd89b3",
            Action::Test,
        ),
    ] {
        let result = execute_run(
            &config,
            RunRequest {
                challenge_id: challenge_id.into(),
                version: version.into(),
                action,
                edits: vec![],
            },
        )
        .unwrap();
        assert_eq!(result.status, RunStatus::Failed, "{result:?}");
        assert_eq!(result.exit_code, Some(101));
    }
}
