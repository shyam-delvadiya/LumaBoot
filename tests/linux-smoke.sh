#!/bin/sh
# Supply a trusted x64 Linux kernel, static BusyBox and systemd-boot EFI binary.
set -eu
: "${KERNEL:?Set KERNEL to an x64 EFI stub kernel}"
: "${BUSYBOX:?Set BUSYBOX to a static x64 BusyBox}"
: "${SYSTEMD_BOOT:?Set SYSTEMD_BOOT to systemd-bootx64.efi}"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
disk="$tmp/disk"
mkdir -p "$tmp/root/bin" "$tmp/root/dev" "$disk/EFI/systemd" "$disk/loader/entries"
cp "$KERNEL" "$disk/linux"
cp "$SYSTEMD_BOOT" "$disk/EFI/systemd/systemd-bootx64.efi"
cp "$BUSYBOX" "$tmp/root/bin/busybox"
cat > "$tmp/root/init" <<'INIT'
#!/bin/busybox sh
echo LUMABOOT_LINUX_USERSPACE_OK
/bin/busybox uname -a
exec /bin/busybox sh
INIT
chmod +x "$tmp/root/init"
(cd "$tmp/root" && find . | cpio -o -H newc) > "$disk/initrd"
cat > "$disk/loader/entries/test.conf" <<'ENTRY'
title Linux smoke test
linux /linux
initrd /initrd
options console=ttyS0 rdinit=/init
ENTRY
cargo build --release --locked --target x86_64-unknown-uefi
python3 - "$tmp" <<'PY'
from pathlib import Path
import subprocess, sys, time, os, signal
tmp = Path(sys.argv[1])
log = tmp / "serial"
vm = subprocess.Popen(["./run.sh", "-m", "512", "-display", "none",
    "-monitor", "stdio", "-serial", f"file:{log}",
    "-drive", f"format=raw,file=fat:ro:{tmp}/disk,snapshot=on,if=ide"],
    stdin=subprocess.PIPE, stdout=subprocess.DEVNULL, start_new_session=True)
def send(command):
    vm.stdin.write((command+"\n").encode())
    vm.stdin.flush()
try:
    # Only press Enter after the Vesper sun appears in the framebuffer.
    for _ in range(120):
        shot = tmp / "screen.ppm"
        send(f"screendump {shot}")
        time.sleep(.25)
        if shot.exists() and shot.read_bytes().count(bytes.fromhex("fa1365")) > 5000:
            break
    else:
        sys.exit("Vesper did not appear")
    send("sendkey ret")
    for _ in range(240):
        time.sleep(.25)
        if b"LUMABOOT_LINUX_USERSPACE_OK" in log.read_bytes():
            print("PASS: Linux ran /init from disk two")
            break
    else:
        sys.exit("Linux userspace timeout")
finally:
    if vm.poll() is None:
        try:
            send("quit")
            vm.wait(timeout=5)
        except (BrokenPipeError, subprocess.TimeoutExpired):
            os.killpg(vm.pid, signal.SIGTERM)
            vm.wait()
PY
