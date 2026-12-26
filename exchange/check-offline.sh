#!/usr/bin/env bash
# Independent opt-in exchange gate. No adapter dependencies enter the compute crate.
set -euo pipefail
cd "$(dirname "$0")"
[ "$#" = 1 ] || { echo "usage: bash exchange/check-offline.sh NEW_EVIDENCE_DIRECTORY" >&2; exit 2; }
case "$1" in /*) evidence="$1";; *) echo "absolute new evidence directory required" >&2; exit 2;; esac
[ ! -e "$evidence" ] || { echo "evidence directory already exists" >&2; exit 2; }
mkdir "$evidence"
for crate in fig-r2024b mlx-content slx-members slx-r2024b; do
  (
    cd "$crate" &&
    cargo fmt --check &&
    cargo clippy --locked --offline --all-targets -- -D warnings &&
    cargo test --locked --offline
  ) > "$evidence/$crate.log" 2>&1 || { cat "$evidence/$crate.log" >&2; exit 1; }
done
# Explicit output of cargo into its own requested target avoids dependence on caller CARGO_TARGET_DIR.
cargo build --release --locked --offline --manifest-path mlx-content/Cargo.toml --target-dir "$evidence/mlx-target" > "$evidence/mlx-build.log" 2>&1
python3 mlx-content/validation/synthetic_preview.py "$evidence/mlx-target/release/ruat-mlx-content" "$evidence/mlx-fixtures"
echo "Standalone source-only exchange gates passed; authentic witness tests remain ignored."
