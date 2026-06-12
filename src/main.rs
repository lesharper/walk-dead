use anyhow::Result;
use clap::Parser;
use ignore::Walk;
use std::fs;
use std::time::Instant;
mod cli;

fn main() -> Result<()> {
    let start = Instant::now();
    let cli = cli::Cli::parse();

    if !cli.path.exists() {
        anyhow::bail!("Указанный путь не существует: {}", cli.path);
    }

    let mut count_empty_dir = 0;
    let mut count_empty_file = 0;

    for result in Walk::new(&cli.path) {
        match result {
            Ok(entry) => {
                //println!("{}", entry.path().display())
                if entry.path().is_dir() && fs::read_dir(entry.path())?.next().is_none() {
                    println!("Is empty dir - {}", entry.path().display());
                    count_empty_dir += 1;
                } else {
                    let size = entry.metadata().map(|m| m.len()).unwrap_or(0);
                    if size == 0 {
                        println!("Is empty file - {}", entry.path().display());
                        count_empty_file += 1;
                    }
                }
            }
            Err(err) => println!("ERROR: {}", err),
        }
    }

    println!("Найдено пустых директорий: {}", count_empty_dir);
    println!("Найдено пустых файлов: {}", count_empty_file);

    println!("Время выполнения: {:.2?}", start.elapsed());

    Ok(())
}
