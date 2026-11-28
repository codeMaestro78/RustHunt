use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::{Result, allowlist, capture};

const LEVELS: [(&str, &str); 6] = [
    ("fundamentals", "00-rust-fundamentals"),
    ("beginner", "01-beginner-projects"),
    ("intermediate", "02-intermediate-projects"),
    ("advanced", "03-advanced-projects"),
    ("expert", "04-expert-projects"),
    ("bug-hunting", "05-bug-hunting-challenges"),
];

struct InitialRelease {
    id: &'static str,
    files: &'static [&'static str],
    run: &'static [&'static str],
    default: &'static str,
}

const INITIAL_RELEASES: [InitialRelease; 2] = [
    InitialRelease {
        id: "fundamentals/01-variables-and-mutability",
        files: &[
            "Cargo.toml",
            "src/main.rs",
            "src/lib.rs",
            "tests/integration_tests.rs",
        ],
        run: &[],
        default: "check",
    },
    InitialRelease {
        id: "beginner/01-calculator",
        files: &[
            "Cargo.toml",
            "src/main.rs",
            "src/lib.rs",
            "src/arithmetic.rs",
            "src/expression.rs",
            "tests/integration_tests.rs",
        ],
        run: &["30 - 12"],
        default: "test",
    },
];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Metadata {
    id: String,
    title: String,
    level: String,
    minutes: u16,
    bugs: u16,
    concepts: Vec<String>,
    objectives: Vec<String>,
    prerequisites: Vec<String>,
    starter: Starter,
}

#[derive(Deserialize, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub(crate) enum Starter {
    Compiler { code: String },
    Tests { failures: Vec<String> },
}

impl Starter {
    fn kind(&self) -> &'static str {
        match self {
            Self::Compiler { .. } => "compiler",
            Self::Tests { .. } => "tests",
        }
    }
}

struct Entry {
    directory: PathBuf,
    metadata: Metadata,
    brief: String,
}

#[derive(Serialize)]
struct Challenge<'a> {
    id: &'a str,
    title: &'a str,
    level: &'a str,
    minutes: u16,
    concepts: &'a [String],
    objectives: &'a [String],
    prerequisites: &'a [String],
    kind: &'static str,
    available: bool,
    #[serde(rename = "workspaceAvailable")]
    workspace_available: bool,
    #[serde(rename = "executionAvailable")]
    execution_available: bool,
    brief: &'a str,
}

#[derive(Serialize)]
pub struct WorkspaceFile {
    path: String,
    content: String,
    editable: bool,
}

#[derive(Serialize)]
struct Preview {
    version: String,
    files: Vec<WorkspaceFile>,
    sample: Option<capture::Sample>,
    samples: BTreeMap<&'static str, capture::Sample>,
    hints: Vec<String>,
}

#[derive(Serialize)]
struct Catalog<'a> {
    challenges: Vec<Challenge<'a>>,
    previews: BTreeMap<String, Preview>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Release<'a> {
    id: &'a str,
    version: &'a str,
    package: &'a str,
    toolchain: &'static str,
    target: &'static str,
    editable: Vec<&'a str>,
    run_arguments: &'a [&'a str],
    starter: &'a Starter,
}

pub fn generate(root: &Path, check: bool) -> Result<()> {
    if !cfg!(all(
        target_os = "linux",
        target_arch = "x86_64",
        target_env = "gnu"
    )) {
        return Err("starter captures require x86_64-unknown-linux-gnu".into());
    }
    let entries = load_catalog(root)?;
    validate_graph(&entries)?;
    let mut previews = BTreeMap::new();
    for (id, extras) in allowlist::WORKSPACES {
        let entry = entries
            .iter()
            .find(|entry| entry.metadata.id == *id)
            .ok_or_else(|| format!("missing reviewed challenge {id}"))?;
        let preview = match INITIAL_RELEASES.iter().find(|release| release.id == *id) {
            Some(release) => export_challenge(root, entry, release, check)?,
            None => export_workspace(root, entry, extras)?,
        };
        if previews.insert((*id).to_owned(), preview).is_some() {
            return Err(format!("duplicate reviewed challenge {id}").into());
        }
    }
    let catalog = Catalog {
        challenges: entries
            .iter()
            .map(|entry| {
                let metadata = &entry.metadata;
                Challenge {
                    id: &metadata.id,
                    title: &metadata.title,
                    level: &metadata.level,
                    minutes: metadata.minutes,
                    concepts: &metadata.concepts,
                    objectives: &metadata.objectives,
                    prerequisites: &metadata.prerequisites,
                    kind: metadata.starter.kind(),
                    available: INITIAL_RELEASES
                        .iter()
                        .any(|release| release.id == metadata.id),
                    workspace_available: previews.contains_key(metadata.id.as_str()),
                    execution_available: false,
                    brief: &entry.brief,
                }
            })
            .collect(),
        previews,
    };
    output_resource(
        &root.join("web/src/generated/catalog.json"),
        &json(&catalog)?,
        check,
    )?;
    println!(
        "Validated {} challenge briefs and {} browser workspaces ({} recorded starters)",
        entries.len(),
        catalog.previews.len(),
        INITIAL_RELEASES.len()
    );
    Ok(())
}

