use crate::entities::ScanResult;
use camino::Utf8PathBuf;
use indicatif::{ProgressBar, ProgressStyle};
use rayon::prelude::*;
use std::fmt;

#[derive(Debug, Default)]
pub struct RemovalReport {
    pub removed_dirs: Vec<Utf8PathBuf>,
    pub removed_files: Vec<Utf8PathBuf>,
    pub errors: Vec<(Utf8PathBuf, String)>,
}

impl RemovalReport {
    pub fn success(&self) -> bool {
        self.errors.is_empty()
    }
}

impl fmt::Display for RemovalReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "Removed directories: {}", self.removed_dirs.len())?;
        writeln!(f, "Removed files: {}", self.removed_files.len())?;

        if !self.errors.is_empty() {
            writeln!(f, "\nErrors: {}", self.errors.len())?;
            for (path, err) in &self.errors {
                writeln!(f, "  - {}: {}", path, err)?;
            }
        }
        Ok(())
    }
}

pub fn remove(result: &ScanResult, use_trash: bool) -> RemovalReport {
    let pb = ProgressBar::new(result.total_items() as u64);
    pb.set_style(
        ProgressStyle::with_template("{bar:40.red/blue} {pos}/{len} {msg}")
            .unwrap()
            .progress_chars("##-"),
    );
    pb.set_message("Removing");

    let mut report = RemovalReport::default();

    let dir_results: Vec<_> = result
        .dirs
        .par_iter()
        .map(|dir| {
            pb.inc(1);
            let res = if use_trash {
                trash::delete(&dir.path).map_err(|e| e.to_string())
            } else {
                std::fs::remove_dir(&dir.path).map_err(|e| e.to_string())
            };
            (dir.path.clone(), res)
        })
        .collect();

    for (path, res) in dir_results {
        match res {
            Ok(_) => report.removed_dirs.push(path),
            Err(e) => report.errors.push((path, e)),
        }
    }

    let file_results: Vec<_> = result
        .files
        .par_iter()
        .map(|file| {
            pb.inc(1);
            let res = if use_trash {
                trash::delete(&file.path).map_err(|e| e.to_string())
            } else {
                std::fs::remove_file(&file.path).map_err(|e| e.to_string())
            };
            (file.path.clone(), res)
        })
        .collect();

    for (path, res) in file_results {
        match res {
            Ok(_) => report.removed_files.push(path),
            Err(e) => report.errors.push((path, e)),
        }
    }

    pb.finish_with_message("Removal complete");
    report
}
