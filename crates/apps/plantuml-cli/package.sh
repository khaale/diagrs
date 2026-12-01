#!/bin/sh
# Build the standalone archive for the declared native release target.
set -eu

if [ "$#" -ne 2 ]; then
    echo "Usage: $0 aarch64-apple-darwin OUTPUT_DIR" >&2
    exit 2
fi
target=$1
case "$target" in
    aarch64-apple-darwin) ;;
    *) echo "Unsupported PlantUML release target: $target" >&2; exit 2 ;;
esac
out=$2
mkdir -p "$out"
out=$(cd "$out" && pwd)
app=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
repo=$(CDPATH= cd -- "$app/../../.." && pwd)
version=$(sed -n 's/^version = "\([^"]*\)"/\1/p' "$app/Cargo.toml")
name="plantuml-$version-$target"
stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT

cd "$repo"
cargo build --locked --release --package diagrs-plantuml-cli \
    --target "$target" --target-dir "$repo/target"
mkdir "$stage/$name"
install -m 755 "$repo/target/$target/release/plantuml" "$stage/$name/plantuml"
cp "$app/README.md" "$stage/$name/README.md"
cp "$app/assets/OFL.txt" "$stage/$name/GolosText-OFL.txt"
cp "$repo/crates/notations/plantuml/stdlib/c4/LICENSE" "$stage/$name/C4-LICENSE"
cp "$repo/crates/notations/plantuml/stdlib/themes/CERULEAN-LICENSE" "$stage/$name/Cerulean-MIT.txt"
mkdir "$stage/$name/creole-licenses"
cp "$repo/crates/notations/plantuml/assets/creole/README.md" "$stage/$name/creole-licenses/"
cp "$repo/crates/notations/plantuml/assets/creole/Open-Iconic-LICENSE.txt" "$stage/$name/creole-licenses/"
tar -czf "$out/$name.tar.gz" -C "$stage" "$name"
printf '%s\n' "$out/$name.tar.gz"
