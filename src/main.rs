mod diff;
mod repository;

use std::env;
use std::error::Error;
use std::fs;
use std::path::PathBuf;

fn main() -> Result<(), Box<dyn Error>> {
    let args = env::args_os();
    let paths: Vec<PathBuf> = args.skip(1).map(PathBuf::from).collect();

    let option = paths.first().and_then(|path| path.to_str());
    match option {
        Some("--staged") => {
            let [_, folder] = paths.as_slice() else {
                return Err("usage: gitter --staged FOLDER".into());
            };
            if !folder.is_dir() {
                return Err("--staged needs a repository folder".into());
            }
            let files = repository::read_staged_file(folder)?;
            show_files(files);
            return Ok(());
        }
        Some("--head-worktree") => {
            let [_, folder] = paths.as_slice() else {
                return Err("usage: gitter --head-worktree FOLDER".into());
            };
            let files = repository::read_head_worktree(folder)?;
            show_files(files);
            return Ok(());
        }
        Some("--history") => {
            let [_, folder] = paths.as_slice() else {
                return Err("usage: gitter --history FOLDER".into());
            };
            let commits = repository::read_history(folder)?;
            for commit in commits {
                println!("{} {}", commit.id, commit.title);
            }
            return Ok(());
        }
        Some("--commit") => {
            let [_, revision, folder] = paths.as_slice() else {
                return Err("usage: gitter --commit REV FOLDER".into());
            };
            let revision = revision.to_str().ok_or("The revision must be UTF-8")?;
            let files = repository::read_commit_changes(folder, revision)?;
            show_files(files);
            return Ok(());
        }
        _ => {}
    }

    if paths.len() == 1 && paths[0].is_dir() {
        let files = repository::read_changed_files(&paths[0])?;
        show_files(files);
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
            return Err(concat!(
                "usage: gitter FOLDER | FILE | OLD_FILE NEW_FILE\n",
                "       gitter --staged FOLDER | --head-worktree FOLDER\n",
                "       gitter --history FOLDER | --commit REV FOLDER"
            ).into());
        }
    };

    diff::show_diff(&old, &new);
    Ok(())
}

fn show_files(files: Vec<repository::ChangedFile>) {
    for file in files {
        println!("{} {}", file.status, file.path);
        diff::show_diff(&file.old, &file.new);
    }
}
