use anyhow::Result;
use camino::Utf8PathBuf;
use clap::Parser;
use std::io::{self, Write};

#[derive(Parser, Debug)]
#[command(
    name = "walk-dead",
    version,
    about = "Finds and removes empty files and directories",
    long_about = None
)]
pub struct Cli {
    #[arg(value_name = "PATH")]
    pub path: Utf8PathBuf,

    #[arg(long, short = 'a', help = "Apply deletion without confirmation")]
    pub apply: bool,

    #[arg(
        long,
        short = 'c',
        help = "Scan and delete until there are no more empty entities"
    )]
    pub cycle: bool,

    #[arg(long, short = 't', help = "Move to trash instead of permanent delete")]
    pub trash: bool,
}

pub fn confirm_deletion(count: usize) -> Result<bool> {
    print!("\nDelete {} items? [y/N]: ", count);
    io::stdout().flush()?;

    let mut input = String::new();
    io::stdin().read_line(&mut input)?;

    let trimmed = input.trim().to_lowercase();
    Ok(matches!(trimmed.as_str(), "y" | "yes"))
}

pub fn pause() {
    print!("\nPress Enter to exit...");
    let _ = io::stdout().flush();
    let mut buf = String::new();
    let _ = io::stdin().read_line(&mut buf);
}
