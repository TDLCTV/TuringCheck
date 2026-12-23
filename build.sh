#!/usr/bin/env bash
# Builds TuringCheck on Linux and installs it in release/ (turingcheck and turingcheck-mcp).
# Usage: ./build.sh
set -euo pipefail
cd "$(dirname "$(readlink -f "$0")")"

if ! command -v cargo >/dev/null; then
    echo "Rust is not installed: see https://rustup.rs" >&2
    exit 1
fi
if ! pkg-config --exists webkit2gtk-4.1 2>/dev/null; then
    echo "WebKitGTK 4.1 is missing: see the list of packages in README.md" >&2
    exit 1
fi

cargo build --release -p turingcheck -p turingcheck-mcp
bin="${CARGO_TARGET_DIR:-target}/release"
mkdir -p release
# A program that is running keeps its old file until it is restarted.
for program in turingcheck turingcheck-mcp; do
    install -m 755 "$bin/$program" "release/$program.new"
    mv -f "release/$program.new" "release/$program"
done
echo "Done: $PWD/release/turingcheck"
