#!/bin/bash
# PID 1 in the disposable Ubuntu guest. vdb is an untrusted input, vdc is
# empty on every boot. Only a complete result with its receipt is accepted.
set -euo pipefail
export PATH=/opt/toolchain:/usr/local/bin:/usr/lib/llvm-15/bin:/usr/sbin:/usr/bin:/sbin:/bin
trap 'echo "Northstar guest stopped (status $?)"; sync; /bin/busybox reboot -f' EXIT
mountpoint -q /proc || mount -t proc proc /proc
mountpoint -q /sys || mount -t sysfs sys /sys
mountpoint -q /dev || mount -t devtmpfs devtmpfs /dev
mount -t tmpfs tmpfs /run
mkdir -p /work /dev/shm
mount -t tmpfs tmpfs /dev/shm
cd /work
export HOME=/work/home CARGO_HOME=/work/cargo CARGO_TARGET_DIR=/work/target
export CARGO_NET_OFFLINE=true RUST_BACKTRACE=1
mkdir -p "$HOME"
tar -xf /dev/vdb
action=$(cat action)
if [[ $action == ready ]]; then
    {
        rustc --version
        rcodesign --version
        command -v zapp llvm-lipo clang
        test -s /opt/MacOSX15.5.sdk/usr/lib/libSystem.tbd
        for arch in x86_64 aarch64; do
            target=$arch-apple-darwin
            test -d "$(rustc --print target-libdir --target "$target")"
            echo "$target installed"
        done
    } > toolchain
    tar -cf /dev/vdc toolchain
    exit
fi
# Keep large links from consuming the production host's memory.
fallocate -l 8G /work/swap
chmod 600 /work/swap
mkswap /work/swap
swapon /work/swap
cd source
python3 -B tools/native_job.py "$action" /work/core-modular.crystalpack /work/result
tar -C /work/result -cf /dev/vdc .
sync
echo 'Northstar guest completed'
