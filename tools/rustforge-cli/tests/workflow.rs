use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

struct Sandbox(PathBuf);

impl Sandbox {
    fn new() -> Self {
        static SEQUENCE: AtomicUsize = AtomicUsize::new(0);
        let directory = std::env::temp_dir().join(format!(
            "rustforge-workflow-{}-{}",
            std::process::id(),
            SEQUENCE.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&directory).unwrap();
        Self(directory)
    }

    fn write(&self, path: &str, text: &str) {
        let path = self.0.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    fn catalog(&self) {
        self.write(
            "Cargo.toml",
            "[workspace]\nresolver = \"3\"\nmembers = [\"00-rust-fundamentals/*\"]\n",
        );
        self.write("tools/rustforge-cli/Cargo.toml", "# Workspace marker\n");
        self.challenge("01-first", "", "2");
        self.challenge("02-second", "\"fundamentals/01-first\"", "1");
    }

    fn challenge(&self, name: &str, prerequisites: &str, actual: &str) {
        let directory = format!("00-rust-fundamentals/{name}");
        self.write(
            &format!("{directory}/.rustforge/challenge.toml"),
            &format!(
                "id = \"fundamentals/{name}\"\ntitle = \"Fixture {name}\"\nlevel = \"fundamentals\"\n\
                 minutes = 10\nbugs = 1\nprerequisites = [{prerequisites}]\n\
                 concepts = [\"addition\"]\nobjectives = [\"Trace a computed total\"]\n\
                 [starter]\nkind = \"tests\"\nfailures = [\"tests::check_total\"]\n"
            ),
        );
        self.write(
            &format!("{directory}/Cargo.toml"),
            &format!(
                "[package]\nname = \"fixture-{name}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n"
            ),
        );
        self.write(
            &format!("{directory}/src/lib.rs"),
            &format!(
                "pub fn total() -> u32 {{ {actual} }}\n\
                 #[cfg(test)] mod tests {{ #[test] fn check_total() {{ assert_eq!(super::total(), 2); }} }}\n"
            ),
        );
        self.write(&format!("{directory}/README.md"), "# Fixture\n");
        self.write(&format!("{directory}/DEBUGGING_JOURNAL.md"), "# Journal\n");
        for level in 1..=3 {
            self.write(
                &format!("{directory}/hints/hint-{level}.md"),
                &format!("Hint {level} for {name}\n"),
            );
        }
    }

    fn lock_dependencies(&self) {
        let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
        let output = Command::new(cargo)
            .args(["generate-lockfile", "--offline"])
            .current_dir(&self.0)
            .output()
            .unwrap();
        success(output);
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn cli(root: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_rustforge"))
        .current_dir(root)
        .args(args)
        .output()
        .unwrap()
}

fn success(output: Output) -> String {
    assert!(
        output.status.success(),
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn learner_workflow_preserves_progress_on_failure() {
    let sandbox = Sandbox::new();
    sandbox.catalog();
    sandbox.lock_dependencies();
    let root = &sandbox.0;

    let listed = success(cli(root, &["list", "--level", "fundamentals"]));
    assert!(listed.contains("fundamentals/01-first"));
    assert!(listed.contains("fundamentals/02-second"));
    assert!(success(cli(root, &["next"])).contains("01-first"));

    let inside = root.join("00-rust-fundamentals/01-first/src");
    assert!(success(cli(&inside, &["start", "01-first"])).contains("Trace a computed total"));
    assert!(success(cli(root, &["status"])).contains("in progress  fundamentals/01-first"));
    assert_eq!(
        success(cli(root, &["hint", "01-first", "--level", "2"])),
        "Hint 2 for 01-first\n"
    );
    assert!(
        !cli(root, &["hint", "01-first", "--level", "0"])
            .status
            .success()
    );
    success(cli(root, &["check", "01-first"]));
    let invalid = cli(root, &["test", "02-second"]);
    assert_eq!(invalid.status.code(), Some(101));

    success(cli(root, &["complete", "fundamentals/01-first"]));
    success(cli(root, &["start", "01-first"]));
    assert!(success(cli(root, &["next"])).contains("02-second"));
    assert_eq!(
        cli(root, &["complete", "02-second"]).status.code(),
        Some(101)
    );
    assert!(success(cli(root, &["status"])).contains("1/2 completed"));
    assert!(success(cli(root, &["verify", "02-second"])).contains("starter failure verified"));
    assert!(!cli(root, &["verify", "01-first"]).status.success());
}

#[test]
fn catalog_rejects_cycles() {
    let sandbox = Sandbox::new();
    sandbox.catalog();
    sandbox.challenge("01-first", "\"fundamentals/02-second\"", "2");
    let output = cli(&sandbox.0, &["list"]);
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("prerequisite cycle"));
}

#[test]
fn catalog_matches_workspace_members() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap();
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let metadata = success(
        Command::new(cargo)
            .current_dir(&root)
            .args(["metadata", "--format-version", "1", "--no-deps", "--locked"])
            .output()
            .unwrap(),
    );
    let metadata: serde_json::Value = serde_json::from_str(&metadata).unwrap();
    let expected: BTreeSet<_> = metadata["packages"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|package| {
            let manifest = Path::new(package["manifest_path"].as_str().unwrap())
                .canonicalize()
                .unwrap();
            let relative = manifest.strip_prefix(&root).unwrap();
            if relative.starts_with("tools") {
                return None;
            }
            let challenge = manifest.with_file_name(".rustforge").join("challenge.toml");
            let contents = fs::read_to_string(&challenge)
                .unwrap_or_else(|error| panic!("{}: {error}", challenge.display()));
            let challenge: toml::Value = toml::from_str(&contents).unwrap();
            Some(challenge["id"].as_str().unwrap().to_owned())
        })
        .collect();

    let output = success(cli(&root, &["list"]));
    let listed: BTreeSet<_> = output
        .lines()
        .map(|line| line.split_whitespace().next().unwrap().to_owned())
        .collect();
    assert_eq!(listed, expected);
}
