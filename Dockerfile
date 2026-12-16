# syntax=docker/dockerfile:1@sha256:572cebbc2b15e6f84c077742952674889cb63cd5e9b80abdffcbe587b6f19183
FROM rust:1.99.0-bookworm@sha256:114c7a4425406451c2866b6aafe69fe29b1b298832db1277d411ac73c82d04d6 AS build
RUN rustup target add wasm32-unknown-unknown \
    && cargo install wasm-bindgen-cli --version 0.2.129 --locked

WORKDIR /source/rust
COPY Cargo.toml Cargo.lock rust-toolchain.toml ./
COPY .cargo/config.toml .cargo/config.toml
COPY crates ./crates
COPY modpacks/modern-move-split/data.json ./modpacks/modern-move-split/data.json
COPY modpacks/all-pokemon/encounters.json ./modpacks/all-pokemon/encounters.json
COPY planning/minnesota ./planning/minnesota
ARG CARGO_BUILD_JOBS=2
# Refresh archived source timestamps before reusing Cargo's target cache.
RUN --mount=type=cache,target=/usr/local/cargo/registry,sharing=locked \
    --mount=type=cache,target=/usr/local/cargo/git,sharing=locked \
    --mount=type=cache,target=/source/rust/target,sharing=locked \
    find crates -type f -exec touch {} + \
    && cargo build --locked --release --package crystal-web-server --bin crystal-web-server \
    && cargo build --locked --profile web-release --package crystal-bevy --bin crystal-bevy \
        --no-default-features --features fullscreen-scaling --target wasm32-unknown-unknown \
    && cargo rustc --locked --profile web-release --package crystal-audio --lib --crate-type cdylib \
        --features browser-synth --target wasm32-unknown-unknown \
    && mkdir -p /out/web \
    && cp target/release/crystal-web-server /out/crystal-web-server \
    && wasm-bindgen --target web --no-typescript --remove-name-section --out-dir /out/web --out-name crystal-bevy \
        target/wasm32-unknown-unknown/web-release/crystal-bevy.wasm \
    && wasm-bindgen --target web --no-typescript --remove-name-section --out-dir /out/web --out-name crystal-audio \
        target/wasm32-unknown-unknown/web-release/crystal_audio.wasm

FROM node:24-bookworm-slim@sha256:115c0283a4266dd3efe6c0cd3841738842d8fd66fb8b4fd2eebbaee2ff7d27b8 AS site
WORKDIR /source
COPY package.json package-lock.json ./
RUN npm ci --ignore-scripts --no-audit --no-fund
COPY web-client ./web-client
COPY crates/crystal-assets/examples/sound_explorer/ ./crates/crystal-assets/examples/sound_explorer/
COPY tools/stage-northstar.sh tools/stage-northstar-*.mjs tools/clean-northstar-web.mjs \
    tools/version-browser-bundle.sh tools/northstar-release.json tools/northstar-release.mjs \
    tools/northstar-policy.mjs ./tools/
# Git for Windows may have checked the shell scripts out with CRLF.
RUN sed -i 's/\r$//' tools/stage-northstar.sh tools/version-browser-bundle.sh
COPY --from=build /out/web/ /out/web/
COPY --from=build /out/crystal-web-server /out/crystal-web-server

# Keep the Git checkout, metadata and signing keys out of the public directory.
# The builder supplies the clean revision identifiers without copying .git.
ARG CRYSTAL_SOURCE_COMMIT
ARG CRYSTAL_SOURCE_TREE
ENV CRYSTAL_NORTHSTAR_RELEASE=1 \
    CRYSTAL_NORTHSTAR_2D=1 \
    CRYSTAL_NORTHSTAR_DOWNLOADS=/content/downloads \
    CRYSTAL_NORTHSTAR_UPDATES=/content/downloads/updates
RUN --mount=type=bind,from=game_content,target=/packs \
    --mount=type=bind,from=northstar_content,target=/content \
    set -eu; \
    : "${CRYSTAL_SOURCE_COMMIT:?Missing source commit}" "${CRYSTAL_SOURCE_TREE:?Missing source tree}"; \
    edition="$(node -p 'require("./tools/northstar-release.json").edition')"; \
    mkdir -p /out/input; \
    export CRYSTAL_SOURCE_PACK=/out/input/core-modular.browser.crystalpack CRYSTAL_HOSTED_PACK="/packs/$edition.hosted.crystalpack"; \
    cp "/packs/$edition.crystalpack" "$CRYSTAL_SOURCE_PACK"; \
    sh tools/stage-northstar.sh /content/northstar /out/web; \
    grep -Fq 'url=/#play/2d' /out/web/tui/index.html; \
    sh tools/version-browser-bundle.sh /out/web; \
    node tools/northstar-policy.mjs /out/web /out/input/policy.json; \
    node tools/northstar-release.mjs check /out/web --record /out/input/release.json /out/input/policy.json /out/crystal-web-server

FROM gcr.io/distroless/cc-debian12:nonroot@sha256:9dac0a79194e45a7da0158a9c6da57b217585af0786db3845d1f0ec1a0dd182f AS runtime
COPY --from=site /out/crystal-web-server /usr/local/bin/crystal-web-server
COPY --from=site --chown=65532:65532 /out/web /srv/crystal/web
COPY --from=site --chown=65532:65532 /out/input /srv/crystal/input
COPY --chown=65532:65532 docker/runtime-data /srv/crystal/data
ENV CRYSTAL_HOST=0.0.0.0 \
    CRYSTAL_PORT=8080 \
    CRYSTAL_WEB_ROOT=/srv/crystal/web \
    CRYSTAL_PUBLIC_ORIGIN=https://geothite.ryanculligan.com \
    CRYSTAL_SOURCE_PACK=/srv/crystal/input/core-modular.browser.crystalpack \
    CRYSTAL_WEB_POLICY=/srv/crystal/input/policy.json \
    CRYSTAL_DATA_DIR=/srv/crystal/data \
    CRYSTAL_PACK_DIR=/srv/crystal/packs
EXPOSE 8080
USER nonroot:nonroot
ENTRYPOINT ["/usr/local/bin/crystal-web-server"]
