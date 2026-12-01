#!/bin/sh
set -eu

if [ "$#" -ne 1 ]; then
    echo "Usage: $0 OUTPUT_DIRECTORY" >&2
    exit 2
fi

package_dir=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
repo_root=$(CDPATH= cd -- "$package_dir/../../.." && pwd)
mkdir -p "$1"
output=$(CDPATH= cd -- "$1" && pwd)
target=$(rustc -vV | sed -n 's/^host: //p')
case "$target" in
    aarch64-apple-darwin) ;;
    *) echo "Unsupported native release target: $target" >&2; exit 2 ;;
esac

stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT
cd "$repo_root"
cargo build --locked --release --target "$target" --target-dir "$stage/build" -p diagrs-cli
binary="$stage/build/$target/release/diagrs"
version=$("$binary" --version | cut -d ' ' -f 2)
archive="$output/diagrs-$version-$target.tar.gz"

prefix="$stage/prefix"
share="$prefix/share/diagrs"
mkdir -p "$prefix/bin" "$share"
cp "$binary" "$prefix/bin/diagrs"
cp "$package_dir/assets/"*.txt "$share/"
cp "$package_dir/README.md" "$share/"
cp crates/diagrs/schemas/inspection-v[12].schema.json "$share/"
mkdir "$share/plantuml-toy"
themes=crates/notations/plantuml/stdlib/themes
cp "$themes/LICENSE" "$themes/CERULEAN-LICENSE" "$themes/README.md" "$share/plantuml-toy/"
tar -czf "$archive" -C "$prefix" bin share
printf '%s\n' "$archive"
