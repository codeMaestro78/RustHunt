use crate::Result;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::Write;
use std::path::Path;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum State {
    InProgress,
    Completed,
}

#[derive(Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Progress {
    challenges: BTreeMap<String, State>,
}

impl Progress {
    pub fn load(root: &Path) -> Result<Self> {
        let path = root.join(".rustforge/progress.json");
        match fs::read_to_string(&path) {
            Ok(json) => serde_json::from_str(&json)
                .map_err(|error| format!("could not read {}\n{error}", path.display()).into()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(error) => Err(error.into()),
        }
    }

    pub fn get(&self, id: &str) -> Option<State> {
        self.challenges.get(id).copied()
    }

    pub fn record(root: &Path, id: &str, state: State) -> Result<()> {
        let directory = root.join(".rustforge");
        fs::create_dir_all(&directory)?;
        let lock = File::options()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(directory.join("progress.lock"))?;
        lock.lock()?;

        let mut progress = Self::load(root)?;
        if progress.get(id) == Some(State::Completed) && state == State::InProgress {
            return Ok(());
        }
        progress.challenges.insert(id.to_owned(), state);
        let temporary = directory.join("progress.json.tmp");
        {
            let mut file = File::create(&temporary)?;
            serde_json::to_writer_pretty(&mut file, &progress)?;
            writeln!(file)?;
            file.sync_all()?;
        }
        fs::rename(temporary, directory.join("progress.json"))?;
        Ok(())
    }
}
