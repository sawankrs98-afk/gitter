use std::{fs, error::Error, str};
use gix::index::entry::Mode;

pub(super) fn read_blob(
    repo : &gix::Repository,
    blob_id : gix::ObjectId
) -> Result<String, Box<dyn Error>> {
    let blob = repo.find_blob(blob_id)?;
    let blob_text = str::from_utf8(&blob.data)?.to_owned();
    Ok(blob_text)
}

pub(super) fn is_regular_file(mode : Mode) -> bool {
    mode == Mode::FILE || mode == Mode::FILE_EXECUTABLE
}
