use std::{
    collections::BTreeMap,
    fs,
    io::Write,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
};

use serde::Deserialize;

use crate::{Edit, MAX_EDIT_BYTES, Result, RunRequest, RunnerError};

const TOOLCHAIN: &str = "1.89.0";
const TARGET: &str = "x86_64-unknown-linux-gnu";

struct TrustedBundle {
    id: &'static str,
    slug: &'static str,
    package: &'static str,
    files: &'static [(&'static str, &'static [u8])],
}

macro_rules! bundle {
    ($id:literal, $slug:literal, $package:literal, [$($file:literal),+ $(,)?]) => {
        TrustedBundle {
            id: $id,
            slug: $slug,
            package: $package,
            files: &[
                $( ($file, include_bytes!(concat!("../../catalog/bundles/", $slug, "/", $file))), )+
            ],
        }
    };
}

const INITIAL_RELEASES: &[TrustedBundle] = &[
    bundle!(
        "fundamentals/01-variables-and-mutability",
        "01-variables-and-mutability",
        "rf-variables-and-mutability",
        [
            "release.json",
            "Cargo.toml",
            "Cargo.lock",
            "challenge/Cargo.toml",
            "challenge/src/lib.rs",
            "challenge/src/main.rs",
            "challenge/tests/integration_tests.rs",
        ]
    ),
    bundle!(
        "beginner/01-calculator",
        "01-calculator",
        "rf-calculator",
        [
            "release.json",
            "Cargo.toml",
            "Cargo.lock",
            "challenge/Cargo.toml",
            "challenge/src/lib.rs",
            "challenge/src/main.rs",
            "challenge/src/expression.rs",
            "challenge/src/arithmetic.rs",
            "challenge/tests/integration_tests.rs",
        ]
    ),
];

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Release {
    id: String,
    version: String,
    package: String,
    toolchain: String,
    target: String,
    editable: Vec<String>,
    run_arguments: Vec<String>,
}

#[derive(Debug)]
pub(crate) struct PreparedBundle {
    pub(crate) project: PathBuf,
    pub(crate) package: String,
    pub(crate) toolchain: String,
    pub(crate) run_arguments: Vec<String>,
}

fn request_release(request: &RunRequest) -> Result<(&'static TrustedBundle, Release)> {
    let expected = INITIAL_RELEASES
        .iter()
        .find(|bundle| bundle.id == request.challenge_id)
        .ok_or_else(|| RunnerError::new("challenge has no pinned runner bundle"))?;
    let bytes = expected
        .files
        .iter()
        .find(|(path, _)| *path == "release.json")
        .ok_or_else(|| RunnerError::new("missing release metadata"))?
        .1;
    let release = serde_json::from_slice::<Release>(bytes)?;
    if release.id != expected.id
        || release.version != request.version
        || release.package != expected.package
        || release.toolchain != TOOLCHAIN
        || release.target != TARGET
        || release.editable.iter().any(|file| {
            !file.starts_with("src/")
                || !expected
                    .files
                    .iter()
                    .any(|(path, _)| path.strip_prefix("challenge/") == Some(file.as_str()))
        })
    {
        return Err(RunnerError::new(
            "release metadata does not match the requested version",
        ));
    }
    validate_edits(&release.editable, &request.edits)?;
    Ok((expected, release))
}

pub(crate) fn validate_request(request: &RunRequest) -> Result<()> {
    request_release(request).map(|_| ())
}

pub(crate) fn prepare(
    bundle_root: &Path,
    scratch: &Path,
    request: &RunRequest,
) -> Result<PreparedBundle> {
    let (expected, release) = request_release(request)?;
    let root = bundle_root.join(expected.slug);
    if !bundle_root.symlink_metadata()?.file_type().is_dir()
        || !root.symlink_metadata()?.file_type().is_dir()
    {
        return Err(RunnerError::new("invalid release directory"));
    }

    for (relative, bytes) in expected.files {
        let candidate = regular_path(&root, relative)?;
        let metadata = candidate.symlink_metadata()?;
        if metadata.len() != bytes.len() as u64 || fs::read(candidate)? != *bytes {
            return Err(RunnerError::new(format!(
                "release differs from its pinned file {relative}"
            )));
        }
    }
    let edits = validate_edits(&release.editable, &request.edits)?;
    let project = scratch.join("workspace");
    fs::create_dir(&project)?;

    for (relative, original) in expected.files {
        if *relative == "release.json" {
            continue;
        }
        let contents = relative
            .strip_prefix("challenge/")
            .and_then(|name| edits.get(name))
            .map_or(*original, |content| content.as_bytes());
        let path = project.join(relative);
        fs::create_dir_all(
            path.parent()
                .ok_or_else(|| RunnerError::new("missing bundle file parent"))?,
        )?;
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(path)?;
        file.write_all(contents)?;
        file.set_permissions(fs::Permissions::from_mode(0o644))?;
    }
    for (name, content) in &edits {
        if learner_test(name) {
            let path = project.join("challenge").join(name);
            fs::create_dir_all(
                path.parent()
                    .ok_or_else(|| RunnerError::new("missing test parent"))?,
            )?;
            let mut file = fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(path)?;
            file.write_all(content.as_bytes())?;
            file.set_permissions(fs::Permissions::from_mode(0o644))?;
        }
    }
    for path in [
        project.clone(),
        project.join("challenge"),
        project.join("challenge/src"),
        project.join("challenge/tests"),
    ] {
        fs::set_permissions(path, fs::Permissions::from_mode(0o755))?;
    }

    Ok(PreparedBundle {
        project,
        package: release.package,
        toolchain: release.toolchain,
        run_arguments: release.run_arguments,
    })
}

