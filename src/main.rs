mod diff;
mod repository;

use std::env;
use std::error::Error;
use std::fs;
use std::path::PathBuf;

fn main() -> Result<(), Box<dyn Error>> {
    let args = env::args_os();
    let paths: Vec<PathBuf> = args.skip(1).map(PathBuf::from).collect();

    if paths.len() == 2 && paths[0] == PathBuf::from("--staged") {
        if !paths[1].is_dir() {
            return Err("--staged needs a repository folder".into());
        }

        let files = repository::read_staged_file(&paths[1])?;
        for file in files {
            println!("{} {}", file.status, file.path);
            diff::show_diff(&file.old, &file.new);
        }
        return Ok(());
    }

    if paths.len() == 1 && paths[0].is_dir() {
        let files = repository::read_changed_files(&paths[0])?;
        for file in files {
            println!("{} {}", file.status, file.path);
            diff::show_diff(&file.old, &file.new);
        }
        return Ok(());
    }

    let (old, new) = match paths.len() {
        1 => repository::read_versions(&paths[0])?,
        2 => {
            let old = fs::read_to_string(&paths[0])?;
            let new = fs::read_to_string(&paths[1])?;
            (old, new)
        }
        _ => {
            return Err("usage: gitter FOLDER | --staged FOLDER | FILE | OLD_FILE NEW_FILE".into());
        }
    };

    diff::show_diff(&old, &new);
    Ok(())
}
