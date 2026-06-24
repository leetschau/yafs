# Yet Another File Sync Tool

A Rust CLI tool for inventorying, comparing, and copying file trees. It scans
a folder and produces a content-addressed manifest (path + hash + size),
diffs two manifests to find what's missing, and copies the missing files while
preserving their folder structure.

## Features

- **Scan** — Recursively walk a directory, hash every file, and emit a JSON
  manifest with relative paths, content hashes, and file sizes.
- **Compare** — Diff two manifests to find files present in a source but
  missing from a destination (by path and hash).
- **Copy** — Read a diff and copy the listed files into a destination path,
  recreating their original folder structure.

## Installation

### From source

Requires a working [Rust](https://www.rust-lang.org/) toolchain (1.70+).

```sh
git clone <repo-url>
cd file-sync
cargo build --release
```

The binary will be at `target/release/file-sync`. Copy it somewhere on your
`PATH` to install globally.

### From crates.io

```sh
cargo install file-sync
```

## Usage

### scan

Recursively walk a folder and emit a JSON manifest.

```sh
file-sync scan ./my-folder --out manifest.json
```

Limit traversal depth:

```sh
file-sync scan ./my-folder --depth 3 --out manifest.json
```

#### Manifest format

An array of objects, one per file:

```json
[
  { "path": "docs/readme.txt", "hash": "9f86d081884c7d65...", "size": 1234, "modified": 1782096888 },
  { "path": "src/main.rs",     "hash": "a1b2c3d4e5f6a7b8...", "size": 5678, "modified": 1782097000 }
]
```

`modified` is a Unix timestamp (seconds); it is optional and omitted by
`compare` when the source manifest lacks it.

### compare

Find files in a source manifest that are missing from a destination manifest.

```sh
file-sync compare src-manifest.json dst-manifest.json --out diff.json
```

A file is considered "missing" if its relative path is absent from the
destination, or if the path exists but the hash differs (content changed).

#### Diff format

```json
[
  { "path": "docs/readme.txt", "hash": "9f86d081884c7d65...", "size": 1234 }
]
```

### copy

Copy the files listed in a diff into a destination path, recreating their
folder structure. `--from` is the source base directory the relative paths in
the diff are resolved against.

```sh
file-sync copy diff.json ./destination/ --from /data/project
```

Interactively pick which files to copy. A searchable multi-select list shows
each file's index, size, and modification date:

```sh
file-sync copy diff.json ./destination/ --from /data/project --pick
```

## Typical workflow

```sh
# 1. Inventory the source machine
file-sync scan /data/project --out src.json

# 2. Inventory the destination machine
file-sync scan /backup/project --out dst.json

# 3. Find what the destination is missing
file-sync compare src.json dst.json --out diff.json

# 4. Copy the missing files (transfer diff.json + source to the destination)
file-sync copy diff.json /backup/project --from /data/project
```

### Portable / cross-distro binary

When building on NixOS, the resulting binary embeds a Nix-store path as its
dynamic linker (`/nix/store/.../ld-linux-x86-64.so.2`), so it fails with "does
not exist or could not be executed" on non-Nix hosts (e.g. Ubuntu Server).

The included `release.sh` script builds the release binary and rewrites the ELF
interpreter to the target system's standard `/lib64/ld-linux-x86-64.so.2`,
producing a binary that runs on any glibc ≥ 2.34 Linux:

```sh
./release.sh
# → target/release/file-sync-portable
```

Then `scp` the patched binary to the server:

```sh
scp target/release/file-sync-portable server:/path/to/file-sync
```

To patch an existing release binary manually:

```sh
patchelf --set-interpreter /lib64/ld-linux-x86-64.so.2 \
         --remove-rpath \
         target/release/file-sync
```

## Options

| Flag             | Description                                   | Default        |
| ---------------- | --------------------------------------------- | -------------- |
| `--depth <N>`    | Maximum recursion depth (`scan` only)         | unlimited      |
| `--out <FILE>`   | Output file path (`scan` and `compare`)       | stdout         |
| `--from <DIR>`   | Source base dir (`copy` only)                 | `.`            |
| `--pick`         | Interactively select files (`copy` only)      | off            |
| `-h, --help`     | Print help                                    |                |
| `-V, --version`  | Print version                                 |                |

## License

MIT
