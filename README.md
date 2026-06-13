# walk-dead

Finds and removes empty files and directories. Respects `.gitignore` — ignored paths are never touched.

## Features

- **Empty file detection** — files with zero bytes
- **Empty directory detection** — directories with no entries
- **Gitignore-aware** — uses the `ignore` crate, so hidden and gitignored paths are skipped automatically
- **Parallel scanning and deletion** — powered by `rayon`
- **Progress indicators** — spinner during scan, progress bar during analysis and removal
- **Safe modes** — dry-run by default, permanent delete with `--apply`, move-to-trash with `--trash`
- **Concurrent safety** — re-checks emptiness before each deletion, so the result is correct even if something changes mid-run

## Installation

### From source

```bash
cargo install --path .
```

### Build locally

```bash
git clone https://github.com/yourname/walk-dead.git
cd walk-dead
cargo build --release
```

The binary will be in `target/release/walk-dead.exe` (Windows) or `target/release/walk-dead` (Linux/macOS).

## Usage

```
walk-dead <PATH> [OPTIONS]
```

| Flag | Description |
|------|-------------|
| `-a`, `--apply` | Actually delete items (without this flag it's a dry-run) |
| `-t`, `--trash` | Move items to trash instead of permanent deletion |
| `-V`, `--version` | Print version |

### Dry run (default)

Scans the directory and shows what would be deleted without touching anything:

```bash
walk-dead ./my-project
```

Output:

```
Scanning: ./my-project

Empty dirs: 3
Empty files: 7
Scan time: 0.42s

Mode: dry-run (use --apply to delete)
Delete 10 items? [y/N]:
```

### Delete with confirmation

```bash
walk-dead ./my-project --apply
```

Scans, shows results, then asks for confirmation before deleting.

### Delete without confirmation

```bash
walk-dead ./my-project --apply --trash
```

Moves empty items directly to trash without prompting.

### Permanent delete (no trash)

```bash
walk-dead ./my-project -a
```

Permanently removes empty files and directories.

## How it works

1. **Walk** — traverses the directory tree using `ignore::Walk`, which automatically skips `.git` directories and gitignored paths
2. **Classify** — separates entries into files and directories, then checks emptiness in parallel:
   - Files: zero bytes (`metadata.len() == 0`)
   - Directories: no children (`read_dir` returns no entries)
3. **Report** — prints a summary and asks for confirmation (unless `--apply` is set)
4. **Remove** — deletes items in parallel. Before each deletion, re-verifies emptiness to handle race conditions. Errors are collected and reported at the end.

## Example output

```
Scanning: C:\Users\me\project

⠁ [00:00:03] Scan complete (4821 items scanned)
Analyzing (4821/4821)
Empty dirs: 5
Empty files: 12
Scan time: 3.21s

Mode: dry-run (use --apply to delete)
Delete 17 items? [y/N]: y

Removing (17/17)
Removed directories: 5
Removed files: 12
Removal time: 0.03s

Total time: 3.47s
```

## License

MIT
