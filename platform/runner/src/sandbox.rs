use std::{
    env, fs,
    io::Read,
    os::unix::fs::MetadataExt,
    path::{Component, Path, PathBuf},
    process::Command,
    sync::atomic::{AtomicBool, Ordering},
    time::Duration,
};

use serde_json::Value;

use crate::{Action, Result, RunRequest, RunResult, RunStatus, RunnerError, bundle, process};

const OUTPUT_LIMIT: usize = 256 * 1024;
const CONTROL_TIMEOUT: Duration = Duration::from_secs(10);
const RUN_TIMEOUT: Duration = Duration::from_secs(30);
const TEMP_MOUNT: &str = "/tmp:rw,exec,nosuid,nodev,size=512m,mode=1777";

/// Trusted operator configuration. The image must already exist locally.
#[derive(Debug)]
pub struct RunnerConfig {
    pub bundle_root: PathBuf,
    pub scratch_root: PathBuf,
    pub image: String,
}

impl RunnerConfig {
    pub fn from_env() -> Result<Self> {
        Ok(Self {
            bundle_root: required("RUSTFORGE_BUNDLE_ROOT")?.into(),
            scratch_root: required("RUSTFORGE_SCRATCH_ROOT")?.into(),
            image: required("RUSTFORGE_RUNNER_IMAGE")?,
        })
    }
}

fn required(name: &str) -> Result<String> {
    env::var(name).map_err(|_| RunnerError::new(format!("{name} must be set")))
}

fn effective_uid() -> Result<u32> {
    let status = fs::read_to_string("/proc/self/status")?;
    let line = status
        .lines()
        .find(|line| line.starts_with("Uid:"))
        .ok_or_else(|| RunnerError::new("cannot determine worker UID"))?;
    let ids: Vec<u32> = line
        .split_whitespace()
        .skip(1)
        .map(str::parse)
        .collect::<std::result::Result<_, _>>()
        .map_err(|_| RunnerError::new("invalid worker UID information"))?;
    if ids.len() != 4 || ids[1] != ids[3] {
        return Err(RunnerError::new("effective and filesystem UIDs must match"));
    }
    Ok(ids[1])
}

fn validate_scratch_metadata(metadata: &fs::Metadata, uid: u32, root: bool) -> Result<()> {
    if !metadata.file_type().is_dir() {
        return Err(RunnerError::new(
            "scratch path must contain only directories, not symlinks",
        ));
    }
    let mode = metadata.mode() & 0o7777;
    if root {
        if metadata.uid() != uid || mode != 0o700 {
            return Err(RunnerError::new(
                "scratch root must be owned by the worker UID and have mode 0700",
            ));
        }
    } else if (metadata.uid() != 0 && metadata.uid() != uid) || mode & 0o022 != 0 {
        return Err(RunnerError::new(
            "scratch ancestors must be owned by root or the worker and not group/other writable",
        ));
    }
    Ok(())
}

fn validate_scratch_root(path: &Path) -> Result<()> {
    if !path.is_absolute() || path == Path::new("/") {
        return Err(RunnerError::new("scratch root must be absolute"));
    }
    let uid = effective_uid()?;
    let mut current = PathBuf::new();
    let components: Vec<_> = path.components().collect();
    for (index, component) in components.iter().enumerate() {
        match component {
            Component::RootDir | Component::Normal(_) => current.push(component.as_os_str()),
            _ => return Err(RunnerError::new("invalid scratch root path")),
        }
        let metadata = fs::symlink_metadata(&current)?;
        validate_scratch_metadata(&metadata, uid, index + 1 == components.len())?;
    }
    Ok(())
}

fn docker() -> Command {
    let mut command = Command::new("docker");
    command
        .env_clear()
        .env("PATH", "/usr/local/bin:/usr/bin:/bin")
        .args(["--host", "unix:///var/run/docker.sock", "--config", "/proc"]);
    command
}

fn control(args: &[&str]) -> Result<Vec<u8>> {
    let output = process::run(docker().args(args), CONTROL_TIMEOUT, OUTPUT_LIMIT)?;
    if output.timed_out || output.limited || !output.status.success() {
        return Err(RunnerError::new(format!(
            "Docker operation failed: {}",
            String::from_utf8_lossy(&output.stderr)
        )));
    }
    Ok(output.stdout)
}

