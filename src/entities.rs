use camino::Utf8PathBuf;
use std::fmt;

#[derive(Debug, Default)]
pub struct ScanResult {
    pub dirs: Vec<Utf8PathBuf>,
    pub files: Vec<Utf8PathBuf>,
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
            "Empty dirs: {}\nEmpty files: {}",
            self.dirs.len(),
            self.files.len()
        )
    }
}
