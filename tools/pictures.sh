#!/usr/bin/env bash
# Draws the pictures of the README anew: brand/icon.png and docs/images/hello.jpg. Run it when the engine or films/hello changes how they look.
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -r "$work"' EXIT
cargo build --release -q -p brand -p hello
./target/release/brand still 0 --size 1024x1024 --rays 24 -o "$work"
# (the corners of the icon are round, and nothing is outside them)
ffmpeg -v error -y -i "$work/still-000.00.png" -vf "format=rgba,geq=r='r(X,Y)':g='g(X,Y)':b='b(X,Y)':a='255*clip(230.5-hypot(max(abs(X-511.5)-282,0),max(abs(Y-511.5)-282,0)),0,1)',scale=512:512:flags=lanczos" brand/icon.png
./target/release/hello still 6.05 --size 1600x1600 --rays 16 -o "$work"
ffmpeg -v error -y -i "$work/still-006.05.png" -vf crop=1600:1080:0:420 -q:v 2 docs/images/hello.jpg
python3 tools/wordmark.py
ls -la brand/*.png brand/*.svg docs/images
