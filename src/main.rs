mod cli;
mod entities;
mod remover;
mod scanner;

use anyhow::Result;
use clap::Parser;
use std::time::Instant;

fn main() {
    if let Err(e) = run() {
        eprintln!("Error: {:#}", e);
        std::process::exit(1);
    }
    cli::pause();
}

fn run() -> Result<()> {
    let start = Instant::now();
    let args = cli::Cli::parse();

    if !args.path.exists() {
        anyhow::bail!("Path does not exist: {}", args.path);
    }
    if !args.path.is_dir() {
        anyhow::bail!("Path is not a directory: {}", args.path);
    }

    println!("Scanning: {}\n", args.path);
    let scan_result = scanner::scan(&args.path)?;

    println!("\n{}", scan_result);
    println!("Scan time: {:.2?}\n", start.elapsed());

    if scan_result.is_empty() {
        println!("No empty items found.");
        return Ok(());
    }

    let should_delete = if args.apply {
        println!(
            "Mode: immediate deletion ({}).",
            if args.trash { "trash" } else { "permanent" }
        );
        true
    } else {
        println!("Mode: dry-run (use --apply to delete)");
        cli::confirm_deletion(scan_result.total_items())?
    };

    if should_delete {
        let removal_start = Instant::now();
        let report = remover::remove(&scan_result, args.trash);
        println!("\n{}", report);
        println!("Removal time: {:.2?}", removal_start.elapsed());

        if !report.success() {
            anyhow::bail!("Removal completed with errors");
        }
    } else {
        println!("Deletion cancelled.");
    }

    println!("\nTotal time: {:.2?}", start.elapsed());
    Ok(())
}
