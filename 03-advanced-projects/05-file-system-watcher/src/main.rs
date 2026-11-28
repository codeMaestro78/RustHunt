use rf_file_system_watcher::{Snapshot, changes};
use std::path::Path;

fn main() -> std::io::Result<()> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let (before, after) = if let [before, after] = args.as_slice() {
        (
            Snapshot::capture(Path::new(before))?,
            Snapshot::capture(Path::new(after))?,
        )
    } else {
        (
            Snapshot::from_entries([("deploy.ini", b"v1")]),
            Snapshot::from_entries([("deploy.ini", b"v2")]),
        )
    };
    println!("{:?}", changes(&before, &after));
    Ok(())
}
