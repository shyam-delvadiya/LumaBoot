#!/bin/sh
set -eu
cargo build --locked --release --target x86_64-unknown-uefi
esp=$(mktemp -d)
trap 'rm -rf "$esp"' EXIT
mkdir -p "$esp/EFI/BOOT" "$esp/EFI/LumaBoot"
cp target/x86_64-unknown-uefi/release/lumaboot.efi "$esp/EFI/BOOT/BOOTX64.EFI"
if [ -n "${THEME:-}" ]; then cp "$THEME" "$esp/EFI/LumaBoot/theme.txt"; fi
TMPDIR="$esp/.." qemu-system-x86_64 -m 256 -nic none -vga std \
 -drive "if=pflash,format=raw,readonly=on,file=${OVMF:-/usr/share/OVMF/OVMF_CODE_4M.fd}" \
 -drive "format=raw,file=fat:ro:$esp,snapshot=on,if=ide" "$@"
