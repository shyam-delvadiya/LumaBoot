#!/bin/sh
set -eu
cargo build --locked --release
target/release/lumaboot > target/menu.ppm
convert target/menu.ppm -strip docs/vesper.png
