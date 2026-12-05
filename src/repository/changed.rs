pub struct ChangedFile {
    pub path : String,
    pub status : char,
    pub old : Vec<u8>,
    pub new : Vec<u8>,
}
