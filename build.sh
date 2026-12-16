#!/bin/sh
set -eu
cd "$(dirname "$0")"
python3 params.py
sh engine.sh
export CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_LINKER="$PWD/zigcc"
cargo build --locked --release --target x86_64-unknown-linux-gnu --lib --example probe
dest="SD/Native Instruments/VST/MINI-JV.vst3/Contents/x86_64-linux"
mkdir -p "$dest"
cp target/x86_64-unknown-linux-gnu/release/libmini_jv.so "$dest/MINI-JV.so"
