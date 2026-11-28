use std::path::PathBuf;

pub struct ConvertOptions {
    pub input: PathBuf,
    pub output: PathBuf,
    pub quality: u8,
    pub metadata: bool,
}