pub fn check_runtime() -> Result<()> {
    let info = control(&["info", "--format", "{{json .}}"])?;
    let info: Value = serde_json::from_slice(&info)?;
    validate_runtime(&info)
}

fn validate_runtime(info: &Value) -> Result<()> {
    for capability in ["MemoryLimit", "SwapLimit", "PidsLimit", "CpuCfsQuota"] {
        if info.get(capability).and_then(Value::as_bool) != Some(true) {
            return Err(RunnerError::new(format!(
                "Docker lacks required {capability} enforcement"
            )));
        }
    }
    let runtime = info
        .get("Runtimes")
        .and_then(|runtimes| runtimes.get("runsc"))
        .ok_or_else(|| RunnerError::new("Docker runsc runtime is not configured"))?;
    let path = runtime
        .get("path")
        .and_then(Value::as_str)
        .ok_or_else(|| RunnerError::new("runsc runtime has no executable path"))?;
    if Path::new(path).file_name().and_then(|s| s.to_str()) != Some("runsc")
        || runtime.get("runtimeArgs").is_some_and(|args| {
            !args.is_null() && args.as_array().is_none_or(|args| !args.is_empty())
        })
    {
        return Err(RunnerError::new(
            "untrusted Docker runsc runtime configuration",
        ));
    }
    Ok(())
}

fn validate_image(image: &str) -> Result<()> {
    let (name, digest) = image
        .rsplit_once("@sha256:")
        .ok_or_else(|| RunnerError::new("image must be pinned by sha256 digest"))?;
    if name.is_empty()
        || name.starts_with('-')
        || name.chars().any(|c| c.is_whitespace())
        || digest.len() != 64
        || !digest
            .bytes()
            .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
    {
        return Err(RunnerError::new("invalid pinned image reference"));
    }
    Ok(())
}

fn cargo_args(action: Action, package: &str, run_arguments: &[String]) -> Vec<String> {
    let mut args = vec![
        match action {
            Action::Check => "check",
            Action::Run => "run",
            Action::Test => "test",
        }
        .into(),
        "--locked".into(),
        "--offline".into(),
        "--package".into(),
        package.into(),
        "--message-format=json".into(),
    ];
    if action == Action::Run && !run_arguments.is_empty() {
        args.push("--".into());
        args.extend_from_slice(run_arguments);
    }
    args
}

struct Container {
    name: String,
    token: String,
    armed: bool,
}
impl Container {
    fn remove(&mut self) -> Result<()> {
        let label = control(&[
            "inspect",
            "--format",
            "{{index .Config.Labels \"org.rustforge.token\"}}",
            &self.name,
        ])?;
        if std::str::from_utf8(&label).unwrap_or("").trim() != self.token {
            return Err(RunnerError::new(
                "container ownership could not be verified",
            ));
        }
        control(&["rm", "--force", &self.name])?;
        self.armed = false;
        Ok(())
    }
}
impl Drop for Container {
    fn drop(&mut self) {
        if self.armed {
            let _ = self.remove();
        }
    }
}

pub fn execute_run(config: &RunnerConfig, request: RunRequest) -> Result<RunResult> {
    ensure_host_safety()?;
    execute(config, request, None, &AtomicBool::new(false))
}

pub(crate) fn ensure_host_safety() -> Result<()> {
    Err(RunnerError::new(
        "execution disabled: exclusive host ownership and orphan reconciliation are not verified",
    ))
}

pub(crate) fn execute_job(
    config: &RunnerConfig,
    request: RunRequest,
    lease_token: &str,
    cancel: &AtomicBool,
) -> Result<RunResult> {
    ensure_host_safety()?;
    let token = lease_token.replace('-', "");
    if token.len() != 32
        || !token
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
    {
        return Err(RunnerError::new("invalid lease token"));
    }
    execute(config, request, Some(token), cancel)
}

