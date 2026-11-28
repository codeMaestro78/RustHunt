use std::{fs, process::Command};

use serde::Deserialize;

use crate::{
    Result, capture,
    export::{self, Starter},
};

const ARM_TARGET: &str = "aarch64-unknown-linux-gnu";

struct PinnedStarter {
    release: &'static str,
    files: &'static [(&'static str, &'static str)],
}

macro_rules! starter {
    ($name:literal, [$($path:literal),+ $(,)?]) => {
        PinnedStarter {
            release: include_str!(concat!("../bundles/", $name, "/release.json")),
            files: &[
                $(($path, include_str!(concat!("../bundles/", $name, "/", $path))),)+
            ],
        }
    };
}

const STARTERS: &[PinnedStarter] = &[
    starter!(
        "01-variables-and-mutability",
        [
            "Cargo.toml",
            "Cargo.lock",
            "challenge/Cargo.toml",
            "challenge/src/lib.rs",
            "challenge/src/main.rs",
            "challenge/tests/integration_tests.rs",
        ]
    ),
    starter!(
        "01-calculator",
        [
            "Cargo.toml",
            "Cargo.lock",
            "challenge/Cargo.toml",
            "challenge/src/lib.rs",
            "challenge/src/main.rs",
            "challenge/src/arithmetic.rs",
            "challenge/src/expression.rs",
            "challenge/tests/integration_tests.rs",
        ]
    ),
];

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Release {
    id: String,
    package: String,
    toolchain: String,
    target: String,
    run_arguments: Vec<String>,
    starter: Starter,
}

fn require_arm_host(host: &str) -> Result<()> {
    if host != ARM_TARGET {
        return Err(format!("ARM baseline probe requires {ARM_TARGET}; found {host}").into());
    }
    Ok(())
}

pub fn check() -> Result<()> {
    let output = Command::new("rustc")
        .args([format!("+{}", capture::TOOLCHAIN), "-vV".into()])
        .env_remove("RUSTUP_TOOLCHAIN")
        .output()?;
    if !output.status.success() {
        return Err("cannot inspect pinned Rust toolchain".into());
    }
    let version = std::str::from_utf8(&output.stdout)?;
    let host = version
        .lines()
        .find_map(|line| line.strip_prefix("host: "))
        .ok_or("pinned Rust toolchain did not report its host")?;
    require_arm_host(host)?;

    for starter in STARTERS {
        let release: Release = serde_json::from_str(starter.release)?;
        if release.toolchain != capture::TOOLCHAIN || release.target != "x86_64-unknown-linux-gnu" {
            return Err("unexpected pinned starter metadata".into());
        }
        let workspace = tempfile::tempdir()?;
        for (relative, contents) in starter.files {
            let path = workspace.path().join(relative);
            fs::create_dir_all(path.parent().ok_or("invalid pinned starter path")?)?;
            fs::write(&path, contents)?;
        }
        let args: Vec<&str> = release.run_arguments.iter().map(String::as_str).collect();
        let samples = capture::capture_all(workspace.path(), &release.package, &args)?;
        let expected_lock = starter
            .files
            .iter()
            .find_map(|(path, contents)| (*path == "Cargo.lock").then_some(*contents))
            .ok_or("missing pinned starter lockfile")?;
        if fs::read_to_string(workspace.path().join("Cargo.lock"))? != expected_lock {
            return Err(format!("{} generated a different lockfile", release.id).into());
        }
        export::verify_captures(&release.id, &release.starter, &samples)?;
        println!("{}: starter baseline matches on {ARM_TARGET}", release.id);
    }
    println!("ARM Cargo baseline only; this does not qualify the runner or enable execution.");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn probe_refuses_other_toolchain_hosts() {
        assert!(require_arm_host(ARM_TARGET).is_ok());
        assert!(require_arm_host("x86_64-unknown-linux-gnu").is_err());
        assert!(require_arm_host("aarch64-unknown-linux-musl").is_err());
    }

    #[test]
    fn pinned_starters_have_reproducible_manifests() {
        for starter in STARTERS {
            let release: Release = serde_json::from_str(starter.release).unwrap();
            assert_eq!(release.target, "x86_64-unknown-linux-gnu");
            assert_eq!(release.toolchain, capture::TOOLCHAIN);
            assert!(starter.files.iter().any(|(path, _)| *path == "Cargo.lock"));
            assert!(
                starter
                    .files
                    .iter()
                    .any(|(path, _)| *path == "challenge/Cargo.toml")
            );
            assert!(
                starter
                    .files
                    .iter()
                    .all(|(path, _)| !Path::new(path).is_absolute() && !path.contains(".."))
            );
        }
    }
}
