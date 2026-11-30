//! Advisory ownership primitive for cooperating trusted workers.
//!
//! A lock alone cannot establish host exclusivity or prove cleanup of old Docker
//! requests. This module does not open the execution gate.
use std::{
    fs::{self, File, OpenOptions},
    os::unix::fs::{MetadataExt, OpenOptionsExt},
    path::Path,
};

use crate::{Result, RunnerError, sandbox};

/// Holds a lock until dropped. The trusted owner must never unlink or replace the
/// file while any worker may be running. All workers must use the same local root.
pub struct HostLock {
    _file: File,
}

impl HostLock {
    /// Acquire without waiting; fail closed on unsafe filesystem metadata.
    pub fn acquire(scratch_root: &Path) -> Result<Self> {
        sandbox::validate_scratch_root(scratch_root)?;
        Self::acquire_in_verified_root(scratch_root, sandbox::effective_uid()?)
    }

    fn acquire_in_verified_root(scratch_root: &Path, uid: u32) -> Result<Self> {
        let path = scratch_root.join(".rustforge-worker.lock");
        let mut options = OpenOptions::new();
        options.read(true).write(true).mode(0o600);
        let file = match options.create_new(true).open(&path) {
            Ok(file) => file,
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
                let meta = fs::symlink_metadata(&path)?;
                check_metadata(&meta, uid)?;
                let file = OpenOptions::new().read(true).write(true).open(&path)?;
                let opened = file.metadata()?;
                check_metadata(&opened, uid)?;
                if meta.dev() != opened.dev() || meta.ino() != opened.ino() {
                    return Err(RunnerError::new("worker lock file changed while opening"));
                }
                file
            }
            Err(error) => return Err(error.into()),
        };
        check_metadata(&file.metadata()?, uid)?;
        file.try_lock()
            .map_err(|_| RunnerError::new("worker host lock is already held or unavailable"))?;
        let current = fs::symlink_metadata(&path)?;
        let opened = file.metadata()?;
        check_metadata(&current, uid)?;
        if current.dev() != opened.dev() || current.ino() != opened.ino() {
            return Err(RunnerError::new("worker lock file was replaced"));
        }
        Ok(Self { _file: file })
    }
}

fn check_metadata(meta: &fs::Metadata, uid: u32) -> Result<()> {
    if !meta.file_type().is_file()
        || meta.uid() != uid
        || meta.mode() & 0o7777 != 0o600
        || meta.nlink() != 1
    {
        return Err(RunnerError::new(
            "worker lock must be a private, singly linked regular file",
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::{PermissionsExt, symlink};

    fn private_root() -> tempfile::TempDir {
        tempfile::Builder::new()
            .prefix("lock-test-")
            .tempdir_in(std::env::current_dir().unwrap())
            .unwrap()
    }

    fn assert_eventually_available(path: &Path) {
        let until = std::time::Instant::now() + std::time::Duration::from_secs(2);
        loop {
            if HostLock::acquire_in_verified_root(path, sandbox::effective_uid().unwrap()).is_ok() {
                return;
            }
            assert!(std::time::Instant::now() < until, "lock was not released");
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
    }

    #[test]
    fn only_one_cooperating_owner_can_hold_lock() {
        let dir = private_root();
        let first =
            HostLock::acquire_in_verified_root(dir.path(), sandbox::effective_uid().unwrap())
                .unwrap();
        assert!(
            HostLock::acquire_in_verified_root(dir.path(), sandbox::effective_uid().unwrap())
                .is_err()
        );
        drop(first);
        assert_eventually_available(dir.path());
    }

    #[test]
    fn refuses_symlink_hardlink_and_insecure_mode() {
        let dir = private_root();
        let lock = dir.path().join(".rustforge-worker.lock");
        let target = dir.path().join("target");
        fs::write(&target, "").unwrap();
        symlink(&target, &lock).unwrap();
        assert!(
            HostLock::acquire_in_verified_root(dir.path(), sandbox::effective_uid().unwrap())
                .is_err()
        );
        fs::remove_file(&lock).unwrap();
        fs::set_permissions(&target, fs::Permissions::from_mode(0o600)).unwrap();
        fs::hard_link(&target, &lock).unwrap();
        assert!(
            HostLock::acquire_in_verified_root(dir.path(), sandbox::effective_uid().unwrap())
                .is_err()
        );
        fs::remove_file(&lock).unwrap();
        fs::write(&lock, "").unwrap();
        fs::set_permissions(&lock, fs::Permissions::from_mode(0o644)).unwrap();
        assert!(
            HostLock::acquire_in_verified_root(dir.path(), sandbox::effective_uid().unwrap())
                .is_err()
        );
    }

    #[test]
    fn child_lock_contender() {
        let Some(root) = std::env::var_os("RUSTFORGE_TEST_LOCK_ROOT") else {
            return;
        };
        assert!(
            HostLock::acquire_in_verified_root(Path::new(&root), sandbox::effective_uid().unwrap())
                .is_err()
        );
    }

    #[test]
    fn separate_process_cannot_acquire_held_lock() {
        let dir = private_root();
        let _lock =
            HostLock::acquire_in_verified_root(dir.path(), sandbox::effective_uid().unwrap())
                .unwrap();
        let result = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "host_lock::tests::child_lock_contender"])
            .env("RUSTFORGE_TEST_LOCK_ROOT", dir.path())
            .status()
            .unwrap();
        assert!(result.success());
    }

    #[test]
    fn child_crash_holder() {
        let Some(root) = std::env::var_os("RUSTFORGE_TEST_CRASH_ROOT") else {
            return;
        };
        let _lock =
            HostLock::acquire_in_verified_root(Path::new(&root), sandbox::effective_uid().unwrap())
                .unwrap();
        println!("RUSTFORGE_LOCK_ACQUIRED");
        std::thread::sleep(std::time::Duration::from_secs(30));
    }

    #[test]
    fn process_crash_releases_lock_but_preserves_lock_file() {
        use std::io::{BufRead, BufReader};
        use std::process::Stdio;
        let dir = private_root();
        let mut child = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "host_lock::tests::child_crash_holder",
                "--nocapture",
            ])
            .env("RUSTFORGE_TEST_CRASH_ROOT", dir.path())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let stdout = child.stdout.take().unwrap();
        let mut acquired = false;
        for line in BufReader::new(stdout).lines() {
            if line.unwrap().contains("RUSTFORGE_LOCK_ACQUIRED") {
                acquired = true;
                break;
            }
        }
        assert!(acquired, "child did not acquire lock");
        assert!(
            HostLock::acquire_in_verified_root(dir.path(), sandbox::effective_uid().unwrap())
                .is_err()
        );
        child.kill().unwrap();
        child.wait().unwrap();
        assert!(dir.path().join(".rustforge-worker.lock").is_file());
        assert_eventually_available(dir.path());
    }
}