fn execute(
    config: &RunnerConfig,
    request: RunRequest,
    identity: Option<String>,
    cancel: &AtomicBool,
) -> Result<RunResult> {
    validate_image(&config.image)?;
    if !config.bundle_root.is_absolute() || !config.scratch_root.is_absolute() {
        return Err(RunnerError::new(
            "bundle and scratch roots must be absolute",
        ));
    }
    validate_scratch_root(&config.scratch_root)?;
    check_runtime()?;
    let image_info = control(&["image", "inspect", "--format", "{{json .}}", &config.image])?;
    let image: Value = serde_json::from_slice(&image_info)?;
    if image.get("Os").and_then(Value::as_str) != Some("linux")
        || image.get("Architecture").and_then(Value::as_str) != Some("amd64")
        || image
            .pointer("/Config/Volumes")
            .is_some_and(|v| !v.is_null() && v.as_object().is_none_or(|o| !o.is_empty()))
    {
        return Err(RunnerError::new(
            "runner image must be linux/amd64 without declared volumes",
        ));
    }
    let token = match identity {
        Some(token) => token,
        None => {
            let mut random = [0u8; 16];
            fs::File::open("/dev/urandom")?.read_exact(&mut random)?;
            random.iter().map(|byte| format!("{byte:02x}")).collect()
        }
    };
    let scratch = config.scratch_root.join(format!("rustforge-{token}"));
    use std::os::unix::fs::DirBuilderExt;
    fs::DirBuilder::new().mode(0o700).create(&scratch)?;
    validate_scratch_metadata(&fs::symlink_metadata(&scratch)?, effective_uid()?, true)?;
    let result = execute_in_scratch(config, request, &scratch, &token, cancel);
    if result.is_ok() {
        fs::remove_dir_all(&scratch)
            .map_err(|error| RunnerError::new(format!("scratch cleanup failed: {error}")))?;
    }
    result
}

fn execute_in_scratch(
    config: &RunnerConfig,
    request: RunRequest,
    scratch: &Path,
    token: &str,
    cancel: &AtomicBool,
) -> Result<RunResult> {
    let bundle = bundle::prepare(&config.bundle_root, scratch, &request)?;
    if cancel.load(Ordering::SeqCst) {
        return Ok(cancelled_result(request.action));
    }
    let name = format!("rustforge-{token}");
    let label = format!("org.rustforge.token={token}");
    let project = bundle
        .project
        .to_str()
        .ok_or_else(|| RunnerError::new("invalid workspace path"))?;
    if project.contains(',') {
        return Err(RunnerError::new(
            "workspace path contains a Docker mount delimiter",
        ));
    }
    let mount = format!("type=bind,src={project},dst=/workspace,readonly");
    let toolchain = format!("RUSTUP_TOOLCHAIN={}", bundle.toolchain);
    let mut args: Vec<String> = [
        "create",
        "--name",
        &name,
        "--label",
        "org.rustforge.runner=1",
        "--label",
        &label,
        "--runtime",
        "runsc",
        "--network",
        "none",
        "--read-only",
        "--user",
        "65534:65534",
        "--cap-drop",
        "ALL",
        "--security-opt",
        "no-new-privileges",
        "--pids-limit",
        "128",
        "--memory",
        "768m",
        "--memory-swap",
        "768m",
        "--cpus",
        "2",
        "--log-driver",
        "none",
        "--shm-size",
        "16m",
        "--ulimit",
        "nofile=1024:1024",
        "--tmpfs",
        TEMP_MOUNT,
        "--mount",
        &mount,
        "--workdir",
        "/workspace",
        "--env",
        "HOME=/tmp",
        "--env",
        "CARGO_HOME=/tmp/cargo",
        "--env",
        "CARGO_TARGET_DIR=/tmp/target",
        "--env",
        "CARGO_NET_OFFLINE=true",
        "--env",
        &toolchain,
        "--entrypoint",
        "/usr/local/cargo/bin/cargo",
        &config.image,
    ]
    .iter()
    .map(|s| (*s).into())
    .collect();
    args.extend(cargo_args(
        request.action,
        &bundle.package,
        &bundle.run_arguments,
    ));
    let mut container = Container {
        name,
        token: token.to_owned(),
        armed: true,
    };
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();
    control(&refs)?;
    let result = run_container(&container, request.action, cancel);
    container.remove()?;
    result
}

