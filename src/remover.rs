use crate::entities::ScanResult;
use crate::scanner::{is_empty_dir, is_empty_file};
use camino::Utf8PathBuf;
use indicatif::{ProgressBar, ProgressStyle};
use rayon::prelude::*;
use std::cmp::Reverse;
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

    let remove_item = |path: &Utf8PathBuf, is_dir: bool| -> Result<(), String> {
        if use_trash {
            if is_dir && !is_empty_dir(path) {
                return Err("Directory is no longer empty".to_string());
            }
            if !is_dir && !is_empty_file(path) {
                return Err("File is no longer empty".to_string());
            }
            trash::delete(path).map_err(|e| e.to_string())
        } else {
            // std::fs::remove_dir гарантирует удаление только пустых директорий на уровне ОС
            if is_dir {
                std::fs::remove_dir(path).map_err(|e| e.to_string())
            } else {
                std::fs::remove_file(path).map_err(|e| e.to_string())
            }
        }
    };

    let mut report = RemovalReport::default();

    // 1. Файлы независимы друг от друга, удаляем их параллельно
    let file_results: Vec<_> = result
        .files
        .par_iter()
        .map(|path| {
            pb.inc(1);
            (path.clone(), remove_item(path, false))
        })
        .collect();

    for (path, res) in file_results {
        match res {
            Ok(_) => report.removed_files.push(path),
            Err(e) => report.errors.push((path, e)),
        }
    }

    // 2. Директории сортируем по глубине и удаляем последовательно (снизу вверх)
    let mut sorted_dirs = result.dirs.clone();
    sorted_dirs.sort_unstable_by_key(|p| Reverse(p.components().count()));

    for path in sorted_dirs {
        pb.inc(1);
        match remove_item(&path, true) {
            Ok(_) => report.removed_dirs.push(path),
            Err(e) => report.errors.push((path, e)),
        }
    }

    pb.finish_with_message("Removal complete");
    report
}