fn load_catalog(root: &Path) -> Result<Vec<Entry>> {
    let mut entries = Vec::new();
    for (level, path) in LEVELS {
        let mut directories =
            fs::read_dir(root.join(path))?.collect::<std::io::Result<Vec<_>>>()?;
        directories.sort_by_key(|entry| entry.file_name());
        for directory in directories {
            if !directory.file_type()?.is_dir() {
                continue;
            }
            let directory = directory.path();
            let metadata: Metadata =
                toml::from_str(&read_file(&directory, ".rustforge/challenge.toml")?)?;
            let brief = read_file(&directory, "README.md")?;
            let slug = directory
                .file_name()
                .and_then(|part| part.to_str())
                .ok_or("invalid challenge directory")?;
            let valid_starter = match &metadata.starter {
                Starter::Compiler { code } => {
                    code.len() == 5
                        && code.starts_with('E')
                        && code.as_bytes()[1..].iter().all(u8::is_ascii_digit)
                }
                Starter::Tests { failures } => {
                    !failures.is_empty() && failures.iter().all(|name| !name.trim().is_empty())
                }
            };
            if metadata.level != level
                || metadata.id != format!("{level}/{slug}")
                || slug.is_empty()
                || !slug
                    .bytes()
                    .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
                || metadata.minutes == 0
                || metadata.bugs == 0
                || metadata.title.trim().is_empty()
                || brief.trim().is_empty()
                || metadata.concepts.is_empty()
                || metadata.objectives.is_empty()
                || !valid_starter
            {
                return Err(format!("invalid catalog data in {}", directory.display()).into());
            }
            entries.push(Entry {
                directory,
                metadata,
                brief,
            });
        }
    }
    Ok(entries)
}

fn validate_graph(entries: &[Entry]) -> Result<()> {
    fn visit<'a>(
        id: &'a str,
        by_id: &BTreeMap<&'a str, &'a [String]>,
        visiting: &mut BTreeSet<&'a str>,
        done: &mut BTreeSet<&'a str>,
    ) -> Result<()> {
        if done.contains(id) {
            return Ok(());
        }
        if !visiting.insert(id) {
            return Err(format!("prerequisite cycle at {id}").into());
        }
        let requirements = by_id
            .get(id)
            .ok_or_else(|| format!("missing prerequisite {id}"))?;
        for prerequisite in *requirements {
            visit(prerequisite, by_id, visiting, done)?;
        }
        visiting.remove(id);
        done.insert(id);
        Ok(())
    }

    let by_id: BTreeMap<_, _> = entries
        .iter()
        .map(|entry| {
            (
                entry.metadata.id.as_str(),
                entry.metadata.prerequisites.as_slice(),
            )
        })
        .collect();
    if by_id.len() != entries.len() {
        return Err("duplicate challenge identifier".into());
    }
    let mut done = BTreeSet::new();
    let mut visiting = BTreeSet::new();
    for id in by_id.keys() {
        visit(id, &by_id, &mut visiting, &mut done)?;
    }
    Ok(())
}

