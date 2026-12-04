use gix::config::path;
use gix::diff::blob;
use gix::diff::index::ChangeRef;
use gix::index::entry::{Mode, Stage};
use gix::status::tree_index::TrackRenames;
use std::boxed;
use std::{error::Error, fs, ops::ControlFlow, path::Path};

use crate::repository::blob::{is_regular_file, read_blob};
use crate::repository::changed::ChangedFile;

pub fn read_staged_file(folder: &Path) -> Result<Vec<ChangedFile>, Box<dyn Error>> {
    let repo = gix::discover(folder)?;
    let index = repo.index_or_empty()?;
    let old_tree = repo.head_tree_id_or_empty()?;

    let mut changes = Vec::new();

    repo.tree_index_status(
        &old_tree,
        &index,
        None,
        TrackRenames::Disabled,
        |change, _, _| {
            changes.push(change.into_owned());
            Ok(ControlFlow::Continue(()))
        },
    )?;

    let mut files: Vec<ChangedFile> = Vec::new();

    for change in changes {
        match change {
            ChangeRef::Addition {
                location: git_path,
                entry_mode: file_mode,
                id: blob_id,
                ..
            } => {
                if !is_regular_file(file_mode) {
                    continue;
                }

                let new_text = read_blob(&repo, blob_id.into_owned())?;
                let display_path = String::from_utf8_lossy(&git_path).into_owned();

                files.push(ChangedFile {
                    path: display_path,
                    status: 'A',
                    old: String::new(),
                    new: new_text,
                });
            }

            ChangeRef::Deletion { location:git_path, entry_mode:file_mode, id:blob_id , ..} => {
                if !is_regular_file(file_mode) {
                    continue;
                }

                let old_text = read_blob(&repo, blob_id.into_owned())?;
                let display_path = String::from_utf8_lossy(&git_path).into_owned();

                files.push(
                    ChangedFile {
                        path : display_path,
                        status : 'D',
                        old : old_text,
                        new : String::new(),
                    }
                );
            }

            ChangeRef::Modification { location:git_path , previous_entry_mode : old_mode, previous_id : old_id, entry_mode : new_mode, id : new_id, .. } => {
                if !is_regular_file(old_mode) || !is_regular_file(new_mode) {
                    continue;
                }
                let old_id = old_id.into_owned();
                let new_id = new_id.into_owned();

                if old_id == new_id {
                    continue;
                }

                let old_text = read_blob(&repo, old_id)?;
                let new_text = read_blob(&repo, new_id)?;
                let display_path = String::from_utf8_lossy(&git_path).into_owned();
                
                files.push(ChangedFile {
                    path: display_path,
                    status: 'M',
                    old: old_text,
                    new: new_text,
                });
            }
            ChangeRef::Rewrite { .. } => continue,
        }
    }
    Ok(files)
}