fn regular_path(root: &Path, relative: &str) -> Result<PathBuf> {
    let mut parent = root.to_path_buf();
    let mut parts = Path::new(relative).components().peekable();
    while let Some(part) = parts.next() {
        let std::path::Component::Normal(part) = part else {
            return Err(RunnerError::new("invalid trusted bundle path"));
        };
        parent.push(part);
        let kind = parent.symlink_metadata()?.file_type();
        if parts.peek().is_some() && !kind.is_dir() || parts.peek().is_none() && !kind.is_file() {
            return Err(RunnerError::new(format!("invalid bundle file {relative}")));
        }
    }
    Ok(parent)
}

fn validate_edits<'a>(
    editable: &[String],
    edits: &'a [Edit],
) -> Result<BTreeMap<&'a str, &'a str>> {
    let mut paths = BTreeMap::new();
    let mut bytes = 0usize;
    if edits.len() > editable.len() + 16 {
        return Err(RunnerError::new("too many edited files"));
    }
    let mut learner_tests = 0;
    for edit in edits {
        if !editable.contains(&edit.path) && !learner_test(&edit.path) {
            return Err(RunnerError::new("edited path is outside the release ACL"));
        }
        if learner_test(&edit.path) {
            learner_tests += 1;
            if learner_tests > 16 {
                return Err(RunnerError::new("too many learner tests"));
            }
        }
        bytes = bytes.saturating_add(edit.content.len());
        if bytes > MAX_EDIT_BYTES {
            return Err(RunnerError::new("edits exceed the source limit"));
        }
        if paths
            .insert(edit.path.as_str(), edit.content.as_str())
            .is_some()
        {
            return Err(RunnerError::new("duplicate edited path"));
        }
    }
    Ok(paths)
}

fn learner_test(path: &str) -> bool {
    let Some(name) = path
        .strip_prefix("tests/learner_")
        .and_then(|s| s.strip_suffix(".rs"))
    else {
        return false;
    };
    !name.is_empty()
        && name.len() <= 64
        && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

#[cfg(test)]
mod tests {
    use super::*;

    fn edit(path: &str, content: &str) -> Edit {
        Edit {
            path: path.into(),
            content: content.into(),
        }
    }

    #[test]
    fn accepts_only_exact_unique_paths_within_byte_limit() {
        let editable = ["src/lib.rs".to_owned(), "src/main.rs".to_owned()];
        assert!(validate_edits(&editable, &[edit("src/lib.rs", "fn f() {}")]).is_ok());
        for path in [
            "Cargo.toml",
            "src/../src/lib.rs",
            "src//lib.rs",
            "tests/integration_tests.rs",
            "/src/lib.rs",
        ] {
            assert!(validate_edits(&editable, &[edit(path, "")]).is_err());
        }
        assert!(
            validate_edits(
                &editable,
                &[edit("src/lib.rs", "a"), edit("src/lib.rs", "b")]
            )
            .is_err()
        );
        assert!(
            validate_edits(
                &editable,
                &[edit("src/lib.rs", &"x".repeat(MAX_EDIT_BYTES + 1))]
            )
            .is_err()
        );
        assert!(
            validate_edits(
                &editable,
                &[edit("tests/learner_edge_case.rs", "#[test] fn edge() {}")]
            )
            .is_ok()
        );
        for path in [
            "tests/learner_.rs",
            "tests/learner_../evil.rs",
            "tests/learner_x/y.rs",
            "tests/learner_a-b.rs",
            "tests/integration_tests.rs",
        ] {
            assert!(validate_edits(&editable, &[edit(path, "")]).is_err());
        }
        let many: Vec<Edit> = (0..17)
            .map(|i| edit(&format!("tests/learner_{i}.rs"), ""))
            .collect();
        assert!(validate_edits(&editable, &many).is_err());
    }

    #[test]
    fn prepares_exact_files_and_rejects_symlink_or_stale_version() -> Result<()> {
        let staging = tempfile::tempdir_in(".")?;
        let release = &INITIAL_RELEASES[1];
        let root = staging.path().join(release.slug);
        for (name, content) in release.files {
            let path = root.join(name);
            fs::create_dir_all(path.parent().unwrap())?;
            fs::write(path, content)?;
        }
        let metadata: Release = serde_json::from_slice(&fs::read(root.join("release.json"))?)?;
        let mut request = RunRequest {
            challenge_id: release.id.into(),
            version: metadata.version,
            action: crate::Action::Check,
            edits: vec![
                edit("src/lib.rs", "fn edited() {}"),
                edit("tests/learner_example.rs", "#[test] fn example() {}"),
            ],
        };
        let scratch = tempfile::tempdir_in(".")?;
        let prepared = prepare(staging.path(), scratch.path(), &request)?;
        assert_eq!(
            fs::read_to_string(prepared.project.join("challenge/src/lib.rs"))?,
            "fn edited() {}"
        );
        assert_eq!(
            fs::read_to_string(prepared.project.join("challenge/tests/learner_example.rs"))?,
            "#[test] fn example() {}"
        );
        assert!(!prepared.project.join("release.json").exists());

        request.version.push('x');
        assert!(
            prepare(staging.path(), scratch.path(), &request)
                .unwrap_err()
                .to_string()
                .contains("version")
        );
        request.version.pop();
        #[cfg(unix)]
        {
            let source = root.join("challenge/src/lib.rs");
            let sibling = root.join("challenge/src/hidden.rs");
            fs::rename(&source, &sibling)?;
            std::os::unix::fs::symlink(&sibling, &source)?;
            assert!(
                prepare(staging.path(), scratch.path(), &request)
                    .unwrap_err()
                    .to_string()
                    .contains("invalid bundle file")
            );
        }
        Ok(())
    }
}
