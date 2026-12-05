use std::{collections::BTreeMap, error::Error, path::Path};

use crate::repository::changed::ChangedFile;
use crate::repository::folder::read_changed_files;
use crate::repository::staged::read_staged_file;

pub fn read_head_worktree(folder : &Path) -> Result<Vec<ChangedFile>, Box<dyn Error>> {
    let staged_files = read_staged_file(folder)?;
    let disk_files = read_changed_files(folder)?;
    let mut files_by_path : BTreeMap<String, ChangedFile> = BTreeMap::new();

    for file in staged_files {
        files_by_path.insert(file.path.clone(), file);
    }

    for disk_file in disk_files {
        if let Some(file) = files_by_path.get_mut(&disk_file.path) {
            let exists_in_head = file.status != 'A';
            let exists_on_disk = disk_file.status != 'D';
            file.new = disk_file.new;

            match (exists_in_head, exists_on_disk) {
                (false, false) => file.status = ' ',
                (false, true) => file.status = 'A',
                (true, false) => file.status = 'D',
                (true, true) => file.status = 'M',
            }
        } else {
            files_by_path.insert(disk_file.path.clone(), disk_file);
        }
    }

    let mut files : Vec<ChangedFile> = Vec::new();
    for file in files_by_path.into_values() {
        if file.status == ' ' {
            continue;
        }
        if file.status == 'M' && file.old == file.new {
            continue;
        }
        files.push(file);
    }

    Ok(files)
}
