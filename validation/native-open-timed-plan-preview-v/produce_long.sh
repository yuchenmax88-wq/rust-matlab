#!/usr/bin/env bash
set -euo pipefail
HERE=$(cd "$(dirname "$0")" && pwd)
BIN=$1
CORPUS=$2
mkdir -p "$CORPUS"
DECK="$HERE/fixtures/open_long.txt"
"$BIN" native-physics-open-timed-plan "$DECK" --observe-all --resident-bytes 268435456 --work-credits 1000000000000 --payload-bytes 268435456 --metadata-bytes 1000000 --owner-slots 512 --pin-slots 512 --reservation-slots 512 --input-bytes "$(wc -c < "$DECK")" --response-bytes 134217728 > "$CORPUS/open_long.ndjson" 2> "$CORPUS/open_long.stderr"
test ! -s "$CORPUS/open_long.stderr"
sha256sum "$CORPUS/open_long.ndjson"
