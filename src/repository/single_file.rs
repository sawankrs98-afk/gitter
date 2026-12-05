use std::{
    error::Error,
    fs,
    path::{Path, absolute},
};

use gix::index::entry::Stage;

use super::blob::{is_regular_file, read_blob};

pub fn read_versions(file_path : &Path) -> Result<(Vec<u8>, Vec<u8>), Box<dyn Error>> {
    let path = absolute(file_path)?;
    let folder = path.parent().ok_or("The path has no parent folder")?;

    let repo = gix::discover(folder)?;

    let path_bytes : &[u8] = path.as_os_str().as_encoded_bytes();
    let git_path = repo.normalize_path(path_bytes)?;
    
    let index = repo.index_or_empty()?;

    let staged_entry = index.entry_by_path_and_stage(&git_path, Stage::Unconflicted);

    let entry = staged_entry.ok_or("Choose a tracked file, with no merge conflicts.")?;

    if !is_regular_file(entry.mode) {
        return Err("Choose a regular file".into());
    }

    let old = read_blob(&repo, entry.id)?;

    let possible_disk_path = repo.workdir_path(&git_path);
    let disk_path = possible_disk_path.ok_or("This repo has no working tree")?;

    let disk_metadata = fs::symlink_metadata(&disk_path)?;

    let is_file_on_disk = disk_metadata.is_file();
    if !is_file_on_disk {
        return Err("The file is either not on disk or a broken symlink.".into());
    }

    
    let new = fs::read(disk_path)?;

    return Ok((old, new));
}

