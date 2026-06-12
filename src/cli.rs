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
}
