#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
test ! -e core
root="$(cd ../.. && pwd)"
# An explicit target directory allows both executables to be found without PATH.
target="${CARGO_TARGET_DIR:-$root/target/observation-workbench}"
mkdir -p "$target";target="$(cd "$target" && pwd)"
(cd "$root" && cargo build --locked --offline --target-dir "$target/root" --bin ruat)
(cd view && cargo build --locked --offline --target-dir "$target/view" --bin ruat-workbench-observation)
python3 -B verify_workbench.py "$target/root/debug/ruat" "$target/view/debug/ruat-workbench-observation" "$@"