fn export_challenge(
    root: &Path,
    entry: &Entry,
    release: &InitialRelease,
    check: bool,
) -> Result<Preview> {
    let workspace = tempfile::tempdir_in(root.join("platform/catalog/target"))?;
    let workspace_path = workspace.path();
    let root_manifest: toml::Value = toml::from_str(&read_file(root, "Cargo.toml")?)?;
    let workspace_package = root_manifest
        .get("workspace")
        .and_then(|workspace| workspace.get("package"))
        .and_then(toml::Value::as_table)
        .ok_or("missing workspace package")?;
    let workspace_manifest = format!(
        "[workspace]\nresolver = \"3\"\nmembers = [\"challenge\"]\n\n[workspace.package]\n{}",
        toml::to_string(workspace_package)?,
    );
    let mut bundle_files = BTreeMap::new();
    bundle_files.insert("Cargo.toml".to_owned(), workspace_manifest);
    let mut files = Vec::new();
    for &path in release.files {
        let content = read_file(&entry.directory, path)?;
        bundle_files.insert(format!("challenge/{path}"), content.clone());
        files.push(WorkspaceFile {
            editable: path.starts_with("src/"),
            path: path.into(),
            content,
        });
    }
    for (path, content) in &bundle_files {
        output_resource(&workspace_path.join(path), content, false)?;
    }
    let challenge_manifest: toml::Value = toml::from_str(
        bundle_files
            .get("challenge/Cargo.toml")
            .ok_or("missing bundle member manifest")?,
    )?;
    let sections = challenge_manifest
        .as_table()
        .ok_or("invalid challenge manifest")?;
    let manifest_package = sections
        .get("package")
        .ok_or("missing package manifest section")?;
    if sections.len() != 1 || manifest_package.get("build").is_some() {
        return Err(
            "the first release accepts dependency-free packages without custom build scripts"
                .into(),
        );
    }
    let package = manifest_package
        .get("name")
        .and_then(toml::Value::as_str)
        .ok_or("missing package name")?;
    let samples = capture::capture_all(workspace_path, package, release.run)?;
    let sample = samples
        .get(release.default)
        .ok_or("missing default capture")?;
    verify_captures(&entry.metadata.id, &entry.metadata.starter, &samples)?;
    let lockfile = read_file(workspace_path, "Cargo.lock")?;
    // These two packages intentionally have no dependencies, so their exported lock must
    // preserve the exact member version and contain no unqualified dependency source.
    let locked: toml::Value = toml::from_str(&lockfile)?;
    let locked_packages = locked
        .get("package")
        .and_then(toml::Value::as_array)
        .ok_or("missing lockfile package")?;
    let root_lock: toml::Value = toml::from_str(&read_file(root, "Cargo.lock")?)?;
    let original = root_lock
        .get("package")
        .and_then(toml::Value::as_array)
        .and_then(|packages| {
            packages
                .iter()
                .find(|entry| entry.get("name").and_then(toml::Value::as_str) == Some(package))
        })
        .ok_or("workspace lockfile lacks selected package")?;
    if locked_packages.as_slice() != std::slice::from_ref(original) {
        return Err(
            format!("standalone lockfile does not match {package} in the root lockfile").into(),
        );
    }
    bundle_files.insert("Cargo.lock".into(), lockfile);

    let hints = ["hints/hint-1.md", "hints/hint-2.md", "hints/hint-3.md"]
        .into_iter()
        .map(|name| read_file(&entry.directory, name))
        .collect::<Result<Vec<_>>>()?;
    let mut digest = Sha256::new();
    let hash_inputs = [
        ("README.md".into(), entry.brief.clone()),
        (
            ".rustforge/challenge.toml".into(),
            read_file(&entry.directory, ".rustforge/challenge.toml")?,
        ),
        ("#toolchain".into(), capture::TOOLCHAIN.into()),
        ("#arguments".into(), serde_json::to_string(release.run)?),
        ("#paths".into(), serde_json::to_string(release.files)?),
    ];
    for (path, contents) in bundle_files
        .iter()
        .chain(hash_inputs.iter().map(|(a, b)| (a, b)))
    {
        digest.update((path.len() as u64).to_be_bytes());
        digest.update(path.as_bytes());
        digest.update((contents.len() as u64).to_be_bytes());
        digest.update(contents.as_bytes());
    }
    for hint in &hints {
        digest.update((hint.len() as u64).to_be_bytes());
        digest.update(hint.as_bytes());
    }
    let version = format!("{:x}", digest.finalize());
    let manifest = Release {
        id: release.id,
        version: &version,
        package,
        toolchain: capture::TOOLCHAIN,
        target: "x86_64-unknown-linux-gnu",
        editable: files
            .iter()
            .filter(|file| file.editable)
            .map(|file| file.path.as_str())
            .collect(),
        run_arguments: release.run,
        starter: &entry.metadata.starter,
    };
    bundle_files.insert("release.json".into(), json(&manifest)?);
    let slug = release
        .id
        .split_once('/')
        .ok_or("missing challenge level")?
        .1;
    let bundle_path = root.join("platform/catalog/bundles").join(slug);
    for (path, contents) in bundle_files {
        output_resource(&bundle_path.join(path), &contents, check)?;
    }

    Ok(Preview {
        version,
        files,
        sample: Some(sample.clone()),
        samples,
        hints,
    })
}

