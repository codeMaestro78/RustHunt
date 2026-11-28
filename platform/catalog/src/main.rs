mod allowlist;
mod arm_probe;
mod capture;
mod export;

use std::{env, error::Error, path::Path};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

fn main() -> Result<()> {
    let check = match env::args().skip(1).collect::<Vec<_>>().as_slice() {
        [] => false,
        [flag] if flag == "--check" => true,
        [flag] if flag == "--check-arm64" => return arm_probe::check(),
        _ => return Err("usage: rustforge-web-catalog [--check|--check-arm64]".into()),
    };
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()?;
    export::generate(&root, check)
}
