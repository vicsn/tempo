#!/bin/sh
# Run a claim's native Rust tests, compare a fresh extraction, and check every Lean theorem.
set -eu
cd "$(dirname "$0")"
target=${1:?usage: check.sh TARGET}
target_dir=$(cd "$target" && pwd)
stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT
cargo test --locked --features arbitrary --manifest-path "$target_dir/Cargo.toml"
./extract.sh "$target" "$stage"
lib=$(sed -n '/^\[\[lean_lib\]\]/,$ s/^name = "\(.*\)"/\1/p' "$target_dir/lean/lakefile.toml")
diff -ru "$target_dir/lean/$lib/Gen" "$stage"
(cd "$target_dir/lean" && lake -Kjobs=1 build)
