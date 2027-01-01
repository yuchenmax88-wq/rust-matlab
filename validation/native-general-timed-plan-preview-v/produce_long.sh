#!/usr/bin/env bash
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd); bin=$1; out=$2
mkdir -p "$out"
f="$here/fixtures/general_long.txt"
"$bin" native-physics-general-timed-plan "$f" --observe-all --resident-bytes 268435456 --work-credits 1000000000000 --payload-bytes 268435456 --metadata-bytes 1000000 --owner-slots 512 --pin-slots 512 --reservation-slots 512 --input-bytes "$(wc -c < "$f")" --response-bytes 134217728 --correction-profile ordinary-f64 --correction-scaling none --correction-fill-slots 4 --solve-audit exact-componentwise --solve-relative-tolerance 0 --terminal-scaling none --terminal-fill-slots 4 > "$out/general_long.ndjson" 2>"$out/general_long.stderr"
test ! -s "$out/general_long.stderr"
sha256sum "$out/general_long.ndjson"
