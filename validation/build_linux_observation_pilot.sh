#!/usr/bin/env bash
# Independent Linux packaging only. Original manifests and lockfiles remain unchanged.
set -euo pipefail
if [[ $# != 2 ]]; then
    printf 'usage: %s SOURCE_ROOT ABSOLUTE_FRESH_TARGET_DIR\n' "$0" >&2
    exit 2
fi
src="$(realpath -e "$1")"
target="$2"
[[ "$target" = /* && ! -e "$target" && -d "$(dirname "$target")" ]]
view=tools/recorded-observation/view
obs=tools/recorded-observation
[[ -f "$src/Cargo.toml" && -f "$src/$view/Cargo.toml" ]]
cargo_home="$(realpath -e "${CARGO_HOME:-$HOME/.cargo}")"
rustup_home="$(realpath -e "${RUSTUP_HOME:-$HOME/.rustup}")"

# Cargo path dependencies outside the original helper's workspace use absolute
# path identities. Give just this *build* one workspace containing all four crates.
# Use real copies and a fresh random directory, not a fixed absolute path or symlink.
stage="$(mktemp -d -- "$(realpath -e "${TMPDIR:-/tmp}")/ruat-observation-stage.XXXXXXXX")"
trap 'rm -rf -- "$stage"' EXIT
parts=(Cargo.toml src "$obs/vendor" "$obs/authority" "$view/.cargo/config.toml" "$view/Cargo.lock")
for member in typed adapter view; do
    parts+=("$obs/$member/Cargo.toml" "$obs/$member/src")
done
for part in "${parts[@]}"; do
    case "$stage/" in "$src/$part/"*) echo 'TMPDIR overlaps a packaging source input' >&2; exit 2;; esac
done
tar -C "$src" -cf - -- "${parts[@]}" | tar -C "$stage" -xf -
cat >>"$stage/Cargo.toml" <<'TOML'

[workspace]
resolver = "3"
members = ["tools/recorded-observation/typed", "tools/recorded-observation/adapter", "tools/recorded-observation/view"]
TOML
cp -- "$stage/$view/Cargo.lock" "$stage/Cargo.lock"
# Existing offline build settings. Never edit ELF contents or override rustc crate IDs.
printf -v CARGO_ENCODED_RUSTFLAGS '%s\x1f%s\x1f%s' \
    "--remap-path-prefix=$stage=/ruat/source" \
    "--remap-path-prefix=$cargo_home=/ruat/cargo" \
    "--remap-path-prefix=$rustup_home=/ruat/toolchain"
export CARGO_ENCODED_RUSTFLAGS CARGO_PROFILE_RELEASE_STRIP=symbols CARGO_INCREMENTAL=0
export CARGO_PROFILE_RELEASE_LTO=true CARGO_PROFILE_RELEASE_CODEGEN_UNITS=1 CARGO_PROFILE_RELEASE_OPT_LEVEL=s
unset RUSTFLAGS
cd "$stage/$view"
cargo build --locked --offline --release --bin ruat-workbench-observation --target-dir "$target"
