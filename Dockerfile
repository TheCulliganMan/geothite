# syntax=docker/dockerfile:1
FROM rust:1.99.0-bookworm AS build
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

FROM node:24-bookworm-slim AS site
WORKDIR /source
COPY package.json package-lock.json ./
RUN npm ci --ignore-scripts --no-audit --no-fund
COPY web-client ./web-client
COPY crates/crystal-assets/examples/sound_explorer/ ./crates/crystal-assets/examples/sound_explorer/
COPY tools/stage-northstar.sh tools/stage-northstar-*.mjs tools/clean-northstar-web.mjs \
    tools/version-browser-bundle.sh tools/northstar-release.json tools/northstar-release.mjs ./tools/
# Git for Windows may have checked the shell scripts out with CRLF.
RUN sed -i 's/\r$//' tools/stage-northstar.sh tools/version-browser-bundle.sh
COPY --from=build /out/web/ /out/web/

# BuildKit mounts external inputs read-only. Only the checked site and the
# standard pack used by the Rust server enter the runtime image.
ENV CRYSTAL_NORTHSTAR_RELEASE=1 \
    CRYSTAL_NORTHSTAR_2D=1 \
    CRYSTAL_NORTHSTAR_DOWNLOADS=/content/downloads \
    CRYSTAL_NORTHSTAR_UPDATES=/content/downloads/updates
RUN --mount=type=bind,from=game_content,target=/packs \
    --mount=type=bind,from=northstar_content,target=/content \
    set -eu; \
    edition="$(node -p 'require("./tools/northstar-release.json").edition')"; \
    NORTHSTAR_RELEASE="$(node -p 'require("./tools/northstar-release.json").version')"; \
    export NORTHSTAR_RELEASE CRYSTAL_PACK="/packs/$edition.crystalpack" CRYSTAL_HOSTED_PACK="/packs/$edition.hosted.crystalpack"; \
    cp "$CRYSTAL_PACK" /out/web/core-modular.browser.crystalpack; \
    gzip -n -9 -k /out/web/core-modular.browser.crystalpack; \
    cp web-client/index.html web-client/*.js web-client/*.css /out/web/; \
    sh tools/stage-northstar.sh /content/northstar /out/web; \
    grep -Fq 'url=/#play/2d' /out/web/tui/index.html; \
    sh tools/version-browser-bundle.sh /out/web; \
    node tools/northstar-release.mjs check /out/web

FROM gcr.io/distroless/cc-debian12:nonroot AS runtime
COPY --from=build /out/crystal-web-server /usr/local/bin/crystal-web-server
COPY --from=site --chown=65532:65532 /out/web /srv/crystal/web
COPY --chown=65532:65532 docker/runtime-data /srv/crystal/data
ENV CRYSTAL_HOST=0.0.0.0 \
    CRYSTAL_PORT=8080 \
    CRYSTAL_WEB_ROOT=/srv/crystal/web \
    CRYSTAL_DATA_DIR=/srv/crystal/data \
    CRYSTAL_PACK_DIR=/srv/crystal/packs
EXPOSE 8080
USER nonroot:nonroot
ENTRYPOINT ["/usr/local/bin/crystal-web-server"]
