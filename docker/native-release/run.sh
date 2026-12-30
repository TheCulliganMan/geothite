#!/bin/bash
# The parent process holds the shared release lock and owns /work.
set -euo pipefail
exec 3>&1 1>&2
mkdir result
test -c /dev/kvm
echo "$1" > action
limit=6h
case "$1" in
    ready)
        limit=2m
        tar -cf input.tar action ;;
    dmg)
        tar -cf input.tar action source -C / installer.pkg ;;
    linux|macos)
        targets=(--target x86_64-unknown-linux-gnu)
        if [[ $1 == macos ]]; then
            targets=(--target aarch64-apple-darwin --target x86_64-apple-darwin)
        fi
        # Only the locked registry fetch is online. The VM has no network device.
        (cd source && cargo fetch --locked "${targets[@]}")
        tar -cf input.tar action source core-modular.crystalpack cargo/registry/index cargo/registry/cache ;;
    *) exit 2 ;;
esac
truncate -s 8G output.tar
qemu-img create -q -f qcow2 -F qcow2 -b /vm/root.qcow2 guest.qcow2
timeout --foreground -k 30s "$limit" qemu-system-x86_64 \
    -machine q35,accel=kvm -cpu host -smp 2 -m 4096 \
    -display none -monitor none -serial stdio -no-reboot -nic none \
    -kernel /vm/kernel -initrd /vm/initrd \
    -append 'root=/dev/vda rw rootfstype=ext4 init=/sbin/northstar console=ttyS0 panic=1 quiet' \
    -drive file=guest.qcow2,if=virtio,format=qcow2 \
    -drive file=input.tar,if=virtio,format=raw,readonly=on \
    -drive file=output.tar,if=virtio,format=raw
tar -C result -xf output.tar --no-same-owner --no-same-permissions
if [[ $1 == ready ]]; then
    cat result/toolchain
    grep -qE '^rustc 1\.99\.0 ' result/toolchain
    exit
fi
cd result
test -s receipt.json
tar -cf - . >&3
