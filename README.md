# walk-dead 🧟

A blazing-fast CLI tool written in Rust to find and eliminate empty files and directories. Respects `.gitignore` — ignored paths are never touched.

## ✨ Features

* **Blazing Fast** — utilizes multi-threaded filesystem traversal (`ignore` crate) and parallel processing (`rayon`) for maximum performance and minimal memory footprint.
* **Deep Cleaning (`--cycle`)** — automatically re-scans and removes newly emptied parent directories in a loop until the tree is completely clean.
* **Smart Deletion Strategy** — removes independent files in parallel, while directories are sorted by depth and removed bottom-up to prevent filesystem race conditions.
* **Gitignore-aware** — hidden and gitignored paths are skipped automatically.
* **Safe Modes** — interactive dry-run by default, immediate permanent delete with `--apply`, and move-to-trash support with `--trash`.
* **Concurrent Safety** — re-checks emptiness immediately before deletion, ensuring correctness even if external changes occur mid-run.

## 🚀 Installation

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

The binary will be located at `target/release/walk-dead.exe` (Windows) or `target/release/walk-dead` (Linux/macOS).

## 🛠 Usage

```bash
walk-dead <PATH> [OPTIONS]

```

### Options

| Flag | Short | Description |
| --- | --- | --- |
| `--apply` | `-a` | Apply deletion without confirmation (immediate execution). |
| `--cycle` | `-c` | Scan and delete in a loop until no more empty entities remain. |
| `--trash` | `-t` | Move items to the system trash instead of permanent deletion. |
| `--version` | `-V` | Print version information. |
| `--help` | `-h` | Print help information. |

---

### 📖 Examples

#### Interactive Run (Default)

Scans the directory, displays what would be deleted, and asks for your confirmation before taking any action.

```bash
walk-dead ./my-project

```

#### Deep Recursive Cleaning (The Cycle Mode)

If deleting empty directories leaves their parent directories empty, this mode will automatically run another pass to clean them up too. It stops when the tree is entirely free of empty items.

```bash
walk-dead ./my-project --cycle

```

#### Immediate Deletion

Skips the confirmation prompt and permanently deletes empty items right away.

```bash
walk-dead ./my-project --apply

```

#### Safe Trash Mode

Moves empty items to the system trash bin instead of destroying them permanently. Can be combined with `--apply` and `--cycle`.

```bash
walk-dead ./my-project --trash --cycle

```

## ⚙️ How it works

1. **Parallel Walk & Filter** — traverses the directory tree using a multi-threaded `WalkBuilder`. It checks for emptiness (zero bytes for files, no children for directories) directly during the OS read phase, passing only genuinely empty items to the next stage.
2. **Report** — prints a summary of found items and asks for user confirmation (unless `--apply` is set).
3. **Smart Removal** — execution is split into two phases:
* **Files** are deleted concurrently in parallel using `rayon`.
* **Directories** are sorted by depth and deleted sequentially from the deepest level up to the root, ensuring a parent folder isn't removed before its empty children.


4. **Cycle (Optional)** — if the `--cycle` flag is active, the program repeats the entire process until a scan yields zero empty items.

## 📝 License

MIT
