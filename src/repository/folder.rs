use std::{
    error::Error,
    fs, 
    str, 
    path::{Path, absolute}
};

use gix::{
    status::{
        UntrackedFiles,
        index_worktree::Item,
        plumbing::index_as_worktree::Change,
        plumbing::index_as_worktree::EntryStatus
    }
};

use crate::repository::blob::{is_regular_file, read_blob};
use crate::repository::changed::ChangedFile;

pub fn read_changed_files(folder : &Path) -> Result<Vec<ChangedFile>, Box<dyn Error>> {
    let repo = gix::discover(folder)?;
    let mut status_scan = repo.status(gix::progress::Discard)?;
    status_scan = status_scan.untracked_files(UntrackedFiles::Files);
    status_scan = status_scan.index_worktree_submodules(None);
    status_scan = status_scan.index_worktree_rewrites(None);

    let no_path_filter : Vec<gix::bstr::BString> = Vec::new();
    let items = status_scan.into_index_worktree_iter(no_path_filter)?;

    let mut files : Vec<ChangedFile> = Vec::new();

    for item in items {
        let item = item?;
        match item {
            Item::Modification {
                entry: saved_entry,
                rela_path: git_path,
                status: file_status,
                ..
            } => {
                if !is_regular_file(saved_entry.mode) {
                    continue;
                }
                let display_path = String::from_utf8_lossy(&git_path).into_owned();

                match file_status {
                    EntryStatus::Change(Change::Removed) => {
                        let old_text = read_blob(&repo, saved_entry.id)?;
                        files.push(ChangedFile {
                            path: display_path,
                            status: 'D',
                            old: old_text,
                            new: String::new(),
                        });
                    }
                    EntryStatus::Change(Change::Modification {
                        content_change: change_in_text,
                        ..
                    }) => {
                        if change_in_text.is_none() {
                            continue;
                        }
                        let old_text = read_blob(&repo, saved_entry.id)?;
                        let disk_path = repo.workdir_path(&git_path).ok_or("no working tree")?;
                        let new_text = fs::read_to_string(disk_path)?;
                        files.push(ChangedFile {
                            path: display_path,
                            status: 'M',
                            old: old_text,
                            new: new_text,
                        });
                    }
                    EntryStatus::IntentToAdd => {
                        let disk_path = repo.workdir_path(&git_path).ok_or("no working tree")?;
                        let new_text = fs::read_to_string(disk_path)?;
                        files.push(ChangedFile {
                            path: display_path,
                            status: 'A',
                            old: String::new(),
                            new: new_text,
                        });
                    }
                    _ => continue,
                }
            }
            Item::DirectoryContents {
                entry: found_entry, ..
            } => {
                if found_entry.status != gix::dir::entry::Status::Untracked {
                    continue;
                }
                if found_entry.disk_kind != Some(gix::dir::entry::Kind::File) {
                    continue;
                }
                let git_path = found_entry.rela_path;
                let disk_path = repo.workdir_path(&git_path).ok_or("no working tree")?;
                let new_text = fs::read_to_string(disk_path)?;
                let display_path = String::from_utf8_lossy(&git_path).into_owned();
                files.push(ChangedFile {
                    path: display_path,
                    status: 'A',
                    old: String::new(),
                    new: new_text,
                });
            }
            _ => continue,
        }
    }
    Ok(files)
}
