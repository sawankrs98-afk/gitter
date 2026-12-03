use std::{error::Error, ffi::OsStr, fs, path::{Path, absolute}};
use gix::index::entry::{Mode, Stage};

pub fn read_versions(file_path : &Path) -> Result<(String, String), Box<dyn Error>> {
    let path = absolute(file_path)?;
    let folder = path.parent().ok_or("The path has no parent folder")?;

    let repo = gix::discover(folder)?;

    let path_bytes : &[u8] = path.as_os_str().as_encoded_bytes();
    let git_path = repo.normalize_path(path_bytes)?;
    
    let index = repo.index_or_empty()?;

    let staged_entry = index.entry_by_path_and_stage(&git_path, Stage::Unconflicted);

    let entry = staged_entry.ok_or("Choose a tracked file, with no merge conflicts.")?;

    let is_regular_file = entry.mode == Mode::FILE || entry.mode == Mode::FILE_EXECUTABLE;

    if !is_regular_file {
        return Err("Choose a regular file".into());
    }

    let old_blob = repo.find_blob(entry.id)?;
    // to owned because we need to return a owned string not a ref or anything.
    let bytes = old_blob.data.clone();
    let old = String::from_utf8(bytes)?;

    let possible_disk_path = repo.workdir_path(&git_path);
    let disk_path = possible_disk_path.ok_or("This repo has no working tree")?;

    let disk_metadata = fs::symlink_metadata(&disk_path)?;

    let is_file_on_disk = disk_metadata.is_file();
    if !is_file_on_disk {
        return Err("The file is either not on disk or a broken symlink.".into());
    }

    
    let new = fs::read_to_string(disk_path)?;

    return Ok((old, new));
}

fn main() {
    println!("Hello World");
}
