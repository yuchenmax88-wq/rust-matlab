#!/usr/bin/env bash
set -euo pipefail
for binary in "$@"; do
  printf '\n== %s ==\n' "$(basename "$binary")"
  file "$binary"
  readelf -h "$binary" | grep -E 'Class:|Machine:'
  readelf -l "$binary" | grep 'Requesting program interpreter'
  readelf -d "$binary" | grep NEEDED
  readelf --version-info "$binary" | grep -oE 'GLIBC_[0-9]+([.][0-9]+)+' | sort -Vu
  sha256sum "$binary"
done
