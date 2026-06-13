use anyhow::{Context, Result};
use camino::Utf8PathBuf;
use clap::Parser;
use std::io::{self, Write};

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
pub struct Cli {
    /// Путь к директории для анализа
    #[arg(value_name = "PATH")]
    pub path: Utf8PathBuf,
    // Приступить к исправлению (удалению) сразу после анализа, без подтверждения
    // #[arg(value_name = "FIX")]
    // pub fix: bool,
}

pub fn input(msg: &str) -> Result<String> {
    print!("{} ", msg);
    io::stdout().flush()?;

    let mut input = String::new();

    io::stdin()
        .read_line(&mut input)
        .context("Не удалось прочитать ввод")?;

    Ok(input)
}

pub fn ask_confirm(msg: &str) -> Result<bool> {
    print!("{} (yes/no): ", msg);
    io::stdout().flush()?;

    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .context("Не удалось прочитать ввод")?;

    let trimmed = input.trim().to_lowercase();
    Ok(trimmed == "yes" || trimmed == "y")
}
