#!/bin/sh
set -eu
cargo build --locked --release
for theme in eclipse tide ember signal summit vesper; do
 target/release/lumaboot "themes/$theme.theme" > target/menu.ppm
 convert target/menu.ppm "docs/$theme.png"
done
