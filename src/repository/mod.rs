mod folder;
mod single_file;
mod blob;
mod staged;
mod changed;

pub use staged::read_staged_file;
pub use single_file::read_versions;
pub use folder::read_changed_files;
