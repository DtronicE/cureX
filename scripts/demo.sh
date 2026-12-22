#!/bin/sh
set -eu
cargo build --release --locked -q
B=target/release/curex
rm -rf target/demo && mkdir -p target/demo/src target/demo/dst
echo "hello cureX" > target/demo/src/note.txt
$B init target/demo/dst
$B sync target/demo/src target/demo/dst --dry-run
$B sync target/demo/src target/demo/dst
echo "second line" >> target/demo/src/note.txt
$B sync target/demo/src target/demo/dst --json
$B verify target/demo/src target/demo/dst