fn cancelled_result(action: Action) -> RunResult {
    RunResult {
        action,
        status: RunStatus::Cancelled,
        exit_code: None,
        stdout: String::new(),
        stderr: String::new(),
    }
}

fn run_container(container: &Container, action: Action, cancel: &AtomicBool) -> Result<RunResult> {
    if cancel.load(Ordering::SeqCst) {
        return Ok(cancelled_result(action));
    }
    let runtime = control(&[
        "inspect",
        "--format",
        "{{.HostConfig.Runtime}}",
        &container.name,
    ])?;
    if std::str::from_utf8(&runtime).unwrap_or("").trim() != "runsc" {
        return Err(RunnerError::new("created container does not use runsc"));
    }
    if cancel.load(Ordering::SeqCst) {
        return Ok(cancelled_result(action));
    }
    let output = process::run_interruptible(
        docker().args(["start", "--attach", &container.name]),
        RUN_TIMEOUT,
        OUTPUT_LIMIT,
        Some(cancel),
    )?;
    let mut status = if output.cancelled {
        RunStatus::Cancelled
    } else if output.timed_out {
        RunStatus::TimedOut
    } else if output.limited {
        RunStatus::OutputLimit
    } else {
        RunStatus::Failed
    };
    let mut exit_code = None;
    if !output.cancelled && !output.timed_out && !output.limited {
        let state = control(&["inspect", "--format", "{{json .State}}", &container.name])?;
        let state: Value = serde_json::from_slice(&state)?;
        if state.get("Running").and_then(Value::as_bool) != Some(false) {
            return Err(RunnerError::new("container did not finish"));
        }
        exit_code = state
            .get("ExitCode")
            .and_then(Value::as_i64)
            .and_then(|x| i32::try_from(x).ok());
        status = if state.get("OOMKilled").and_then(Value::as_bool) == Some(true) {
            RunStatus::MemoryLimit
        } else if exit_code == Some(0) && output.status.success() {
            RunStatus::Passed
        } else if exit_code.is_some() && output.status.code() == exit_code {
            RunStatus::Failed
        } else {
            return Err(RunnerError::new("container execution failed"));
        };
    }
    let (stdout, stderr) = bounded_text(&output.stdout, &output.stderr);
    if stdout.len() + stderr.len()
        < String::from_utf8_lossy(&output.stdout).len()
            + String::from_utf8_lossy(&output.stderr).len()
        && status != RunStatus::Cancelled
    {
        status = RunStatus::OutputLimit;
    }
    Ok(RunResult {
        action,
        status,
        exit_code,
        stdout,
        stderr,
    })
}

