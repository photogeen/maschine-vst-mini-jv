#!/bin/sh
set -eu
mkdir -p target/engine
for f in upstream/engine_*.cpp bridge.cpp; do
 o="target/engine/$(basename "$f").o"
 if [ ! -f "$o" ] || [ "$f" -nt "$o" ] || [ -n "$(find upstream/dsp -newer "$o" -print -quit)" ]; then
 zig c++ -target x86_64-linux-gnu.2.35 -Iupstream -O2 -std=c++17 -fPIC -fvisibility=hidden -fwrapv -w -c "$f" -o "$o"
 fi
done
zig ar rcs target/engine/libjv.a target/engine/*.o
