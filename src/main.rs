use anyhow::Result;
use clap::Parser;
use ignore::{DirEntry, Walk};
use std::fs;
use std::time::Instant;
mod cli;

fn main() -> Result<()> {
    let start = Instant::now();
    let cli = cli::Cli::parse();

    if !cli.path.exists() {
        anyhow::bail!("Указанный путь не существует: {}", cli.path);
    }

    let mut empty_dirs_path: Vec<DirEntry> = Vec::new();
    let mut empty_files_path: Vec<DirEntry> = Vec::new();

    for result in Walk::new(&cli.path) {
        match result {
            Ok(entry) => {
                //println!("{}", entry.path().display())
                if entry.path().is_dir() && fs::read_dir(entry.path())?.next().is_none() {
                    empty_dirs_path.push(entry);
                } else {
                    let size = entry.metadata().map(|m| m.len()).unwrap_or(0);
                    if size == 0 {
                        empty_files_path.push(entry);
                    }
                }
            }
            Err(err) => println!("ERROR: {}", err),
        }
    }

    println!("Empty directories found:: {}", empty_dirs_path.len());

    println!("Empty files found: {}", empty_files_path.len());

    if let Ok(confirmed) = cli::ask_confirm("Delete empty directories and files?")
        && confirmed
    {
        empty_dirs_path.iter().for_each(|dir| {
            fs::remove_dir(dir.path()).unwrap();
        });

        empty_files_path.iter().for_each(|file| {
            fs::remove_file(file.path()).unwrap();
        });
    }

    println!("Время выполнения: {:.2?}", start.elapsed());

    cli::input("Click to complete").unwrap_or_default();

    Ok(())
}
