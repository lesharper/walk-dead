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

    let mut cycle_count = 0;
    let mut total_removed_dirs = 0;
    let mut total_removed_files = 0;

    loop {
        cycle_count += 1;
        if args.cycle {
            println!("\n--- Cycle {} ---", cycle_count);
        }

        println!("Scanning: {}", args.path);
        let scan_start = Instant::now();
        let scan_result = scanner::scan(&args.path)?;

        println!("\n{}", scan_result);
        println!("Scan time: {:.2?}\n", scan_start.elapsed());

        if scan_result.is_empty() {
            if cycle_count == 1 {
                println!("No empty items found.");
            } else {
                println!("No more empty items found. Finished cleaning!");
            }
            break;
        }

        let should_delete = if args.apply {
            println!(
                "Mode: immediate deletion ({}).",
                if args.trash { "trash" } else { "permanent" }
            );
            true
        } else {
            println!("Mode: dry-run (use --apply to delete without prompt)");
            cli::confirm_deletion(scan_result.total_items())?
        };

        if should_delete {
            let removal_start = Instant::now();
            let report = remover::remove(&scan_result, args.trash);
            println!("\n{}", report);
            println!("Removal time: {:.2?}", removal_start.elapsed());

            total_removed_dirs += report.removed_dirs.len();
            total_removed_files += report.removed_files.len();

            if !report.success() {
                eprintln!(
                    "Warning: Removal completed with errors. Stopping cycles to prevent infinite loops."
                );
                break;
            }
        } else {
            println!("Deletion cancelled.");
            break; // Если пользователь отменил удаление, выходим из цикла
        }

        if !args.cycle {
            break; // Выходим после первого прохода, если флаг не передан
        }
    }

    println!("\n=== Done ===");
    if args.cycle {
        println!("Total cycles run: {}", cycle_count);
        println!(
            "Total removed overall: {} dirs, {} files",
            total_removed_dirs, total_removed_files
        );
    }
    println!("Total execution time: {:.2?}", start.elapsed());

    Ok(())
}
