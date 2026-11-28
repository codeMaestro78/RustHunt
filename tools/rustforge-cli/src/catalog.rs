use crate::Result;
use rustforge_test_runner::Baseline;
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

const LEVELS: [(&str, &str); 6] = [
    ("fundamentals", "00-rust-fundamentals"),
    ("beginner", "01-beginner-projects"),
    ("intermediate", "02-intermediate-projects"),
    ("advanced", "03-advanced-projects"),
    ("expert", "04-expert-projects"),
    ("bug-hunting", "05-bug-hunting-challenges"),
];

pub fn workspace() -> Result<PathBuf> {
    let current = std::env::current_dir()?;
    for directory in current.ancestors() {
        if directory.join("Cargo.toml").is_file()
            && directory.join("tools/rustforge-cli/Cargo.toml").is_file()
        {
            return Ok(directory.to_path_buf());
        }
    }
    Err("run rustforge from inside the RustForge workspace".into())
}

pub fn valid_level(level: &str) -> bool {
    LEVELS.iter().any(|(name, _)| name == &level)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Challenge {
    pub id: String,
    pub title: String,
    pub level: String,
    pub minutes: u16,
    pub bugs: u16,
    pub prerequisites: Vec<String>,
    pub concepts: Vec<String>,
    pub objectives: Vec<String>,
    starter: Starter,
    #[serde(skip)]
    pub directory: PathBuf,
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
enum Starter {
    Compiler { code: String },
    Tests { failures: Vec<String> },
}

impl Challenge {
    pub fn baseline(&self) -> Baseline<'_> {
        match &self.starter {
            Starter::Compiler { code } => Baseline::Compiler(code),
            Starter::Tests { failures } => Baseline::Tests(failures),
        }
    }

    pub fn manifest(&self) -> PathBuf {
        self.directory.join("Cargo.toml")
    }

    pub fn hint(&self, level: u8) -> PathBuf {
        self.directory
            .join("hints")
            .join(format!("hint-{level}.md"))
    }
}

pub fn load(root: &Path) -> Result<Vec<Challenge>> {
    let mut challenges = Vec::new();
    for (level, directory) in LEVELS {
        let directory = root.join(directory);
        if directory.is_dir() {
            discover(&directory, level, &mut challenges)?;
        }
    }
    if challenges.is_empty() {
        return Err("no challenges found in the workspace".into());
    }
    challenges.sort_by_key(|challenge| {
        let level = LEVELS
            .iter()
            .position(|(level, _)| *level == challenge.level);
        (level, challenge.id.clone())
    });
    let mut catalog = BTreeMap::new();
    for challenge in &challenges {
        if catalog.insert(challenge.id.as_str(), challenge).is_some() {
            return Err(format!("duplicate challenge ID {}", challenge.id).into());
        }
    }
    let mut visited = BTreeSet::new();
    for id in catalog.keys() {
        validate_dependencies(id, &catalog, &mut visited, &mut BTreeSet::new())?;
    }
    Ok(challenges)
}

fn discover(directory: &Path, level: &str, challenges: &mut Vec<Challenge>) -> Result<()> {
    let path = directory.join(".rustforge/challenge.toml");
    if path.is_file() {
        let mut challenge: Challenge = toml::from_str(&fs::read_to_string(&path)?)
            .map_err(|error| format!("{}\n{error}", path.display()))?;
        challenge.directory = directory.to_path_buf();
        validate(&challenge, level)?;
        challenges.push(challenge);
        return Ok(());
    }

    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        if entry.file_type()?.is_dir()
            && !entry.file_name().to_string_lossy().starts_with('.')
            && entry.file_name() != "target"
        {
            discover(&entry.path(), level, challenges)?;
        }
    }
    Ok(())
}

fn validate(challenge: &Challenge, level: &str) -> Result<()> {
    let name = challenge
        .directory
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("");
    let nonempty =
        |items: &[String]| !items.is_empty() && items.iter().all(|item| !item.trim().is_empty());
    let valid_starter = match &challenge.starter {
        Starter::Compiler { code } => {
            code.len() == 5
                && code.starts_with('E')
                && code.as_bytes()[1..].iter().all(u8::is_ascii_digit)
        }
        Starter::Tests { failures } => {
            nonempty(failures) && failures.iter().collect::<BTreeSet<_>>().len() == failures.len()
        }
    };
    if challenge.id != format!("{level}/{name}")
        || challenge.level != level
        || challenge.title.trim().is_empty()
        || challenge.minutes == 0
        || challenge.bugs == 0
        || !nonempty(&challenge.concepts)
        || !nonempty(&challenge.objectives)
        || !valid_starter
    {
        return Err(format!(
            "invalid challenge metadata in {}",
            challenge.directory.display()
        )
        .into());
    }

    for path in [
        challenge.manifest(),
        challenge.directory.join("README.md"),
        challenge.directory.join("DEBUGGING_JOURNAL.md"),
        challenge.hint(1),
        challenge.hint(2),
        challenge.hint(3),
    ] {
        if !path.is_file() || fs::read_to_string(&path)?.trim().is_empty() {
            return Err(format!("missing or empty challenge file {}", path.display()).into());
        }
    }
    Ok(())
}

fn validate_dependencies<'a>(
    id: &'a str,
    catalog: &BTreeMap<&'a str, &'a Challenge>,
    visited: &mut BTreeSet<&'a str>,
    visiting: &mut BTreeSet<&'a str>,
) -> Result<()> {
    if visited.contains(id) {
        return Ok(());
    }
    if !visiting.insert(id) {
        return Err(format!("prerequisite cycle at {id}").into());
    }
    let challenge = catalog
        .get(id)
        .ok_or_else(|| format!("unknown prerequisite {id}"))?;
    for prerequisite in &challenge.prerequisites {
        validate_dependencies(prerequisite, catalog, visited, visiting)?;
    }
    visiting.remove(id);
    visited.insert(id);
    Ok(())
}

pub fn find<'a>(challenges: &'a [Challenge], id: &str) -> Result<&'a Challenge> {
    if let Some(challenge) = challenges.iter().find(|challenge| challenge.id == id) {
        return Ok(challenge);
    }
    let mut matches = challenges.iter().filter(|challenge| {
        challenge
            .id
            .rsplit_once('/')
            .is_some_and(|(_, name)| name == id)
    });
    let found = matches
        .next()
        .ok_or_else(|| format!("unknown challenge {id}"))?;
    if matches.next().is_some() {
        return Err(
            format!("ambiguous challenge {id}. Use its full ID from rustforge list.").into(),
        );
    }
    Ok(found)
}
