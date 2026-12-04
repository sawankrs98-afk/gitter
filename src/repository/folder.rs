use std::error::Error;
use std::fs;
use std::str;
use std::path::Path;
use gix::index::entry::{Mode, Stage};
use gix::status::{
    UntrackedFiles,
    index_worktree::Item,
    plumbing::index_as_worktree::{Change, EntryStatus}
};

pub struct ChangedFile {
    pub path : String,
    pub old : String, 
    pub new : String,
}

pub fn read_changed_files(folder : &Path) -> Result<Vec<ChangedFile>, Box<dyn Error>> {
    let repo = gix::discover(folder)?;
    let status = repo.status(gix::progress::Discard)?;
    let status = status.untracked_files(UntrackedFiles::None);
    let status = status.index_worktree_submodules(None);
    // empty because we want to see all the files not a single pattern match.
    let items = status.into_index_worktree_iter(Vec::<gix::bstr::BString>::new())?;
    let mut files : Vec<ChangedFile> = Vec::new();
    for item in items {
        // save item as Ok(item) or return the Err right now if the item is error.
        let item = item?;
        
        // if the file is tracked.
        let (saved_entry, git_path, file_status) = match item {
            Item::Modification { entry : saved_entry, rela_path : git_path, status : file_status, .. } => (saved_entry, git_path, file_status),
            _ => continue,
        };

        // if the tracked file has some line changes.
        let content_changed = match file_status {
            EntryStatus::Change(Change::Modification { content_change : change_in_text, .. }) => change_in_text.is_some(),
            _ => continue,
        };

        if !content_changed {
            continue;
        }

        let is_regular_file = saved_entry.mode == Mode::FILE || saved_entry.mode == Mode::FILE_EXECUTABLE;
        if !is_regular_file {
            continue;
        }

        // now finding the blob that points to the old saved content.
        let old_blob = repo.find_blob(saved_entry.id)?;
        let old_text = str::from_utf8(&old_blob.data)?.to_owned();

        let disk_path = repo.workdir_path(&git_path).ok_or("No working tree found")?;
        let new_text = fs::read_to_string(&disk_path)?;

        let display_path = str::from_utf8(&git_path)?.to_owned();
    
        // push the final Strings.
        files.push(
            ChangedFile { path: display_path, old: old_text, new: new_text }
        );
    }
    Ok(files)
}


#[allow(dead_code)]
// Read the names of every file recorded in a repository's staging area.
pub fn list_tracked_files(folder: &Path) -> Result<Vec<String>, Box<dyn Error>> {
    // Open the repository containing the supplied directory.
    let repo = gix::discover(folder)?;
    // Load Git's index, which stores the tracked file entries.
    let index = repo.index_or_empty()?;
    // Create a list where we will put the filenames.
    let mut files = Vec::new();

    // Visit each entry in Git's index.
    for entry in index.entries() {
        // Skip conflict stages; one conflicted path can have several entries.
        if entry.stage() != Stage::Unconflicted {
            continue;
        }
        // Find the repository-relative name belonging to this entry.
        let git_path = entry.path(&index);
        // Convert the byte-based Git name into a printable Rust String.
        let file = String::from_utf8_lossy(git_path.as_ref()).into_owned();
        // Remember the name for main to print.
        files.push(file);
    }

    // Give the complete list back to main.
    Ok(files)
}
