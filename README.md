# LumaBoot

A graphical UEFI boot manager prototype written in Rust. Choose a layout, pick your colors, and navigate with the keyboard. The goal is to discover installed operating systems automatically and let you boot one without editing a configuration file.

**Development preview.** The menu runs in UEFI. Windows, Linux and Firmware are sample entries. Enter shows details only. There is no OS launch, installer or Secure Boot signing yet. Use a virtual machine and leave your current boot manager in place.

## Choose a style

**Vesper** draws a twilight landscape inspired by [Ryoku’s Blue Hour desktop](https://github.com/Ryoku-dev/ryoku/blob/main/docs/media/showroom/blue-hour.webp). The clock reads firmware time on each redraw. The host preview uses a fixed example time. Try it with `THEME=themes/vesper.theme ./run.sh` or press **T** five times from Eclipse.

![Vesper with a pink sun over blue ridges](docs/vesper.png)


| Signal · dot matrix | Summit · mountain skyline |
| --- | --- |
| ![Monochrome cards with red markers](docs/signal.png) | ![Mountain skyline and horizontal launcher](docs/summit.png) |

| Eclipse · cards | Tide · list | Ember · dock |
| --- | --- | --- |
| ![Lavender cards](docs/eclipse.png) | ![Mint list](docs/tide.png) | ![Peach dock](docs/ember.png) |

These previews come from the same renderer as the firmware menu. Use the arrow keys to move, **T** to cycle themes, **Enter** to inspect an entry and **Esc** to return to firmware. Selections last for the current session.

## Try it on Linux

Use Rust via rustup (tested with 1.88.0). On Debian 13 install the packages `qemu-system-x86`, `ovmf` and `imagemagick`. Run from the repository root.

```sh
rustup target add x86_64-unknown-uefi
cargo test --locked
./preview.sh
./run.sh
```

The preview script regenerates the six PNGs in docs. The launcher builds an x64 EFI app and starts QEMU with a temporary virtual disk. Set OVMF to your firmware code file if it differs from /usr/share/OVMF/OVMF_CODE_4M.fd.

## Create your own theme

Choose one layout (cards, list, dock, matrix, ridge or twilight), followed by the top background, bottom background and highlight colors. Use six hexadecimal digits per color without a prefix. Pick dark backgrounds and a light highlight for readable labels.

```sh
echo 'list 100920 46236a fff59c' > my.theme
cargo run --locked --release -- my.theme 1 > custom.ppm
convert custom.ppm custom.png
THEME=my.theme ./run.sh
```

The optional preview index runs from 0 to 2. The launcher copies your theme to `EFI/LumaBoot/theme.txt` on the simulated disk. Firmware reads up to 256 bytes of UTF-8 theme data. Missing, oversized or malformed files fall back to Eclipse. A valid file starts as Custom. No recompilation is needed to change colors or switch layouts.

For a completely new layout, extend Layout, parse and Screen::render in [src/ui.rs](src/ui.rs), then test at 640×480 and regenerate previews. Theme files cannot execute code. The renderer currently uses fixed pixel sizes and accepts firmware resolutions from 640×480 to 4096×2160.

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

## Development plan

1. Keep UI iteration fast with the host renderer and parser tests. Add scaling, accessible contrast checks and a text fallback.
2. Replace sample entries with read-only discovery of EFI loaders. Filter incompatible executables, duplicates and LumaBoot itself.
3. Launch a test EFI application in QEMU using LoadImage and StartImage. Verify successful handoff, cancellation and recovery from failure before testing real operating systems.
4. Exercise IA32 and ARM64 under matching firmware. Investigate ARM32 and RISC-V toolchain, ABI and firmware support independently. Keep platform code separate from rendering.
5. Build an installer with a dry run, backups, rollback and a documented signing process before recommending hardware use.
