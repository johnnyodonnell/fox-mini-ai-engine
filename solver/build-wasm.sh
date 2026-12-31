#!/usr/bin/env bash
# Builds the solver for the browser. The result is kept in the repo, so running the app
# doesn't take Rust.
set -e
cd "$(dirname "$0")"
export PATH="$PATH:$HOME/.cargo/bin"
cargo build --release --lib --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/fox_mini_solver.wasm ../src/bot/solver.wasm
