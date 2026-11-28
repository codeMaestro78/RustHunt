use rf_file_reader::read_file;

fn run() -> Result<(), String> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [path, first, last] = args.as_slice() else {
        return Err("usage: FILE FIRST LAST".into());
    };
    let first = first.parse().map_err(|_| "FIRST must be a line number")?;
    let last = last.parse().map_err(|_| "LAST must be a line number")?;
    let lines = read_file(path, first, last).map_err(|err| format!("{err:?}"))?;
    for line in lines {
        println!("{line}");
    }
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("{error}");
        std::process::exit(1);
    }
}
