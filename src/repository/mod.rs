mod folder;
mod single_file;

pub use single_file::read_versions;
pub use folder::read_changed_files;
