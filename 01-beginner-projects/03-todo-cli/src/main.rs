use rf_todo_cli::{List, ListError, decode, encode};
use std::{fs, io, path::Path};

fn read(path: &Path) -> Result<List, String> {
    match fs::read_to_string(path) {
        Ok(text) => decode(&text).map_err(|err| format!("invalid task file: {err:?}")),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(List::default()),
        Err(error) => Err(error.to_string()),
    }
}

fn run() -> Result<(), String> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [file, operation, rest @ ..] = args.as_slice() else {
        return Err("usage: rf-todo-cli FILE [list | add TITLE | done ID]".into());
    };
    let path = Path::new(file);
    let mut list = read(path)?;
    let added = match (operation.as_str(), rest) {
        ("list", []) => {
            print!("{}", encode(&list));
            return Ok(());
        }
        ("add", [title]) => {
            let id = list.add(title).map_err(|error| format!("{error:?}"))?;
            Some(id)
        }
        ("done", [id]) => {
            let id = id.parse().map_err(|_| "expected an integer ID")?;
            list.finish(id).map_err(|error| match error {
                ListError::UnknownId => format!("unknown task {id}"),
                other => format!("{other:?}"),
            })?;
            None
        }
        _ => return Err("expected list, add TITLE, or done ID".into()),
    };
    fs::write(path, encode(&list)).map_err(|error| error.to_string())?;
    if let Some(id) = added {
        println!("Added task {id}");
    }
    Ok(())
}

fn main() -> std::process::ExitCode {
    match run() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            std::process::ExitCode::FAILURE
        }
    }
}
