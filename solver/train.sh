#!/usr/bin/env bash
# Trains the Hard bot again, and replaces its tables in the app. It takes 32 GB of memory,
# and about 9 minutes a rank with 20 cores.
#
#   ./train.sh           all five ranks that can be turned up
#   ./train.sh 0 4       only some of them: 0 is the 10, and 4 the ace
set -e
cd "$(dirname "$0")"
export PATH="$PATH:$HOME/.cargo/bin"
# Both make it faster: all of this computer's instructions, and big memory pages.
export RUSTFLAGS="-C target-cpu=native" GLIBC_TUNABLES=glibc.malloc.hugetlb=1
tables=target/tables
mkdir -p $tables
cargo build --release --bins
for rank in ${@:-0 1 2 3 4}; do
  target/release/train "$rank" $tables
  for seat in 0 1; do
    gzip -9 -n < $tables/$rank-$seat.bin > ../src/bot/tables/$rank-$seat.bin
  done
done
