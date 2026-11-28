use std::{collections::BTreeMap, fs, path::Path, process::Command};

use serde::Serialize;
use serde_json::Value;

use crate::Result;

pub const TOOLCHAIN: &str = "1.89.0";

#[derive(Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Action {
    Check,
    Run,
    Test,
}

impl Action {
    pub const ALL: [Self; 3] = [Self::Check, Self::Run, Self::Test];

    pub fn name(self) -> &'static str {
        match self {
            Self::Check => "check",
            Self::Run => "run",
            Self::Test => "test",
        }
    }
}

#[derive(Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Diagnostic {
    pub path: String,
    line: usize,
    column: usize,
    end_line: usize,
    end_column: usize,
    message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
}

#[derive(Clone, Serialize)]
pub struct Case {
    pub name: String,
    pub status: &'static str,
}

#[derive(Clone, Serialize)]
pub struct Sample {
    action: Action,
    pub status: &'static str,
    pub output: String,
    pub diagnostics: Vec<Diagnostic>,
    pub tests: Vec<Case>,
}

pub fn cargo(directory: &Path) -> Command {
    let mut command = Command::new("cargo");
    command
        .arg(format!("+{TOOLCHAIN}"))
        .current_dir(directory)
        .env("CARGO_TERM_COLOR", "never")
        .env("CARGO_TARGET_DIR", directory.join("target"))
        .env_remove("CARGO_BUILD_TARGET")
        .env_remove("RUSTUP_TOOLCHAIN")
        .env_remove("RUSTFLAGS")
        .env_remove("CARGO_ENCODED_RUSTFLAGS")
        .env_remove("RUSTC")
        .env_remove("RUSTC_WRAPPER")
        .env_remove("RUSTC_WORKSPACE_WRAPPER");
    command
}

pub fn capture_all(
    workspace: &Path,
    package: &str,
    run_args: &[&str],
) -> Result<BTreeMap<&'static str, Sample>> {
    let lockfile = cargo(workspace)
        .args(["generate-lockfile", "--offline"])
        .output()?;
    if !lockfile.status.success() {
        return Err(format!(
            "Cargo lockfile failed: {}",
            String::from_utf8_lossy(&lockfile.stderr)
        )
        .into());
    }

    Action::ALL
        .into_iter()
        .map(|action| {
            capture(workspace, package, action, run_args).map(|sample| (action.name(), sample))
        })
        .collect()
}

