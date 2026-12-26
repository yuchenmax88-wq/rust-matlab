#!/usr/bin/env bash
# Explicit source-only gate for the additive exchange candidate.
# The caller must have the locked exchange-crate dependencies cached beforehand.
# Does not install dependencies, fetch, alter the core default, or read authentic private fixtures.
set -euo pipefail
cd "$(dirname "$0")"
[ "$#" = 1 ] || { echo "usage: bash exchange/check-offline-integrated.sh NEW_EVIDENCE_DIRECTORY" >&2; exit 2; }
case "$1" in /*) evidence="$1";; *) echo "absolute new evidence directory required" >&2; exit 2;; esac
[ ! -e "$evidence" ] && [ ! -L "$evidence" ] || { echo "evidence path already exists" >&2; exit 2; }
mkdir "$evidence"
crates=(fig-r2024b mlx-content slx-members slx-r2024b zlib-bounded mat7-exact fig-r2024b-v7)
for crate in "${crates[@]}"; do
  (
    cd "$crate" &&
    printf "== %s: fmt ==\n" "$crate" &&
    cargo fmt --check &&
    printf "== %s: clippy ==\n" "$crate" &&
    cargo clippy --locked --offline --all-targets --target-dir "$evidence/$crate-target" -- -D warnings &&
    printf "== %s: test ==\n" "$crate" &&
    cargo test --locked --offline --target-dir "$evidence/$crate-target" &&
    printf "== %s: build ==\n" "$crate" &&
    cargo build --release --locked --offline --target-dir "$evidence/$crate-target"
  ) > "$evidence/$crate.log" 2>&1 || { status=$?; cat "$evidence/$crate.log" >&2; exit "$status"; }
done
printf "== mlx-content: legacy synthetic preview ==\n"
python3 mlx-content/validation/synthetic_preview.py "$evidence/mlx-content-target/release/ruat-mlx-content" "$evidence/mlx-fixtures"
printf "== mat7-exact: independent synthetic export ==\n"
python3 mat7-exact/validation/synthetic_export.py "$evidence/mat7-exact-target/release/ruat-mat7-exact" "$evidence/mat7-export-fixtures"
echo "Seven standalone exchange crates passed source-only gates. Authentic witness tests remain separate and ignored by default; the compute crate and explicit MAT5 feature require separate gates."
