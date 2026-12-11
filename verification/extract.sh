#!/bin/sh
# Extract the verification crate verification/TARGET, which compiles production's files under proof
# and the formal modules that state the claims, to Lean with Charon and Aeneas. Writes
# verification/TARGET/lean/LIB/Gen/{Types,Funs}.lean, where LIB is the target's Lean library.
# Coded parent also writes Gen/Release from the locked Commonware archive.
#
# Usage: extract.sh TARGET [OUTPUT_DIR]. An explicit output path must be absolute.
#
# CHARON and AENEAS name the binaries. By default they come from the tool cache that
# `cargo hax tools install charon@nightly-2026.10.31 aeneas@build-2b9e3ea` fills; any Charon and
# Aeneas of those versions work.
set -eu
target=${1:?usage: extract.sh TARGET}
cd "$(dirname "$0")"
awk -f commonware-lock.awk ../Cargo.lock | LC_ALL=C sort | diff -u commonware.lock -
manifest="$PWD/commonware-proof.sha256"
cd "$target"
commonware_gen=
if grep -q '^commonware-verification-simplex = ' Cargo.toml; then
  companion=$(cd ../../../monorepo-simplex-auditable && pwd)
  (cd "$companion" && shasum -a 256 -c "$manifest")
  commonware_gen="$companion/verification/simplex/lean/CommonwareSimplex/Gen"
fi
lib=$(sed -n '/^\[\[lean_lib\]\]/,$ s/^name = "\(.*\)"/\1/p' lean/lakefile.toml)
tools_dir=${XDG_CACHE_HOME:-"$HOME/.cache"}/hax/tools
charon=${CHARON:-"$tools_dir/charon/nightly-2026.10.31/charon"}
aeneas=${AENEAS:-"$tools_dir/aeneas/build-2b9e3ea/aeneas"}

mkdir -p target/llbc
llbc_dir=$(cd target/llbc && pwd)
stage=$(mktemp -d "$llbc_dir/extract.XXXXXX")
trap 'rm -rf "$stage"' EXIT
llbc="$stage/$target.llbc"
"$charon" cargo --preset=aeneas --dest-file "$llbc" -- --locked --lib

"$aeneas" -backend lean -split-files -loops-to-rec -extra-includes CommonwareVerification.Prelude \
  -dest "$stage" -subdir "$lib/Gen" "$llbc"
if [ "$target" = coded-parent ]; then
  python3 -B ../commonware-marshal/extract-release.py "$charon" "$aeneas" "$stage" "$lib"
fi
if [ -n "$commonware_gen" ]; then
  python3 ../link-commonware.py "$stage/$lib/Gen" "$commonware_gen"
fi
out=${2:-"lean/$lib/Gen"}
mkdir -p "$out"
for name in Types Funs; do
  cp "$stage/$lib/Gen/$name.lean" "$out/$name.lean"
done
if [ "$target" = coded-parent ]; then
  mkdir -p "$out/Release"
  cp "$stage/$lib/Gen/Release/"*.lean "$out/Release/"
fi