fn capture(workspace: &Path, package: &str, action: Action, run_args: &[&str]) -> Result<Sample> {
    let mut command = cargo(workspace);
    command.args([
        action.name(),
        "--locked",
        "--offline",
        "--message-format=json",
        "-p",
        package,
    ]);
    match action {
        Action::Test => {
            command.args(["--no-fail-fast", "--", "--test-threads=1"]);
        }
        Action::Run if !run_args.is_empty() => {
            command.arg("--").args(run_args);
        }
        _ => {}
    }
    let result = command.output()?;
    let mut output = String::new();
    let mut diagnostics = Vec::new();
    let mut tests = Vec::new();
    let mut compile_error = false;
    for line in std::str::from_utf8(&result.stdout)?.lines() {
        let json = serde_json::from_str::<Value>(line).ok();
        if let Some(value) = json.as_ref().filter(|value| value["reason"].is_string()) {
            if value["reason"] == "compiler-message" {
                let message = &value["message"];
                if let Some(rendered) = message["rendered"].as_str() {
                    output.push_str(rendered);
                }
                if message["level"] == "error" {
                    compile_error = true;
                }
                let report = match message["level"].as_str() {
                    Some("error" | "warning") => message,
                    _ => continue,
                };
                for span in report["spans"].as_array().into_iter().flatten() {
                    if span["is_primary"] != true {
                        continue;
                    }
                    let Some(relative) = span["file_name"]
                        .as_str()
                        .and_then(|name| name.strip_prefix("challenge/"))
                    else {
                        continue;
                    };
                    let source = fs::read_to_string(workspace.join("challenge").join(relative))?;
                    let start = span["byte_start"].as_u64().ok_or("missing byte_start")? as usize;
                    let end = span["byte_end"].as_u64().ok_or("missing byte_end")? as usize;
                    let (line, column) = editor_position(&source, start)?;
                    let (end_line, end_column) = editor_position(&source, end)?;
                    let diagnostic = Diagnostic {
                        path: relative.into(),
                        line,
                        column,
                        end_line,
                        end_column,
                        message: report["message"].as_str().unwrap_or_default().into(),
                        code: report["code"]["code"].as_str().map(str::to_owned),
                    };
                    if !diagnostics.contains(&diagnostic) {
                        diagnostics.push(diagnostic);
                    }
                }
            }
        } else {
            if action == Action::Test
                && let Some((name, status)) = line
                    .strip_prefix("test ")
                    .and_then(|line| line.rsplit_once(" ... "))
            {
                let state = match status {
                    "ok" => Some("passed"),
                    "FAILED" => Some("failed"),
                    value if value.starts_with("ignored") => Some("ignored"),
                    _ => None,
                };
                if let Some(status) = state {
                    tests.push(Case {
                        name: name.into(),
                        status,
                    });
                }
            }
            output.push_str(line);
            output.push('\n');
        }
    }

    for line in std::str::from_utf8(&result.stderr)?.lines() {
        let line = line.trim_start();
        if line.starts_with("Finished ")
            && let Some((summary, _)) = line.rsplit_once(" in ")
        {
            output.push_str(summary);
            output.push('\n');
            continue;
        }
        // Cargo progress lines include absolute target paths, cache state, and timings.
        if !(line.starts_with("Compiling ")
            || line.starts_with("Checking ")
            || line.starts_with("Finished ")
            || line.starts_with("Running ")
            || line == "warning: build failed, waiting for other jobs to finish..."
            || line == "Blocking waiting for file lock on package cache"
            || line == "Blocking waiting for file lock on build directory")
        {
            output.push_str(line);
            output.push('\n');
        }
    }

    let status = if result.status.success() {
        "passed"
    } else if compile_error {
        "compile_error"
    } else if action == Action::Test && tests.iter().any(|test| test.status == "failed") {
        "test_failure"
    } else {
        return Err(format!(
            "unexpected {} result for {package}: {output}",
            action.name()
        )
        .into());
    };
    let output = normalize_output(&output);
    Ok(Sample {
        action,
        status,
        output,
        diagnostics,
        tests,
    })
}

fn normalize_output(output: &str) -> String {
    output
        .lines()
        .map(|line| {
            if line.starts_with("test result:")
                && let Some((before, _)) = line.split_once("; finished in ")
            {
                return before.to_owned();
            }
            line.replace("challenge/src/", "src/")
                .replace("challenge/tests/", "tests/")
        })
        .collect::<Vec<_>>()
        .join("\n")
        .trim()
        .to_owned()
}

fn editor_position(source: &str, offset: usize) -> Result<(usize, usize)> {
    let prefix = source
        .get(..offset)
        .ok_or("diagnostic span splits a UTF-8 character")?;
    let line = prefix.bytes().filter(|byte| *byte == b'\n').count() + 1;
    let tail = prefix.rsplit('\n').next().unwrap_or_default();
    Ok((line, tail.trim_end_matches('\r').encode_utf16().count() + 1))
}

#[cfg(test)]
mod tests {
    use super::editor_position;

    #[test]
    fn maps_unicode_and_crlf_to_editor_coordinates() {
        let source = "abc\r\n❤️🙂é";
        assert_eq!(editor_position(source, 5).unwrap(), (2, 1));
        assert_eq!(editor_position(source, 15).unwrap(), (2, 5));
        assert!(editor_position(source, 6).is_err());
    }
}
