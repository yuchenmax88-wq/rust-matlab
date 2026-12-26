#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
test ! -e core
[ -f ../../src/engineering_project/mod.rs ]
(cd view && cargo fmt --package ruat-authorized-project-view -- --check && cargo clippy --all-targets --locked --offline -- -D warnings && cargo test --locked --offline -- --nocapture && cargo build --release --locked --offline)
python3 -B verify_observation_link.py
python3 -B verify_project_view.py
(cd adapter && cargo fmt --package ruat-recording-ingress -- --check && cargo clippy --all-targets --locked --offline -- -D warnings && cargo test --locked --offline && cargo build --release --locked --offline)
python3 -B verify_catalog.py
python3 -B test_ingress.py
(cd typed && cargo test --locked --offline)
