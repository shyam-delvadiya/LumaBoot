# LumaBoot requirements and release plan

The goal is a free, community-driven UEFI boot manager with a simple graphical setup. The x64 prototype has reached a Debian kernel and BusyBox userspace in QEMU. Each milestone below describes work still required before everyday use.

## Current coverage

| Area | Evidence and remaining limits |
| --- | --- |
| Interface | Vesper, firmware clock, custom colors and keyboard navigation work in the x64 virtual machine. |
| Input | Mouse handling passes host tests. USB and PS/2 events failed in the tested OVMF environment. Touch is pending. |
| Displays | The renderer accepts 640×480 through 4096×2160. Fixed-size controls still need high-DPI scaling. |
| Privacy | Runtime works offline. No accounts, advertising, analytics or telemetry. |
| Hardware | x64 tested in QEMU. IA32 and ARM64 cross-compiled. No physical machine verified. |
| Distribution | Source is public. Choose an open-source license and publish contribution and security reporting guidelines before distribution. |

## 1. Find and launch operating systems

Implemented so far — read-only discovery of common EFI files, architecture filtering, firmware LoadImage and StartImage, and return to the menu after a failed child. Tested in QEMU with separate virtual disks, an aborting EFI fixture and a minimal Linux system. The remaining validation includes full Windows and Linux installations, Secure Boot and physical devices.

- Enumerate firmware boot entries and readable EFI partitions across SSDs, HDDs, removable drives and USB storage. Scan read-only. Show disk identity for similar entries and handle removed devices.
- Recognize Windows Boot Manager, Linux shim, GRUB, systemd-boot, unified kernel images and other compatible EFI applications. Exclude LumaBoot itself, incompatible architectures and duplicate paths. Do not assume a loader proves the OS is healthy.
- Test firmware LoadImage and StartImage with a disposable EFI application first. Verify return, cancellation, missing files and failure recovery. Test Windows and Linux on separate virtual disks before hardware trials.
- Store aliases, order, visibility, default and timeout separately from vendor files. Cancel countdown on input. Show the menu when the default disappears. Always retain a recovery path.

## 2. Establish Secure Boot trust

The current binaries are unsigned. Keep Secure Boot enabled on user machines. Establish a trusted signing and revocation process for LumaBoot itself, then rely on firmware verification of downstream EFI images. Never silently enroll keys or replace the owner's trust settings.

Require positive tests with trusted binaries and negative tests with unsigned, modified and revoked binaries. Verify that rejected images return to a usable menu. Document which firmware trust stores support each release. A successful unsigned VM demo does not establish Secure Boot compatibility.

## 3. Install and recover safely

Provide an OS-independent UEFI installer on removable media with a dry run, explicit destination and confirmation. Install into a dedicated directory. Preserve vendor loaders, fallback paths, firmware entries and boot order. Offer a one-time test boot before selecting a new default.

Back up affected files and settings before changes. Test signed offline updates, power loss, rollback, uninstall and recovery from a separate USB drive. Compare disk contents and firmware settings before and after rollback.

## 4. Make the interface accessible and fast

- Keep Vesper's quiet composition, readable focus and consistent controls. Add scaling, contrast options, keyboard-only recovery, tested relative pointer input and absolute touch input where firmware supports them.
- Support user wallpapers, icons, fonts, layouts, colors and optional motion with reduced-motion controls. Validate asset sizes and fall back to Vesper on errors.
- Measure time to first input, disk discovery time, peak memory and redraw latency across display sizes and drive counts. Avoid continuous redraw and repeated full-frame allocation.

## Later milestones

Build graphical editors for Windows and Linux with portable configuration import and export. Offer optional community theme browsing outside firmware, with offline installation and no tracking. Keep extensions isolated from the trusted boot path. Investigate OS-specific snapshot recovery, additional authentication, ARM32, RISC-V and other firmware platforms separately.
