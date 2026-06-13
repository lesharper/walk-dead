use crate::entities::{EmptyDir, EmptyFile, ScanResult};
use anyhow::Result;
use camino::Utf8PathBuf;
use ignore::Walk;
use indicatif::{ProgressBar, ProgressStyle};
use rayon::prelude::*;
use std::fs;
use std::sync::mpsc;

pub fn scan(path: &Utf8PathBuf) -> Result<ScanResult> {
    let (tx, rx) = mpsc::channel::<EntryCandidate>();

    let collector = std::thread::spawn(move || {
        let mut candidates = Vec::new();
        for candidate in rx {
            candidates.push(candidate);
        }
        candidates
    });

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

                let path = match Utf8PathBuf::from_path_buf(entry.into_path()) {
                    Ok(p) => p,
                    Err(p) => {
                        eprintln!("Warning: skipped invalid UTF-8 path: {:?}", p);
                        continue;
                    }
                };

                let is_dir = path.is_dir();
                tx.send(EntryCandidate { path, is_dir }).ok();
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

    let results: Vec<_> = candidates
        .par_iter()
        .map(|candidate| {
            pb_check.inc(1);
            check_empty(candidate)
        })
        .collect();

    pb_check.finish_with_message("Analysis complete");

    let mut scan_result = ScanResult::default();
    for (maybe_dir, maybe_file) in results {
        if let Some(dir) = maybe_dir {
            scan_result.dirs.push(dir);
        }
        if let Some(file) = maybe_file {
            scan_result.files.push(file);
        }
    }

    Ok(scan_result)
}

#[derive(Debug, Clone)]
struct EntryCandidate {
    path: Utf8PathBuf,
    is_dir: bool,
}

fn check_empty(candidate: &EntryCandidate) -> (Option<EmptyDir>, Option<EmptyFile>) {
    match candidate.is_dir {
        true => fs::read_dir(&candidate.path)
            .is_ok_and(|mut iter| iter.next().is_none())
            .then(|| {
                (
                    Some(EmptyDir {
                        path: candidate.path.clone(),
                    }),
                    None,
                )
            }),
        false => fs::metadata(&candidate.path)
            .is_ok_and(|m| m.len() == 0)
            .then(|| {
                (
                    None,
                    Some(EmptyFile {
                        path: candidate.path.clone(),
                        size: 0,
                    }),
                )
            }),
    }
    .unwrap_or((None, None))
}
