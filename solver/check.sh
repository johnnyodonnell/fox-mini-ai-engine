#!/usr/bin/env bash
# Works out exactly how much a perfect player would gain against the Hard bot, from the
# tables in the app. All ten take about 15 minutes with 20 cores.
#
#   ./check.sh           all of them
#   ./check.sh 2-0       only some of them, by their file names
set -e
cd "$(dirname "$0")"
export PATH="$PATH:$HOME/.cargo/bin" RUSTFLAGS="-C target-cpu=native"
tables=target/tables
mkdir -p $tables
cargo build --release --bins
for file in ${@:-$(cd ../src/bot/tables && ls | sed 's/\.bin$//')}; do
  gzip -dc < ../src/bot/tables/$file.bin > $tables/$file.bin
  target/release/check $tables/$file.bin
done
