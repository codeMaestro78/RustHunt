use std::{
    collections::BTreeMap,
    fs,
    hash::{DefaultHasher, Hash, Hasher},
    io,
    path::{Path, PathBuf},
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) struct Fingerprint {
    pub(crate) bytes: usize,
    digest: u64,
}

impl Fingerprint {
    fn from_bytes(content: &[u8]) -> Self {
        let mut hasher = DefaultHasher::new();
        content.hash(&mut hasher);
        Self {
            bytes: content.len(),
            digest: hasher.finish(),
        }
    }
}

#[derive(Default)]
pub struct Snapshot(pub(crate) BTreeMap<PathBuf, Fingerprint>);

impl Snapshot {
    pub fn from_entries<P: Into<PathBuf>, B: AsRef<[u8]>>(
        entries: impl IntoIterator<Item = (P, B)>,
    ) -> Self {
        Self(
            entries
                .into_iter()
                .map(|(path, bytes)| (path.into(), Fingerprint::from_bytes(bytes.as_ref())))
                .collect(),
        )
    }

    pub fn capture(root: &Path) -> io::Result<Self> {
        let mut entries = BTreeMap::new();
        for entry in fs::read_dir(root)? {
            let entry = entry?;
            if entry.file_type()?.is_file() {
                entries.insert(
                    PathBuf::from(entry.file_name()),
                    Fingerprint::from_bytes(&fs::read(entry.path())?),
                );
            }
        }
        Ok(Self(entries))
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn contents_have_distinct_fingerprints() {
        let a = super::Fingerprint::from_bytes(b"ab");
        let b = super::Fingerprint::from_bytes(b"ba");
        assert!(a != b);
    }
}
