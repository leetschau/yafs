# AGENTS.md

Guidelines for AI coding agents working in this repository.

## Project Overview

`file-sync` is a Rust CLI tool for inventorying, comparing, and copying file
trees. It has three subcommands:

1. **scan** — Recursively walk a folder up to a configurable depth,
   hash every file, and emit a JSON manifest. Usage: `file-sync scan <FOLDER>
   [--depth N] [--out manifest.json]`.
2. **compare** — Read two manifests produced by `scan` and emit a JSON file
   listing entries present in `<src>` but absent from `<dst>` (by relative path
   and hash). Usage: `file-sync compare <src.json> <dst.json> [--out diff.json]`.
3. **copy** — Read a diff JSON produced by `compare` and copy the listed files,
   recreating their folder structure, into a destination path. Usage:
   `file-sync copy <diff.json> <DEST> [--from <SRC_DIR>] [--pick]`. With
   `--pick`, a searchable multi-select prompt (via `inquire`) lets the user
   choose a subset of files to copy.

The manifest schema (shared by `scan` output and `compare` input) is an array
of objects:

```json
[
  { "path": "relative/path/to/file", "hash": "<hex digest>", "size": 1234 }
]
```

## Build, Lint, and Test Commands

Standard Cargo workflow. Run all of these before declaring a task complete.

| Task                | Command                          |
| ------------------- | -------------------------------- |
| Build (debug)       | `cargo build`                    |
| Build (release)     | `cargo build --release`          |
| Run                 | `cargo run -- <args>`            |
| Check (fast)        | `cargo check`                    |
| Lint                | `cargo clippy --all-targets -- -D warnings` |
| Format check        | `cargo fmt -- --check`           |
| Format apply        | `cargo fmt`                      |
| Run all tests       | `cargo test`                     |
| Run a single test   | `cargo test <test_name>`         |
| Run tests in module | `cargo test path::to::module::`  |
| Docs build          | `cargo doc --no-deps`            |

- Prefer `cargo check` during iterative development for fast feedback.
- Always run `cargo clippy` with `-D warnings` and `cargo fmt --check` before
  finishing; code that triggers warnings is not complete.
- When a test fails, run that single test by name for tight feedback loops.
- Add new dependencies via `cargo add <crate>`, then commit `Cargo.toml` and
  the updated `Cargo.lock`.

### Nix Environment

If a `flake.nix` or `shell.nix` is later added, prefix all dev-tool commands
with `nix develop --command` (e.g. `nix develop --command cargo test`), per the
global agent rules. Git and shell builtins are never wrapped.

## Recommended Dependencies

Choose mature, widely-used crates; pin exact versions in `Cargo.toml`.

- `clap` (derive) — CLI argument parsing and subcommands.
- `serde` + `serde_json` — manifest/diff serialization.
- `walkdir` — recursive directory traversal with depth control.
- `sha2` (or `blake3` for speed) — file content hashing.
- `anyhow` — error handling for the application binary.
- `thiserror` — typed errors in library code.
- `inquire` — interactive multi-select for the `--pick` option.
- `chrono` — human-readable date formatting in the picker.

Keep the dependency tree small. Avoid pulling in crates for trivial tasks the
`std` library handles.

## Project Layout

```
src/
  main.rs        # entrypoint: parses CLI, dispatches subcommands
  cli.rs         # clap argument definitions
  scan.rs        # folder walking + hashing, manifest output
  compare.rs     # manifest diffing
  copy.rs        # file copying with structure preservation
  picker.rs      # interactive selection trait + inquire impl + display
  model.rs       # shared serde structs (Entry, Manifest, Diff)
  error.rs       # error types (if using thiserror)
tests/           # integration tests, one file per subcommand
```

`main.rs` must stay thin: parse args, call a library function, and report
errors. Put all logic in library modules so it is unit-testable without
spawning the binary.

## Code Style

Follow standard Rust idioms and `rustfmt` defaults.

### Formatting

- Use `rustfmt` defaults: 4-space indent, 100-char line width (set
  `max_width = 100` in `rustfmt.toml` if you want it enforced).
- No trailing whitespace; files end with a newline.

### Imports

- Order `use` statements in blocks separated by blank lines:
  1. `std` and third-party crates (alphabetical).
  2. `crate`-local modules (`use crate::...`).
- Group `use` for the same crate together; prefer `{a, b}` grouping.
- Place all `use` at the top of the file/module, never inline.

### Naming

- `snake_case` for functions, methods, variables, modules, files.
- `CamelCase` (a.k.a. `UpperCamelCase`) for types, traits, enums, structs.
- `SCREAMING_SNAKE_CASE` for `const` and `static`.
- Module file names are `snake_case.rs` matching the module name.

### Types

- Prefer concrete, descriptive types over `String`/`Vec<u8>` everywhere
  (e.g. newtypes for relative paths or hashes when it aids clarity).
- Use `&str` and `&[T]` for function parameters that only read.
- Prefer `Path`/`PathBuf` for all filesystem paths—never raw `String`.
- Derive or implement `Debug`, `Clone`, and `serde::{Serialize,
  Deserialize}` on data model structs.
- Avoid `unwrap()`/`expect()` outside of tests; propagate errors with `?`.

### Error Handling

- Application (`main.rs`/binary): return `anyhow::Result` and let `main`
  print errors via `fn main() -> Result<()>`.
- Library modules: define typed errors with `thiserror::Error` and return
  `Result<T, MyError>`.
- Never use `panic!`, `unwrap`, or `expect` for recoverable conditions in
  library code. Use `.context(...)` (anyhow) to annotate failures with
  file paths or operation context.
- Handle missing files, permission errors, and malformed JSON gracefully with
  clear messages including the offending path.

### Control Flow and Concurrency

- Use iterators over explicit `for` loops with index variables.
- For scanning large trees, consider parallel hashing via `rayon` only if
  profiling shows hashing is a bottleneck; keep the default sequential and
  deterministic.
- I/O is fallible—bubble errors up rather than silently skipping files. If
  skipping is desired, make it an explicit, logged decision.

## Testing

- Unit tests live in `#[cfg(test)] mod tests` blocks at the bottom of each
  module.
- Integration tests live in `tests/` and exercise the full subcommand flow on
  temp directories (use `tempfile` for scratch paths).
- Test with small fixture files whose hashes are known/computed independently.
- Every public function and every error path should have at least one test.
- Run `cargo test` before finishing any change.

## Git and Commits

- Never commit unless explicitly asked.
- Do not commit `target/`; ensure a `.gitignore` with at least `/target`.
- Keep commits focused; write messages in the imperative mood
  (e.g. "Add depth limit to scan command").
