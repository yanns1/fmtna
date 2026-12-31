#!/bin/sh

set -e

app="fmtna"

echo "Compiling..."
cargo build --release 2>/dev/null || (echo "Compilation failed :(" && exit 1)

cd "$(dirname "$0")"
src="$(pwd)/target/release/$app"
dst="$HOME/.local/bin/$app"
cp "$src" "$dst" || (echo "Failed to copy $src to $dst :(" && exit 1)

echo "$app successfully installed! ($dst)"