fn export_workspace(root: &Path, entry: &Entry, extras: &[&str]) -> Result<Preview> {
    let mut files = Vec::new();
    let mut seen = BTreeSet::new();
    for path in allowlist::COMMON_FILES.iter().chain(extras.iter()) {
        if !seen.insert(*path)
            || !(matches!(*path, "Cargo.toml" | "tests/integration_tests.rs")
                || path.starts_with("src/") && path.ends_with(".rs")
                || path.starts_with("fixtures/"))
            || Path::new(path)
                .components()
                .any(|component| !matches!(component, std::path::Component::Normal(_)))
        {
            return Err(format!("invalid reviewed path {path}").into());
        }
        files.push(WorkspaceFile {
            path: (*path).into(),
            content: read_file(&entry.directory, path)?,
            editable: path.starts_with("src/"),
        });
    }
    let hints = ["hints/hint-1.md", "hints/hint-2.md", "hints/hint-3.md"]
        .into_iter()
        .map(|name| read_file(&entry.directory, name))
        .collect::<Result<Vec<_>>>()?;

    // Domain separation keeps these content-only versions distinct from the
    // qualified starter bundle versions, which include captured runner inputs.
    let mut digest = Sha256::new();
    let mut hash_part = |name: &str, content: &str| {
        digest.update((name.len() as u64).to_be_bytes());
        digest.update(name.as_bytes());
        digest.update((content.len() as u64).to_be_bytes());
        digest.update(content.as_bytes());
    };
    hash_part("#format", "rustforge-browser-workspace-v1");
    hash_part("#id", &entry.metadata.id);
    hash_part("README.md", &entry.brief);
    hash_part(
        ".rustforge/challenge.toml",
        &read_file(&entry.directory, ".rustforge/challenge.toml")?,
    );
    hash_part("#workspace-manifest", &read_file(root, "Cargo.toml")?);
    hash_part("#workspace-lockfile", &read_file(root, "Cargo.lock")?);
    for file in &files {
        hash_part(&file.path, &file.content);
    }
    for (index, hint) in hints.iter().enumerate() {
        hash_part(&format!("hint-{index}"), hint);
    }
    Ok(Preview {
        version: format!("{:x}", digest.finalize()),
        files,
        sample: None,
        samples: BTreeMap::new(),
        hints,
    })
}

pub(crate) fn verify_captures(
    id: &str,
    starter: &Starter,
    samples: &BTreeMap<&str, capture::Sample>,
) -> Result<()> {
    let expected = match starter {
        Starter::Compiler { code } => samples.values().all(|sample| {
            sample.status == "compile_error"
                && sample
                    .diagnostics
                    .iter()
                    .any(|diagnostic| diagnostic.code.as_ref() == Some(code))
                && sample.tests.is_empty()
        }),
        Starter::Tests { failures } => {
            let test = &samples["test"];
            let expected: BTreeSet<_> = failures.iter().map(String::as_str).collect();
            let actual: BTreeSet<_> = test
                .tests
                .iter()
                .filter(|row| row.status == "failed")
                .map(|row| row.name.as_str())
                .collect();
            samples["check"].status == "passed"
                && samples["run"].status == "passed"
                && test.status == "test_failure"
                && actual == expected
        }
    };
    if !expected {
        let actual = samples
            .iter()
            .map(|(action, sample)| format!("{action}: {}\n{}", sample.status, sample.output))
            .collect::<Vec<_>>();
        return Err(format!(
            "{} does not match its starter baseline\n{}",
            id,
            actual.join("\n")
        )
        .into());
    }
    Ok(())
}

