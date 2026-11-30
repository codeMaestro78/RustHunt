use std::{
    env, fs,
    io::Write,
    os::unix::fs::{MetadataExt, OpenOptionsExt},
    path::{Component, Path, PathBuf},
    process::Command,
    sync::atomic::{AtomicBool, Ordering},
    time::Duration,
};

use serde_json::Value;

use crate::{
    Action, Result, RunRequest, RunResult, RunStatus, RunnerError, bundle, host_lock::HostLock,
    process,
};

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

pub(crate) fn effective_uid() -> Result<u32> {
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

pub(crate) fn validate_scratch_root(path: &Path) -> Result<()> {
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

/// Inspect the configured staging host without starting or removing containers.
pub fn check_host(config: &RunnerConfig) -> Result<()> {
    if !cfg!(all(target_os = "linux", target_arch = "x86_64")) {
        return Err(RunnerError::new("runner host must be Linux x86_64"));
    }
    let _lock = HostLock::acquire(&config.scratch_root)?;
    check_scratch_inventory(&config.scratch_root)?;
    check_runtime()?;
    check_container_inventory()?;
    check_image(&config.image)
}

fn check_container_inventory() -> Result<()> {
    let labeled = control(&[
        "ps",
        "--all",
        "--filter",
        "label=org.rustforge.runner",
        "--quiet",
    ])?;
    let names = control(&["ps", "--all", "--format", "{{.Names}}"])?;
    if !labeled.is_empty()
        || std::str::from_utf8(&names)
            .map_err(|_| RunnerError::new("invalid Docker container inventory"))?
            .lines()
            .any(|name| name.starts_with("rustforge-"))
    {
        return Err(RunnerError::new(
            "runner containers are present; reconcile them before proceeding",
        ));
    }
    Ok(())
}

fn check_scratch_inventory(root: &Path) -> Result<()> {
    for entry in fs::read_dir(root)? {
        if entry?.file_name() != ".rustforge-worker.lock" {
            return Err(RunnerError::new(
                "runner scratch is not empty; reconcile it before proceeding",
            ));
        }
    }
    Ok(())
}

fn hex_id(value: &str, length: usize) -> bool {
    value.len() == length
        && value
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn valid_boot_id(id: &str) -> bool {
    let sizes = [8, 4, 4, 4, 12];
    id.len() == 36
        && id
            .split('-')
            .zip(sizes)
            .all(|(part, size)| hex_id(part, size))
        && id.bytes().filter(|&byte| byte == b'-').count() == 4
}

fn current_boot_id() -> Result<String> {
    let id = fs::read_to_string("/proc/sys/kernel/random/boot_id")?;
    let id = id.trim();
    if !valid_boot_id(id) {
        return Err(RunnerError::new("invalid Linux boot ID"));
    }
    Ok(id.to_owned())
}

fn write_boot_marker(root: &Path, name: &str, boot_id: &str) -> Result<PathBuf> {
    let path = root.join(format!("{name}.boot"));
    let mut marker = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&path)?;
    marker.write_all(boot_id.as_bytes())?;
    marker.sync_all()?;
    fs::File::open(root)?.sync_all()?;
    Ok(path)
}

struct AbandonedSandbox {
    name: String,
    marker: PathBuf,
    scratch: Option<PathBuf>,
}

fn abandoned_sandbox(root: &Path, boot_id: &str, uid: u32) -> Result<Option<AbandonedSandbox>> {
    let mut marker = None;
    let mut scratch = None;
    for entry in fs::read_dir(root)? {
        let entry = entry?;
        let name = entry.file_name();
        if name == ".rustforge-worker.lock" {
            continue;
        }
        let name = name.to_str().unwrap_or("");
        let metadata = fs::symlink_metadata(entry.path())?;
        if let Some(name) = name.strip_suffix(".boot")
            && name
                .strip_prefix("rustforge-")
                .is_some_and(|id| hex_id(id, 32))
            && marker.is_none()
            && metadata.is_file()
            && metadata.uid() == uid
            && metadata.nlink() == 1
            && metadata.mode() & 0o7777 == 0o600
            && metadata.len() == 36
        {
            let previous_boot = fs::read_to_string(entry.path())?;
            if !valid_boot_id(&previous_boot) || previous_boot == boot_id {
                return Err(RunnerError::new(
                    "sandbox recovery requires proof of a subsequent host boot",
                ));
            }
            marker = Some((name.to_owned(), entry.path()));
            continue;
        }
        if name
            .strip_prefix("rustforge-")
            .is_some_and(|id| hex_id(id, 32))
            && scratch.is_none()
        {
            validate_scratch_metadata(&metadata, uid, true)?;
            scratch = Some(entry.path());
            continue;
        }
        return Err(RunnerError::new("unrecognized sandbox recovery inventory"));
    }
    match (marker, scratch) {
        (None, None) => Ok(None),
        (Some((name, marker)), scratch)
            if scratch.as_ref().is_none_or(|p| p == &root.join(&name)) =>
        {
            Ok(Some(AbandonedSandbox {
                name,
                marker,
                scratch,
            }))
        }
        _ => Err(RunnerError::new(
            "sandbox scratch does not match its boot marker",
        )),
    }
}

/// Reconcile a recorded orphan after a real reboot of the dedicated Docker host.
/// This command never starts a container or opens execution admission.
pub fn recover_host(config: &RunnerConfig) -> Result<()> {
    let root = &config.scratch_root;
    let _lock = HostLock::acquire(root)?;
    recover_locked(root)
}

fn recover_locked(root: &Path) -> Result<()> {
    let abandoned = abandoned_sandbox(root, &current_boot_id()?, effective_uid()?)?;
    check_runtime()?;
    let Some(abandoned) = abandoned else {
        return check_container_inventory();
    };
    let ids = control(&[
        "ps",
        "--all",
        "--no-trunc",
        "--quiet",
        "--filter",
        &format!("name=^/{}$", abandoned.name),
    ])?;
    let ids = std::str::from_utf8(&ids)
        .map_err(|_| RunnerError::new("invalid Docker container inventory"))?;
    if !ids.is_empty() {
        let id = ids.trim_end_matches('\n');
        if !hex_id(id, 64) {
            return Err(RunnerError::new("ambiguous Docker recovery inventory"));
        }
        let state: Value =
            serde_json::from_slice(&control(&["inspect", "--format", "{{json .}}", id])?)?;
        let project = root.join(&abandoned.name).join("workspace");
        verify_recovery_container(&state, id, &abandoned.name, &project)?;
        control(&["rm", "--force", id])?;
    }
    check_container_inventory()?;
    if let Some(scratch) = abandoned.scratch {
        fs::remove_dir_all(scratch)?;
        fs::File::open(root)?.sync_all()?;
    }
    fs::remove_file(abandoned.marker)?;
    fs::File::open(root)?.sync_all()?;
    Ok(())
}

fn verify_recovery_container(state: &Value, id: &str, name: &str, project: &Path) -> Result<()> {
    let matches_mount = state["Mounts"].as_array().is_some_and(|mounts| {
        mounts.iter().any(|mount| {
            mount["Type"] == "bind"
                && mount["Source"].as_str().map(Path::new) == Some(project)
                && mount["Destination"] == "/workspace"
                && mount["RW"] == false
        })
    });
    if state["Id"].as_str() != Some(id)
        || state["Name"].as_str().and_then(|n| n.strip_prefix('/')) != Some(name)
        || state["Config"]["Labels"]["org.rustforge.runner"] != "1"
        || state["Config"]["Labels"]["org.rustforge.token"].as_str()
            != name.strip_prefix("rustforge-")
        || state["HostConfig"]["Runtime"] != "runsc"
        || state["HostConfig"]["RestartPolicy"]["Name"] != "no"
        || !matches_mount
    {
        return Err(RunnerError::new(
            "abandoned container ownership could not be verified",
        ));
    }
    Ok(())
}

fn check_image(image_ref: &str) -> Result<()> {
    validate_image(image_ref)?;
    let image_info = control(&["image", "inspect", "--format", "{{json .}}", image_ref])?;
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
    Ok(())
}

pub fn execute_run(_config: &RunnerConfig, _request: RunRequest) -> Result<RunResult> {
    Err(RunnerError::new(
        "direct execution disabled: use a qualified staging worker",
    ))
}

/// A verified staging host owns its lock from startup through all claims and cleanup.
pub(crate) struct StagingHost<'a> {
    config: &'a RunnerConfig,
    pub(crate) machine_id: String,
    pub(crate) scratch_path: &'a str,
    pub(crate) scratch_inode: String,
    _lock: HostLock,
}

impl<'a> StagingHost<'a> {
    pub(crate) fn acquire(config: &'a RunnerConfig) -> Result<Self> {
        if !cfg!(all(target_os = "linux", target_arch = "x86_64"))
            || !config.bundle_root.is_absolute()
        {
            return Err(RunnerError::new(
                "staging worker requires Linux x86_64 and an absolute bundle root",
            ));
        }
        let scratch_path = config
            .scratch_root
            .to_str()
            .filter(|path| !path.contains(','))
            .ok_or_else(|| RunnerError::new("invalid staging scratch path"))?;
        if fs::canonicalize(&config.scratch_root)?.to_str() != Some(scratch_path) {
            return Err(RunnerError::new(
                "staging worker requires a canonical scratch path",
            ));
        }
        let machine_id = fs::read_to_string("/etc/machine-id")?.trim().to_owned();
        if !hex_id(&machine_id, 32) || machine_id.bytes().all(|byte| byte == b'0') {
            return Err(RunnerError::new("invalid staging machine ID"));
        }
        let lock = HostLock::acquire(&config.scratch_root)?;
        let scratch_inode = fs::metadata(&config.scratch_root)?.ino().to_string();
        recover_locked(&config.scratch_root)?;
        check_image(&config.image)?;
        Ok(Self {
            config,
            machine_id,
            scratch_path,
            scratch_inode,
            _lock: lock,
        })
    }

    pub(crate) fn verify_clean(&self) -> Result<()> {
        if fs::symlink_metadata(&self.config.scratch_root)?
            .ino()
            .to_string()
            != self.scratch_inode
        {
            return Err(RunnerError::new("staging scratch identity changed"));
        }
        check_scratch_inventory(&self.config.scratch_root)?;
        check_container_inventory()
    }

    pub(crate) fn execute_job(
        &self,
        request: RunRequest,
        lease_token: &str,
        cancel: &AtomicBool,
    ) -> Result<RunResult> {
        let token = lease_token.replace('-', "");
        if !valid_boot_id(lease_token) || !hex_id(&token, 32) {
            return Err(RunnerError::new("invalid lease token"));
        }
        self.verify_clean()?;
        execute(self.config, request, &token, cancel)
    }
}

fn execute(
    config: &RunnerConfig,
    request: RunRequest,
    token: &str,
    cancel: &AtomicBool,
) -> Result<RunResult> {
    let name = format!("rustforge-{token}");
    let marker = write_boot_marker(&config.scratch_root, &name, &current_boot_id()?)?;
    let scratch = config.scratch_root.join(name);
    use std::os::unix::fs::DirBuilderExt;
    fs::DirBuilder::new().mode(0o700).create(&scratch)?;
    validate_scratch_metadata(&fs::symlink_metadata(&scratch)?, effective_uid()?, true)?;
    // A later process must see the evidence even if this process or host dies
    // before receiving Docker's response. Preserve it on uncertain outcomes.
    fs::File::open(&config.scratch_root)?.sync_all()?;
    let result = execute_in_scratch(config, request, &scratch, token, cancel);
    if result.is_ok() {
        fs::remove_dir_all(&scratch)
            .map_err(|error| RunnerError::new(format!("scratch cleanup failed: {error}")))?;
        fs::File::open(&config.scratch_root)?.sync_all()?;
        fs::remove_file(marker)?;
        fs::File::open(&config.scratch_root)?.sync_all()?;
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
        "--restart",
        "no",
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
    fn scratch_inventory_leaves_recovery_evidence_in_place() {
        let root = tempfile::tempdir().unwrap();
        fs::write(root.path().join(".rustforge-worker.lock"), "").unwrap();
        assert!(check_scratch_inventory(root.path()).is_ok());
        let orphan = root.path().join("rustforge-unfinished-job");
        fs::create_dir(&orphan).unwrap();
        assert!(check_scratch_inventory(root.path()).is_err());
        assert!(orphan.is_dir());
    }

    const BEFORE_REBOOT: &str = "aaaaaaaa-aaaa-4aaa-aaaa-aaaaaaaaaaaa";
    const AFTER_REBOOT: &str = "bbbbbbbb-bbbb-4bbb-bbbb-bbbbbbbbbbbb";
    const ORPHAN: &str = "rustforge-0123456789abcdef0123456789abcdef";

    #[test]
    fn recovery_requires_new_boot_and_matching_private_inventory() {
        let root = tempfile::tempdir().unwrap();
        let uid = effective_uid().unwrap();
        let scratch = root.path().join(ORPHAN);
        fs::create_dir(&scratch).unwrap();
        fs::set_permissions(&scratch, fs::Permissions::from_mode(0o700)).unwrap();
        assert!(abandoned_sandbox(root.path(), AFTER_REBOOT, uid).is_err());

        let marker = write_boot_marker(root.path(), ORPHAN, BEFORE_REBOOT).unwrap();
        assert!(abandoned_sandbox(root.path(), BEFORE_REBOOT, uid).is_err());
        let plan = abandoned_sandbox(root.path(), AFTER_REBOOT, uid)
            .unwrap()
            .unwrap();
        assert_eq!(plan.name, ORPHAN);
        assert_eq!(plan.scratch, Some(scratch.clone()));
        assert_eq!(plan.marker, marker);

        fs::remove_dir(&scratch).unwrap();
        symlink(root.path(), &scratch).unwrap();
        assert!(abandoned_sandbox(root.path(), AFTER_REBOOT, uid).is_err());
        fs::remove_file(&scratch).unwrap();
        let plan = abandoned_sandbox(root.path(), AFTER_REBOOT, uid)
            .unwrap()
            .unwrap();
        assert_eq!(plan.scratch, None);
        fs::write(&marker, "partial").unwrap();
        assert!(abandoned_sandbox(root.path(), AFTER_REBOOT, uid).is_err());
    }

    #[test]
    fn staging_startup_refuses_same_boot_recovery_before_connecting() {
        let home = env::var_os("HOME").expect("home directory required for a private test root");
        let root = tempfile::Builder::new()
            .prefix("rustforge-startup-")
            .tempdir_in(home)
            .unwrap();
        fs::set_permissions(root.path(), fs::Permissions::from_mode(0o700)).unwrap();
        let marker = write_boot_marker(root.path(), ORPHAN, &current_boot_id().unwrap()).unwrap();
        let config = RunnerConfig {
            bundle_root: "/unused".into(),
            scratch_root: root.path().into(),
            image: String::new(),
        };
        let error =
            crate::worker::start_staging(config, "deliberately invalid database URL").unwrap_err();
        assert!(
            error.to_string().contains("subsequent host boot"),
            "{error}"
        );
        assert!(marker.is_file());
    }

    #[test]
    fn recovery_only_matches_the_recorded_container_and_bind_mount() {
        let project = Path::new("/var/lib/runner/scratch/workspace");
        let id = "a".repeat(64);
        let mut state = serde_json::json!({
            "Id": id,
            "Name": format!("/{ORPHAN}"),
            "Config": { "Labels": {
                "org.rustforge.runner": "1",
                "org.rustforge.token": "0123456789abcdef0123456789abcdef",
            }},
            "HostConfig": { "Runtime": "runsc", "RestartPolicy": {"Name": "no"} },
            "Mounts": [{
                "Type": "bind",
                "Source": project,
                "Destination": "/workspace",
                "RW": false,
            }],
        });
        assert!(verify_recovery_container(&state, &id, ORPHAN, project).is_ok());
        assert!(verify_recovery_container(&state, &id, ORPHAN, Path::new("/elsewhere")).is_err());
        assert!(verify_recovery_container(&state, &"b".repeat(64), ORPHAN, project).is_err());
        state["Mounts"][0]["RW"] = true.into();
        assert!(verify_recovery_container(&state, &id, ORPHAN, project).is_err());
        state["Mounts"][0]["RW"] = false.into();
        state["Config"]["Labels"]["org.rustforge.token"] = "unrelated".into();
        assert!(verify_recovery_container(&state, &id, ORPHAN, project).is_err());
    }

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
