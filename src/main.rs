mod repository;
use std::path::PathBuf;
use std::{env, error::Error, fs};
mod diff;
fn main() -> Result<(), Box<dyn Error>> {
    // args_os because we need os specific args.
    let args = env::args_os();

    let paths : Vec<PathBuf> = args.skip(1).map(|arg|PathBuf::from(arg)).collect();
    if paths.len() == 1 && paths[0].is_dir() {
        let files = repository::read_changed_files(&paths[0])?;

        for file in files {
            println!("--- {}", file.path);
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
            return Err("This program needs either 1 git tracked file or 2 file names to compute the diff.".into());
        }
    };

    diff::show_diff(&old, &new);

    Ok(())
}