fn read_file(directory: &Path, relative: &str) -> Result<String> {
    let path = directory.join(relative);
    let real = path.canonicalize()?;
    if !real.starts_with(directory.canonicalize()?) || !path.symlink_metadata()?.is_file() {
        return Err(format!("unapproved regular file {}", path.display()).into());
    }
    Ok(fs::read_to_string(path)?)
}

fn output_resource(path: &Path, contents: &str, check: bool) -> Result<()> {
    if check {
        if fs::read_to_string(path)? != contents {
            return Err(format!("stale generated resource {}", path.display()).into());
        }
        return Ok(());
    }
    fs::create_dir_all(path.parent().ok_or("missing parent directory")?)?;
    fs::write(path, contents)?;
    Ok(())
}

fn json(value: &impl Serialize) -> Result<String> {
    Ok(serde_json::to_string_pretty(value)? + "\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .canonicalize()
            .unwrap()
    }

    fn public_tree(directory: &Path, relative: &str, paths: &mut BTreeSet<String>) {
        let path = directory.join(relative);
        if !path.exists() {
            return;
        }
        for item in fs::read_dir(path).unwrap() {
            let item = item.unwrap();
            let name = format!("{relative}/{}", item.file_name().to_str().unwrap());
            if item.file_type().unwrap().is_dir() {
                public_tree(directory, &name, paths);
            } else {
                assert!(
                    item.file_type().unwrap().is_file(),
                    "not a regular file: {name}"
                );
                paths.insert(name);
            }
        }
    }

    #[test]
    fn reviewed_workspaces_match_public_curriculum() {
        let root = root();
        let entries = load_catalog(&root).unwrap();
        validate_graph(&entries).unwrap();
        let ids: BTreeSet<_> = allowlist::WORKSPACES.iter().map(|(id, _)| *id).collect();
        assert_eq!(ids.len(), allowlist::WORKSPACES.len());
        assert_eq!(
            ids,
            entries
                .iter()
                .map(|entry| entry.metadata.id.as_str())
                .collect()
        );

        for entry in &entries {
            let extras = allowlist::WORKSPACES
                .iter()
                .find(|(id, _)| *id == entry.metadata.id)
                .unwrap()
                .1;
            let preview = export_workspace(&root, entry, extras).unwrap();
            let mut expected = BTreeSet::from(["Cargo.toml".to_owned()]);
            for directory in ["src", "tests", "fixtures"] {
                public_tree(&entry.directory, directory, &mut expected);
            }
            let actual: BTreeSet<_> = preview.files.iter().map(|file| file.path.clone()).collect();
            assert_eq!(actual, expected, "{}", entry.metadata.id);
            for file in &preview.files {
                assert_eq!(
                    file.content,
                    read_file(&entry.directory, &file.path).unwrap()
                );
                assert_eq!(file.editable, file.path.starts_with("src/"));
            }
            assert_eq!(preview.hints.len(), 3);
            assert!(preview.sample.is_none());
            assert!(preview.samples.is_empty());
            assert_eq!(
                preview.version,
                export_workspace(&root, entry, extras).unwrap().version
            );
        }
    }

    #[test]
    fn versions_follow_visible_data_and_reject_unreviewed_paths() {
        let root = root();
        let mut entries = load_catalog(&root).unwrap();
        let entry = entries
            .iter_mut()
            .find(|entry| entry.metadata.id == "fundamentals/06-borrowing")
            .unwrap();
        let version = export_workspace(&root, entry, &[]).unwrap().version;
        entry.brief.push_str("\nchanged brief");
        assert_ne!(
            version,
            export_workspace(&root, entry, &[]).unwrap().version
        );
        for path in [
            "../README.md",
            "DEBUGGING_JOURNAL.md",
            "src/../README.md",
            "Cargo.toml",
        ] {
            assert!(export_workspace(&root, entry, &[path]).is_err(), "{path}");
        }
    }

    #[test]
    fn recorded_files_match_reviewed_paths() {
        for release in INITIAL_RELEASES {
            let extras = allowlist::WORKSPACES
                .iter()
                .find(|(id, _)| *id == release.id)
                .unwrap()
                .1;
            let listed: BTreeSet<_> = allowlist::COMMON_FILES
                .iter()
                .chain(extras.iter())
                .copied()
                .collect();
            assert_eq!(listed, release.files.iter().copied().collect());
        }
    }
}
