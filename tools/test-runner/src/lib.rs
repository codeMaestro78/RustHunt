use serde_json::Value;
use std::collections::BTreeSet;
use std::env;
use std::path::Path;
use std::process::{Command, Output};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

pub enum Baseline<'a> {
    Compiler(&'a str),
    Tests(&'a [String]),
}

pub fn cargo(manifest: &Path) -> Command {
    let mut command = Command::new(env::var_os("CARGO").unwrap_or_else(|| "cargo".into()));
    command
        .current_dir(manifest.parent().expect("manifest has a directory"))
        .arg("--color")
        .arg("never");
    command
}

/// Verify the starter state. Successful learner fixes will no longer match it.
pub fn verify(manifest: &Path, baseline: Baseline<'_>) -> Result<()> {
    let build = cargo(manifest)
        .args(["test", "--no-run", "--locked", "--message-format=json"])
        .output()?;
    let diagnostics = compiler_errors(&build, manifest)?;
    match baseline {
        Baseline::Compiler(code) => {
            if build.status.code() != Some(101) || diagnostics.as_slice() != [Some(code.to_owned())]
            {
                return Err(format!(
                    "expected one starter diagnostic ({code}), found {diagnostics:?}\n{}",
                    build_details(&build)
                )
                .into());
            }
        }
        Baseline::Tests(expected) => {
            if !build.status.success() {
                return Err(format!("tests could not build\n{}", build_details(&build)).into());
            }
            let tests = cargo(manifest)
                .args([
                    "test",
                    "--locked",
                    "--no-fail-fast",
                    "--",
                    "--format",
                    "pretty",
                ])
                .output()?;
            verify_test_output(&tests, expected)?;
        }
    }
    Ok(())
}

fn compiler_errors(output: &Output, manifest: &Path) -> Result<Vec<Option<String>>> {
    let mut errors = Vec::new();
    for line in std::str::from_utf8(&output.stdout)?.lines() {
        let message: Value = serde_json::from_str(line)?;
        let diagnostic = &message["message"];
        if message["reason"] != "compiler-message" || diagnostic["level"] != "error" {
            continue;
        }
        if message["manifest_path"].as_str().map(Path::new) != Some(manifest) {
            return Err(format!(
                "compiler error outside the challenge\n{}",
                build_details(output)
            )
            .into());
        }
        // Parallel lib and lib-test builds can emit the same diagnostic.
        let item = (
            diagnostic["code"]["code"].as_str().map(str::to_owned),
            diagnostic["spans"].clone(),
        );
        if !errors.contains(&item) {
            errors.push(item);
        }
    }
    Ok(errors.into_iter().map(|(code, _)| code).collect())
}

fn build_details(output: &Output) -> String {
    let rendered = String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|line| {
            let json: Value = serde_json::from_str(line).ok()?;
            json["message"]["rendered"].as_str().map(str::to_owned)
        })
        .collect::<String>();
    format!("{rendered}{}", String::from_utf8_lossy(&output.stderr))
}

fn verify_test_output(output: &Output, expected: &[String]) -> Result<()> {
    let stdout = std::str::from_utf8(&output.stdout)?;
    let actual: BTreeSet<_> = stdout
        .lines()
        .filter_map(|line| line.strip_prefix("test ")?.strip_suffix(" ... FAILED"))
        .collect();
    let expected: BTreeSet<_> = expected.iter().map(String::as_str).collect();
    if output.status.code() != Some(101) || actual != expected {
        return Err(format!(
            "starter tests did not report the expected failure set\n{stdout}{}",
            String::from_utf8_lossy(&output.stderr)
        )
        .into());
    }
    Ok(())
}
