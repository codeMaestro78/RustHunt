use rf_file_system_watcher::{Change, Snapshot, changes};
use std::{
    path::PathBuf,
    sync::atomic::{AtomicUsize, Ordering},
};

#[test]
fn deployment_refresh() {
    let before = Snapshot::from_entries([("config", b"v1")]);
    let after = Snapshot::from_entries([("config", b"v2")]);
    assert_eq!(
        changes(&before, &after),
        [Change::Modified(PathBuf::from("config"))]
    );
}

#[test]
fn replaced_artifact() {
    let before = Snapshot::from_entries([("old", b"data")]);
    let after = Snapshot::from_entries([("new", b"data")]);
    assert_eq!(
        changes(&before, &after),
        [Change::Added("new".into()), Change::Removed("old".into())]
    );
}

struct Scratch(PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn actual_directory_capture() {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let root = std::env::temp_dir().join(format!(
        "rf-watcher-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir(&root).unwrap();
    let scratch = Scratch(root);
    std::fs::create_dir(scratch.0.join("nested")).unwrap();
    let before = Snapshot::capture(&scratch.0).unwrap();
    std::fs::write(scratch.0.join("nested/ignored"), b"data").unwrap();
    std::fs::write(scratch.0.join("index"), b"new").unwrap();
    let after = Snapshot::capture(&scratch.0).unwrap();
    assert_eq!(changes(&before, &after), [Change::Added("index".into())]);
}
