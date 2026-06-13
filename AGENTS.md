# AGENTS.md

## What this is

`walk-dead` is a CLI tool that finds and removes empty files and directories. It uses the `trash` crate for safe deletion and respects `.gitignore` patterns via the `ignore` crate.

## Build & run

```bash
cargo build
cargo run -- <PATH>          # dry-run scan + prompt
cargo run -- <PATH> --apply  # delete without prompt
cargo run -- <PATH> -t       # move to trash instead of permanent delete
cargo run -- <PATH> -a -t    # combine flags
```

## Testing

No test suite exists. Run `cargo check` and `cargo clippy` for validation.

## Code structure

- `src/main.rs` — entrypoint, orchestrates scan → confirm → remove flow
- `src/cli.rs` — clap CLI definition (`Cli` struct), stdin confirmation
- `src/scanner.rs` — walks directory tree with `ignore::Walk`, checks emptiness in parallel via rayon
- `src/remover.rs` — deletes empty items (parallel rayon), builds `RemovalReport`
- `src/entities.rs` — `ScanResult` data type

## Key behaviors

- Uses `camino::Utf8Path`/`Utf8PathBuf` throughout (not `std::path::Path`)
- Respects `.gitignore` — hidden/ignored dirs are skipped during scan
- Directories are checked via `read_dir` (truly empty), files via metadata length == 0
- Removal re-checks emptiness before deleting (safe against concurrent changes)
- `pause()` at end waits for Enter before exiting (Windows-friendly CLI UX)

## Edition

Rust edition 2024 — ensure toolchain supports it.
