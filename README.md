# LumaBoot

A Rust UEFI boot manager prototype for people who use more than one operating system. The goal is to find compatible bootloaders automatically and let you choose one without editing configuration files.

**Development preview.** The menu runs in UEFI. Windows, Linux and Firmware are sample entries. Enter shows details only. There is no OS launch, installer or Secure Boot signing yet. Use a virtual machine and leave your current boot manager in place.

## Vesper

![Vesper boot menu](docs/vesper.png)

Vesper is the only built-in theme. Its twilight landscape draws inspiration from [Ryoku’s Blue Hour desktop](https://github.com/Ryoku-dev/ryoku/blob/main/docs/media/showroom/blue-hour.webp). The clock reads firmware time on redraw. The host preview uses a fixed time.

Use the arrows to select an entry, Enter to inspect it and Esc to return to firmware. If you supply a custom palette, T switches between it and Vesper. The menu runs offline without ads or telemetry.

See the [requirements and release plan](docs/roadmap.md) for current coverage, safety checks and future work.

### Experimental mouse support

With a working UEFI Simple Pointer device, movement should reveal a cursor and highlight entries. A left click requests the same preview as Enter. The keyboard remains available. Absolute pointers and touch input are unsupported.

Host tests cover hit regions, hover, press, drag and clipping. In the tested x64 QEMU/OVMF setup, neither PS/2 nor USB mouse input moved the cursor. Keyboard navigation worked. Physical hardware is untested. To try a USB mouse, run `./run.sh -device qemu-xhci -device usb-mouse`.

## Try it on Linux

Use Rust via rustup (tested with 1.88.0). On Debian 13 install the packages `qemu-system-x86`, `ovmf` and `imagemagick`. Run from the repository root.

```sh
rustup target add x86_64-unknown-uefi
cargo test --locked
./preview.sh
./run.sh
```

The preview script regenerates the Vesper PNG in docs. The launcher builds an x64 EFI app and starts QEMU with a temporary virtual disk. Set OVMF to your firmware code file if it differs from /usr/share/OVMF/OVMF_CODE_4M.fd.

## Create your own theme

Start with `twilight`, then supply the upper sky, lower sky and sun colors as six-digit RGB values. The following example previews the second entry.

```sh
echo 'twilight 100920 46236a fff59c' > my.theme
cargo run --locked --release -- my.theme 1 > custom.ppm
convert custom.ppm custom.png
THEME=my.theme ./run.sh
```

The optional preview index runs from 0 to 2. The launcher copies your theme to `EFI/LumaBoot/theme.txt` on the simulated disk. Firmware reads up to 256 bytes of UTF-8 theme data. Missing, oversized or malformed files fall back to Vesper. A valid file starts as Custom. No recompilation is needed to change colors.

Theme files contain data only. Earlier experimental layouts have been retired. Keep a copy of any existing custom file before switching to the twilight format.

## Architecture support

Match the binary to the firmware architecture. Each target produces its own EFI application.

| Firmware | Rust target | Verification |
| --- | --- | --- |
| x64 | x86_64-unknown-uefi | QEMU with OVMF, including keyboard input and custom theme loading |
| x86 (IA32) | i686-unknown-uefi | Cross-compiled only |
| ARM64 | aarch64-unknown-uefi | Cross-compiled only |
| ARM32, RISC-V and others | Future ports | No matching UEFI targets in the tested Rust toolchain |

```sh
rustup target add i686-unknown-uefi aarch64-unknown-uefi
cargo build --locked --release --target i686-unknown-uefi --target aarch64-unknown-uefi
```

Find each binary under `target/<target>/release/lumaboot.efi`. No physical hardware has been validated. Legacy BIOS and boards without UEFI need separate platform support.
