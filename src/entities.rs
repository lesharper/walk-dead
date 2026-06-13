use camino::Utf8PathBuf;
use std::fmt;

#[derive(Debug, Clone)]
pub struct EmptyDir {
    pub path: Utf8PathBuf,
}

#[derive(Debug, Clone)]
pub struct EmptyFile {
    pub path: Utf8PathBuf,
    pub size: u64,
}

#[derive(Debug, Default)]
pub struct ScanResult {
    pub dirs: Vec<EmptyDir>,
    pub files: Vec<EmptyFile>,
}

impl ScanResult {
    pub fn is_empty(&self) -> bool {
        self.dirs.is_empty() && self.files.is_empty()
    }

    pub fn total_items(&self) -> usize {
        self.dirs.len() + self.files.len()
    }
}

impl fmt::Display for ScanResult {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Empty directories: {}\nEmpty files: {}",
            self.dirs.len(),
            self.files.len()
        )
    }
}
