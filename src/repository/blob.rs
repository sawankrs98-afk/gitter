use std::error::Error;
use gix::index::entry::Mode;

pub(super) fn read_blob(
    repo : &gix::Repository,
    blob_id : gix::ObjectId
) -> Result<Vec<u8>, Box<dyn Error>> {
    let mut blob = repo.find_blob(blob_id)?;
    Ok(std::mem::take(&mut blob.data))
}

pub(super) fn is_regular_file(mode : Mode) -> bool {
    mode == Mode::FILE || mode == Mode::FILE_EXECUTABLE
}
