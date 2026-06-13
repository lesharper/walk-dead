use crate::entities::ScanResult;
use anyhow::Result;
use camino::{Utf8Path, Utf8PathBuf};
use ignore::Walk;
use indicatif::{ProgressBar, ProgressStyle};
use rayon::prelude::*;
use std::fs;
use std::sync::mpsc;

pub fn scan(path: &Utf8Path) -> Result<ScanResult> {
    let (tx, rx) = mpsc::channel::<(Utf8PathBuf, bool)>();

    let collector = std::thread::spawn(move || rx.into_iter().collect::<Vec<_>>());

    let pb = ProgressBar::new_spinner();
    pb.set_style(
        ProgressStyle::with_template(
            "{spinner:.green} [{elapsed_precise}] {msg} ({pos} items scanned)",
        )
        .unwrap()
        .tick_chars("⠁⠂⠄⡀⢀⠠⠐⠈ "),
    );
    pb.set_message("Scanning");

    let mut count = 0;
    for result in Walk::new(path.as_std_path()) {
        match result {
            Ok(entry) => {
                count += 1;
                if count % 100 == 0 {
                    pb.set_position(count);
                }

                // Избегаем лишних syscall, используя file_type из самой записи (уже прочитано ОС)
                if let Some(file_type) = entry.file_type() {
                    match Utf8PathBuf::from_path_buf(entry.into_path()) {
                        Ok(p) => {
                            let _ = tx.send((p, file_type.is_dir()));
                        }
                        Err(p) => eprintln!("Warning: skipped invalid UTF-8 path: {:?}", p),
                    }
                }
            }
            Err(err) => {
                eprintln!("Warning: walk error: {}", err);
            }
        }
    }

    drop(tx);
    pb.finish_with_message("Scan complete");

    let candidates = collector
        .join()
        .map_err(|_| anyhow::anyhow!("Collector thread panicked"))?;

    let pb_check = ProgressBar::new(candidates.len() as u64);
    pb_check.set_style(
        ProgressStyle::with_template("{bar:40.cyan/blue} {pos}/{len} {msg}")
            .unwrap()
            .progress_chars("##-"),
    );
    pb_check.set_message("Analyzing");

    // Используем возможности Rayon для параллельной фильтрации и разделения файлов/папок
    let (dirs, files): (Vec<Utf8PathBuf>, Vec<Utf8PathBuf>) = candidates
        .into_par_iter()
        .map(|(path, is_dir)| {
            pb_check.inc(1);
            let is_empty = if is_dir {
                is_empty_dir(&path)
            } else {
                is_empty_file(&path)
            };
            (path, is_dir, is_empty)
        })
        .filter(|(_, _, is_empty)| *is_empty) // Оставляем только пустые
        .partition_map(|(path, is_dir, _)| {
            if is_dir {
                rayon::iter::Either::Left(path)
            } else {
                rayon::iter::Either::Right(path)
            }
        });

    pb_check.finish_with_message("Analysis complete");

    Ok(ScanResult { dirs, files })
}

pub fn is_empty_dir(path: &Utf8Path) -> bool {
    fs::read_dir(path).is_ok_and(|mut iter| iter.next().is_none())
}

pub fn is_empty_file(path: &Utf8Path) -> bool {
    fs::metadata(path).is_ok_and(|m| m.len() == 0)
}
