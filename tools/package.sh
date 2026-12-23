#!/usr/bin/env bash
# Builds TuringCheck on Linux, then writes the portable package (tar.gz) and the Debian/Ubuntu package (deb)
# in the folder of the version: dist/<version>/, or dist/nightly/<name>/ for a nightly.
# Usage: tools/package.sh [--skip-build]
# Build on the oldest system to support: the programs also run on newer ones, not on older ones.
set -euo pipefail
cd "$(dirname "$(readlink -f "$0")")/.."
root="$PWD"

# The version is the one of the Cargo workspace.
version="$(sed -n 's/^version *= *"\([^"]*\)".*/\1/p' Cargo.toml | head -n 1)"
[ -n "$version" ] || { echo "Version not found in Cargo.toml" >&2; exit 1; }
# A nightly is built and named with its full name; Debian puts "~" before the final version.
version="${TURINGCHECK_NIGHTLY:-$version}"
[ "$(uname -m)" = "x86_64" ] || { echo "Only x86_64 is packaged for now" >&2; exit 1; }

# The programs given to others must not carry the folders of the machine that built them.
sep=$'\x1f'
export CARGO_ENCODED_RUSTFLAGS="--remap-path-prefix=$HOME=home${sep}--remap-path-prefix=$root=.${sep}--remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=cargo"
if [ "${1:-}" != "--skip-build" ]; then
    cargo build --release -p turingcheck -p turingcheck-mcp
fi

bin="${CARGO_TARGET_DIR:-target}/release"
name="TuringCheck-$version-linux-x64"
stage="$(mktemp -d)"
trap 'rm -rf "$stage"' EXIT
chmod 755 "$stage"
out="dist/$version"
[ -z "${TURINGCHECK_NIGHTLY:-}" ] || out="dist/nightly/$version"
mkdir -p "$out"

# Portable package.
portable="$stage/$name"
install -Dm755 "$bin/turingcheck" "$portable/turingcheck"
install -Dm755 "$bin/turingcheck-mcp" "$portable/turingcheck-mcp"
install -Dm644 app/icons/icon.png "$portable/turingcheck.png"
for doc in README.md README.fr.md CHANGELOG.md LICENSE docs/MCP.md; do
    install -Dm644 "$doc" "$portable/$doc"
done
tar -C "$stage" --owner=0 --group=0 --numeric-owner -czf "$out/$name.tar.gz" "$name"

# Debian/Ubuntu package. Both programs stay in one folder: they look for each other there.
deb="$stage/deb"
install -Dm755 "$bin/turingcheck" "$deb/usr/lib/turingcheck/turingcheck"
install -Dm755 "$bin/turingcheck-mcp" "$deb/usr/lib/turingcheck/turingcheck-mcp"
mkdir -p "$deb/usr/bin"
ln -s ../lib/turingcheck/turingcheck "$deb/usr/bin/turingcheck"
ln -s ../lib/turingcheck/turingcheck-mcp "$deb/usr/bin/turingcheck-mcp"
size="$(identify -format '%wx%h' app/icons/icon.png 2>/dev/null || true)"
[ -n "$size" ] || size="$(file app/icons/icon.png | sed -n 's/.* \([0-9]*\) x \([0-9]*\),.*/\1x\2/p')"
install -Dm644 app/icons/icon.png "$deb/usr/share/icons/hicolor/$size/apps/turingcheck.png"
install -Dm644 installer/TuringCheck.desktop "$deb/usr/share/applications/TuringCheck.desktop"
for doc in README.md README.fr.md CHANGELOG.md docs/MCP.md; do
    install -Dm644 "$doc" "$deb/usr/share/doc/turingcheck/$(basename "$doc")"
done
install -Dm644 LICENSE "$deb/usr/share/doc/turingcheck/copyright"

# The libraries really used by the programs give the dependencies.
mkdir -p "$stage/shlibs/debian"
printf 'Source: turingcheck\n\nPackage: turingcheck\nArchitecture: amd64\n' > "$stage/shlibs/debian/control"
depends="$(cd "$stage/shlibs" && dpkg-shlibdeps -O "$deb/usr/lib/turingcheck/turingcheck" "$deb/usr/lib/turingcheck/turingcheck-mcp" | sed -n 's/^shlibs:Depends=//p')"
[ -n "$depends" ] || { echo "Dependencies not found" >&2; exit 1; }
mkdir -p "$deb/DEBIAN"
cat > "$deb/DEBIAN/control" <<EOF
Package: turingcheck
Version: ${version/-nightly/~nightly}
Section: devel
Priority: optional
Architecture: amd64
Maintainer: TDLCTV <noreply@users.noreply.github.com>
Installed-Size: $(du -sk "$deb/usr" | cut -f1)
Depends: $depends
Recommends: xdg-desktop-portal, xdg-utils, dbus-bin | dbus
Homepage: https://github.com/TDLCTV/TuringCheck
Description: Manual test checklists shared with AI assistants
 The assistant lists what only a human can check; you test, then validate or
 report a problem with a note or a screenshot.
EOF
dpkg-deb --root-owner-group --build "$deb" "$out/$name.deb" >/dev/null

for file in "$name.tar.gz" "$name.deb"; do
    (cd "$out" && sha256sum "$file" | tee "$file.sha256")
done
