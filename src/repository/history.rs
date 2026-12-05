use std::{error::Error, path::Path};

use gix::bstr::ByteSlice;
use gix::object::tree::diff::ChangeDetached;
use gix::objs::tree::EntryKind;
use gix::revision::walk::Sorting;

use crate::repository::blob::read_blob;
use crate::repository::changed::ChangedFile;

pub struct CommitInfo {
    pub id : String,
    pub title : String,
}

pub fn read_history(folder : &Path) -> Result<Vec<CommitInfo>, Box<dyn Error>> {
    let repo = gix::discover(folder)?;
    let mut commits = Vec::new();
    if repo.head()?.is_unborn() {
        return Ok(commits);
    }

    let head_id = repo.head_id()?;
    let walk = repo.rev_walk([head_id.detach()]);
    let walk = walk.sorting(Sorting::DateOrder);
    let items = walk.all()?;

    for item in items {
        let item = item?;
        let commit = item.object()?;
        let message = commit.message_raw()?;
        let message_text = message.to_str_lossy();
        let title = message_text.lines().next().unwrap_or("").to_owned();

        commits.push(CommitInfo {
            id : item.id.to_string(),
            title : title,
        });
    }

    Ok(commits)
}

pub fn read_commit_changes(
    folder : &Path,
    revision : &str,
) -> Result<Vec<ChangedFile>, Box<dyn Error>> {
    let repo = gix::discover(folder)?;
    let object_id = repo.rev_parse_single(revision)?;
    let object = object_id.object()?;
    let commit = object.peel_to_commit()?;
    let new_tree = commit.tree()?;

    let parent = commit.parent_ids().next();
    let old_tree = match parent {
        Some(parent_id) => {
            let parent_commit = repo.find_commit(parent_id)?;
            parent_commit.tree()?
        }
        None => repo.empty_tree(),
    };

    let options = gix::diff::Options::default().with_rewrites(None);
    let changes = repo.diff_tree_to_tree(&old_tree, &new_tree, options)?;
    let mut files : Vec<ChangedFile> = Vec::new();

    for change in changes {
        match change {
            ChangeDetached::Addition { location, entry_mode, id, .. } => {
                if !is_regular_file_kind(entry_mode.kind()) {
                    continue;
                }
                let new_bytes = read_blob(&repo, id)?;
                files.push(ChangedFile {
                    path : location.to_str_lossy().into_owned(),
                    status : 'A',
                    old : Vec::new(),
                    new : new_bytes,
                });
            }
            ChangeDetached::Deletion { location, entry_mode, id, .. } => {
                if !is_regular_file_kind(entry_mode.kind()) {
                    continue;
                }
                let old_bytes = read_blob(&repo, id)?;
                files.push(ChangedFile {
                    path : location.to_str_lossy().into_owned(),
                    status : 'D',
                    old : old_bytes,
                    new : Vec::new(),
                });
            }
            ChangeDetached::Modification {
                location,
                previous_entry_mode,
                previous_id,
                entry_mode,
                id,
                ..
            } => {
                if !is_regular_file_kind(previous_entry_mode.kind()) || !is_regular_file_kind(entry_mode.kind()) {
                    continue;
                }
                if previous_id == id {
                    continue;
                }

                let old_bytes = read_blob(&repo, previous_id)?;
                let new_bytes = read_blob(&repo, id)?;
                files.push(ChangedFile {
                    path : location.to_str_lossy().into_owned(),
                    status : 'M',
                    old : old_bytes,
                    new : new_bytes,
                });
            }
            ChangeDetached::Rewrite { .. } => continue,
        }
    }

    Ok(files)
}

fn is_regular_file_kind(kind : EntryKind) -> bool {
    kind == EntryKind::Blob || kind == EntryKind::BlobExecutable
}
