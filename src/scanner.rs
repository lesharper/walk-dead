use crate::entities::ScanResult;
use anyhow::Result;
use camino::{Utf8Path, Utf8PathBuf};
use ignore::WalkBuilder;
use indicatif::{ProgressBar, ProgressStyle};
use std::fs;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;

pub fn scan(path: &Utf8Path) -> Result<ScanResult> {
    let pb = ProgressBar::new_spinner();
    pb.set_style(
        ProgressStyle::with_template(
            "{spinner:.green} [{elapsed_precise}] {msg} ({pos} items scanned)",
        )
        .unwrap()
        .tick_chars("⠁⠂⠄⡀⢀⠠⠐⠈ "),
    );
    pb.set_message("Scanning & Analyzing");

    // Канал только для подтвержденно пустых элементов
    let (tx, rx) = mpsc::channel::<(Utf8PathBuf, bool)>();
    let counter = Arc::new(AtomicUsize::new(0));

    // Используем встроенную в ignore многопоточность для обхода ФС
    let walker = WalkBuilder::new(path.as_std_path()).build_parallel();

    walker.run(|| {
        let tx = tx.clone();
        let pb = pb.clone();
        let counter = Arc::clone(&counter);

        Box::new(move |result| {
            // Ранний возврат, если entry с ошибкой
            let Ok(entry) = result else {
                return ignore::WalkState::Continue;
            };

            let c = counter.fetch_add(1, Ordering::Relaxed);
            if c.is_multiple_of(100) {
                pb.set_position(c as u64);
            }

            // Ранний возврат, если не удалось получить file_type
            let Some(file_type) = entry.file_type() else {
                return ignore::WalkState::Continue;
            };

            // Ранний возврат, если путь не является валидным UTF-8
            let Ok(p) = Utf8PathBuf::from_path_buf(entry.into_path()) else {
                return ignore::WalkState::Continue;
            };

            let is_dir = file_type.is_dir();
            let is_empty = if is_dir {
                is_empty_dir(&p)
            } else {
                is_empty_file(&p)
            };

            if is_empty {
                let _ = tx.send((p, is_dir));
            }

            ignore::WalkState::Continue
        })
    });

    drop(tx); // Закрываем первоначальный sender
    pb.finish_with_message("Scan complete");

    let mut dirs = Vec::new();
    let mut files = Vec::new();

    for (path, is_dir) in rx {
        if is_dir {
            dirs.push(path);
        } else {
            files.push(path);
        }
    }

    Ok(ScanResult { dirs, files })
}

pub fn is_empty_dir(path: &Utf8Path) -> bool {
    fs::read_dir(path).is_ok_and(|mut iter| iter.next().is_none())
}

pub fn is_empty_file(path: &Utf8Path) -> bool {
    fs::metadata(path).is_ok_and(|m| m.len() == 0)
}
