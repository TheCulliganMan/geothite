# The context is this directory only. Never layer game sources, packs or keys.
FROM rust:1.99.0-bookworm@sha256:114c7a4425406451c2866b6aafe69fe29b1b298832db1277d411ac73c82d04d6 AS rust

FROM rust AS targets
RUN rustup target add aarch64-apple-darwin x86_64-apple-darwin

# The Go module name is an identifier. Disable direct VCS fallback entirely.
FROM rust AS packaging
RUN curl --fail --retry 3 -LsS https://go.dev/dl/go1.27.5.linux-amd64.tar.gz -o /tmp/go.tar.gz && \
    echo '174b28eaedab04ef98bf14ee72d24122d14f66fcde618c76028b61d9f88fff91  /tmp/go.tar.gz' | sha256sum -c - && \
    tar -C /usr/local -xf /tmp/go.tar.gz && rm /tmp/go.tar.gz
RUN GOPROXY=https://proxy.golang.org GOVCS='*:off' GOMAXPROCS=2 CGO_ENABLED=0 GOBIN=/bin \
    /usr/local/go/bin/go install github.com/ironpark/zapp/cmd/zapp@v1.7.1

# Keep the Ubuntu 22.04 Linux / Steam Deck ABI. Boot directly to the build
# script, without SSH, a root password, networking or a running init system.
FROM ubuntu:22.04@sha256:f8094bc50f643efc04935a4bc01e4050c7e117cfaefc6653c8215aa876f7762f AS base
RUN apt-get update && DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends \
    initramfs-tools linux-image-virtual busybox-static build-essential pkg-config python3 \
    libudev-dev libasound2-dev libx11-dev libxi-dev libxrandr-dev libxkbcommon-dev \
    libxcursor1 libxinerama1 libxrender1 util-linux && \
    rm -rf /var/lib/apt/lists/* && \
    printf '%s\n' virtio_pci virtio_blk ext4 >> /etc/initramfs-tools/modules && \
    update-initramfs -u -k all
COPY --from=targets /usr/local/rustup/toolchains/ /opt/rust/
RUN ln -s /opt/rust/*-x86_64-unknown-linux-gnu/bin /opt/toolchain

FROM base AS signing
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates libssl-dev cmake
RUN df -h . && PATH=/opt/toolchain:$PATH CARGO_INCREMENTAL=0 CARGO_PROFILE_RELEASE_OPT_LEVEL=1 \
    CARGO_REGISTRIES_CRATES_IO_PROTOCOL=sparse cargo install --locked --jobs 2 --root /tools \
    --no-default-features --version 0.29.0 --bin rcodesign apple-codesign

FROM base AS sdk
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates libarchive-tools
COPY sdk.py /tmp/
RUN python3 /tmp/sdk.py

FROM base AS guest
RUN apt-get update && DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends \
    clang-15 libclang1-15 llvm-15 libarchive-tools libssl3 dmg2img && rm -rf /var/lib/apt/lists/*
COPY --from=sdk /opt/MacOSX15.5.sdk/ /opt/MacOSX15.5.sdk/
COPY --from=packaging /bin/zapp /usr/local/bin/zapp
COPY --from=signing /tools/bin/rcodesign /usr/local/bin/rcodesign
COPY guest.sh /sbin/northstar
RUN sed -i 's/\r$//' /sbin/northstar && chmod 755 /sbin/northstar

FROM rust
RUN apt-get update && DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends \
    qemu-system-x86 qemu-utils e2fsprogs python3 && \
    rm -rf /var/lib/apt/lists/*
# mkfs populates the guest offline. No loop devices, mounts or privileged builds.
RUN --mount=type=bind,from=guest,source=/,target=/guest \
    mkdir /vm && cp /guest/boot/vmlinuz-* /vm/kernel && cp /guest/boot/initrd.img-* /vm/initrd && \
    mkfs.ext4 -q -F -m 0 -i 65536 -d /guest /tmp/root.raw 48G && \
    qemu-img convert -O qcow2 -c /tmp/root.raw /vm/root.qcow2 && rm /tmp/root.raw && \
    chmod 444 /vm/kernel /vm/initrd /vm/root.qcow2
COPY run.sh /vm/run.sh
RUN sed -i 's/\r$//' /vm/run.sh
ENV RUSTUP_TOOLCHAIN=1.99.0
ENV CARGO_REGISTRIES_CRATES_IO_PROTOCOL=sparse CARGO_HOME=/work/cargo HOME=/work TMPDIR=/work
WORKDIR /work
ENTRYPOINT ["/bin/bash", "/vm/run.sh"]