fn bounded_text(stdout: &[u8], stderr: &[u8]) -> (String, String) {
    fn convert(bytes: &[u8], budget: usize) -> String {
        let text = String::from_utf8_lossy(bytes);
        let mut end = text.len().min(budget);
        while !text.is_char_boundary(end) {
            end -= 1;
        }
        text[..end].to_owned()
    }
    let stdout = convert(stdout, OUTPUT_LIMIT);
    let stderr = convert(stderr, OUTPUT_LIMIT - stdout.len());
    (stdout, stderr)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::{PermissionsExt, symlink};

    #[test]
    fn direct_execution_is_disabled_before_host_or_docker_access() {
        let config = RunnerConfig {
            bundle_root: "/nonexistent".into(),
            scratch_root: "/nonexistent".into(),
            image: String::new(),
        };
        let request = RunRequest {
            challenge_id: String::new(),
            version: String::new(),
            action: Action::Check,
            edits: vec![],
        };
        assert!(
            execute_run(&config, request)
                .unwrap_err()
                .to_string()
                .contains("execution disabled")
        );
    }

    #[test]
    fn scratch_rejects_exposure_wrong_owner_and_symlink() {
        let directory = tempfile::tempdir_in(".").unwrap();
        let path = directory.path();
        fs::set_permissions(path, fs::Permissions::from_mode(0o700)).unwrap();
        let uid = effective_uid().unwrap();
        let metadata = fs::symlink_metadata(path).unwrap();
        assert!(validate_scratch_metadata(&metadata, uid, true).is_ok());
        assert!(validate_scratch_metadata(&metadata, uid.wrapping_add(1), true).is_err());
        fs::set_permissions(path, fs::Permissions::from_mode(0o750)).unwrap();
        assert!(
            validate_scratch_metadata(&fs::symlink_metadata(path).unwrap(), uid, true).is_err()
        );
        fs::set_permissions(path, fs::Permissions::from_mode(0o770)).unwrap();
        assert!(
            validate_scratch_metadata(&fs::symlink_metadata(path).unwrap(), uid, false).is_err()
        );
        fs::set_permissions(path, fs::Permissions::from_mode(0o700)).unwrap();
        let link = path.join("link");
        symlink(path, &link).unwrap();
        assert!(
            validate_scratch_metadata(&fs::symlink_metadata(link).unwrap(), uid, true).is_err()
        );
    }

    #[test]
    fn scratch_path_rejects_relative_and_parent_components() {
        assert!(validate_scratch_root(Path::new("relative")).is_err());
        assert!(validate_scratch_root(Path::new("/")).is_err());
        assert!(validate_scratch_root(Path::new("/../invalid")).is_err());
    }

    #[test]
    fn image_requires_digest() {
        assert!(validate_image("rust:latest").is_err());
        assert!(validate_image(&format!("rust@sha256:{}", "a".repeat(64))).is_ok());
        assert!(validate_image(&format!("rust@sha256:{}", "A".repeat(64))).is_err());
    }

    #[test]
    fn rejects_missing_runtime_and_unenforced_limits() {
        let mut info = serde_json::json!({
            "MemoryLimit": true, "SwapLimit": true, "PidsLimit": true, "CpuCfsQuota": true,
            "Runtimes": { "runsc": { "path": "/usr/bin/runsc" } }
        });
        assert!(validate_runtime(&info).is_ok());
        info["PidsLimit"] = false.into();
        assert!(validate_runtime(&info).is_err());
        info["PidsLimit"] = true.into();
        info["Runtimes"]["runsc"]["runtimeArgs"] = serde_json::json!(["--network=host"]);
        assert!(validate_runtime(&info).is_err());
        info["Runtimes"] = serde_json::json!({});
        assert!(validate_runtime(&info).is_err());
    }

    #[test]
    fn actions_are_fixed_and_arguments_are_values() {
        let args = cargo_args(
            Action::Run,
            "package",
            &["--help".into(), "x; touch /x".into()],
        );
        assert_eq!(&args[args.len() - 3..], ["--", "--help", "x; touch /x"]);
        assert!(
            cargo_args(Action::Check, "package", &["ignored".into()]).contains(&"--offline".into())
        );
        assert!(
            !cargo_args(Action::Test, "package", &["ignored".into()]).contains(&"ignored".into())
        );
    }

    #[test]
    #[ignore = "requires a dedicated gVisor host and a trusted pinned Rust image"]
    fn trusted_binary_can_execute_in_runner_tmpfs() {
        let image = std::env::var("RUSTFORGE_RUNNER_IMAGE").expect("set RUSTFORGE_RUNNER_IMAGE");
        validate_image(&image).unwrap();
        let output = control(&[
            "run", "--rm", "--runtime=runsc", "--network=none", "--read-only",
            "--user=65534:65534", "--cap-drop=ALL", "--security-opt=no-new-privileges",
            "--cpus=2", "--memory=768m", "--memory-swap=768m", "--pids-limit=128",
            "--tmpfs", TEMP_MOUNT, "--entrypoint", "/bin/sh", &image, "-c",
            "cp /bin/echo /tmp/rustforge-exec-probe && exec /tmp/rustforge-exec-probe rustforge-exec-ok",
        ]).unwrap();
        assert_eq!(output, b"rustforge-exec-ok\n");
    }

    #[test]
    fn invalid_utf8_remains_within_combined_output_limit() {
        let (a, b) = bounded_text(&vec![255; OUTPUT_LIMIT], b"tail");
        assert!(a.len() + b.len() <= OUTPUT_LIMIT);
    }
}
