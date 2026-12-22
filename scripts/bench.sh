#!/usr/bin/env bash
# Usage: scripts/bench.sh [size_in_MiB]   (Linux or macOS)
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --release --locked -q
BIN="$PWD/target/release/curex"
MIB="${1:-1024}"
W="$(mktemp -d "$PWD/target/bench.XXXXXX")"
trap 'rm -rf "$W"' EXIT
mkdir "$W/src" "$W/dst"
dd if=/dev/urandom of="$W/src/data.bin" bs=1048576 count="$MIB" 2>/dev/null
"$BIN" init "$W/dst" >/dev/null

run() { echo "== $1"; "$BIN" sync "$W/src" "$W/dst" --json; }
drop_cache() {
  sync
  if [ "$(uname)" = Linux ]; then
    # Unprivileged, best-effort eviction of just these two files.
    for f in "$W/src/data.bin" "$W/dst/data.bin"; do
      if [ -f "$f" ]; then dd if="$f" iflag=nocache count=0 2>/dev/null; fi
    done
  else
    sudo purge
  fi
}
change() { printf 'changed!' | dd of="$W/src/data.bin" bs=1 seek=$((MIB * 524288)) conv=notrunc 2>/dev/null; }

drop_cache; run "initial copy (cold)"
run "no changes (warm)"
drop_cache; run "no changes (cold)"
change; run "8 bytes changed (warm)"
printf 'x' | dd of="$W/src/data.bin" bs=1 seek=7 conv=notrunc 2>/dev/null
drop_cache; run "1 byte changed (cold)"
