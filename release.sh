#!/usr/bin/env bash
# Build a portable release binary that runs on any glibc >= 2.34 Linux
# (Ubuntu 22.04+). Does NOT require musl or static linking.
#
# Two patches applied:
# 1. Link glibc-2.39 stub objects so the binary drops the GLIBC_2.39 version
#    requirement (those symbols are weak fallbacks in Rust std).
# 2. Rewrite the ELF interpreter to the FHS standard path so non-Nix hosts
#    can load the binary.
set -euo pipefail

OUT="target/release/file-sync-portable"

nix shell nixpkgs#gcc nixpkgs#cargo nixpkgs#rustc nixpkgs#patchelf nixpkgs#binutils -c bash -c '
  set -e
  STUBS="$(pwd)/stubs.o"
  gcc -c stubs.c -o "$STUBS"
  RUSTFLAGS="-C link-arg=$STUBS" cargo build --release

  cp target/release/file-sync target/release/file-sync-portable
  patchelf --set-interpreter /lib64/ld-linux-x86-64.so.2 \
           --remove-rpath target/release/file-sync-portable

  echo "=== Max GLIBC required ==="
  objdump -T target/release/file-sync-portable | grep -oE "GLIBC_[0-9.]+" | sort -V -u | tail -1
'

echo "Done: $OUT"
