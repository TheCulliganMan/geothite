# syntax=docker/dockerfile:1@sha256:572cebbc2b15e6f84c077742952674889cb63cd5e9b80abdffcbe587b6f19183
FROM rust:1.99.0-bookworm@sha256:114c7a4425406451c2866b6aafe69fe29b1b298832db1277d411ac73c82d04d6 AS rust

# Cargo discovers targets across all members. Retain just their names and
# manifests outside each component's source set. Fail closed if a new local
# dependency is selected before its real sources have been added below.
FROM rust AS layout
RUN --mount=type=bind,source=crates,target=/members \
    set -eu; cd /members; mkdir /layout; cp --parents */Cargo.toml /layout; \
    for path in */src/lib.rs */src/main.rs */src/import.rs */src/bin/*.rs */src/bin/*/main.rs */examples/*.rs */examples/*/main.rs; do \
        test -f "$path" || continue; \
        mkdir -p "/layout/${path%/*}"; \
        echo 'compile_error!("Missing Docker build input");' > "/layout/$path"; \
    done

FROM rust AS bindgen
ARG CARGO_BUILD_JOBS=2
RUN --mount=type=cache,target=/usr/local/cargo/registry,sharing=locked \
    cargo install wasm-bindgen-cli --bin wasm-bindgen --version 0.2.129 --locked

FROM rust AS workspace

WORKDIR /source/rust
COPY Cargo.toml Cargo.lock rust-toolchain.toml ./
COPY .cargo/config.toml .cargo/config.toml
COPY --from=layout /layout /layout
COPY tools/docker-cargo.sh /usr/local/bin/docker-cargo
RUN sed -i 's/\r$//' /usr/local/bin/docker-cargo && chmod +x /usr/local/bin/docker-cargo
ARG CARGO_BUILD_JOBS=2

FROM workspace AS wasm
RUN rustup target add wasm32-unknown-unknown
COPY --from=bindgen /usr/local/cargo/bin/wasm-bindgen /usr/local/bin/
COPY crates/crystal-audio ./crates/crystal-audio

FROM scratch AS shared
COPY crates/crystal-assets ./crates/crystal-assets
COPY crates/crystal-core ./crates/crystal-core
COPY crates/crystal-net ./crates/crystal-net
COPY modpacks/modern-move-split/data.json ./modpacks/modern-move-split/data.json
COPY modpacks/all-pokemon/encounters.json ./modpacks/all-pokemon/encounters.json
COPY planning/minnesota ./planning/minnesota

# All Rust stages share one bounded, serialized build cache. Copy the
# result out of the mount before releasing the lock.
FROM workspace AS server
COPY --from=shared / ./
COPY crates/crystal-audio ./crates/crystal-audio
COPY crates/crystal-web-server ./crates/crystal-web-server
RUN --mount=type=cache,target=/usr/local/cargo/registry,sharing=locked \
    --mount=type=cache,target=/usr/local/cargo/git,sharing=locked \
    --mount=type=cache,id=geothite-production,target=/source/rust/target,sharing=locked \
    docker-cargo web-server --release \
    && install -D target/release/crystal-web-server /out/crystal-web-server

FROM wasm AS audio
RUN --mount=type=cache,target=/usr/local/cargo/registry,sharing=locked \
    --mount=type=cache,target=/usr/local/cargo/git,sharing=locked \
    --mount=type=cache,id=geothite-production,target=/source/rust/target,sharing=locked \
    docker-cargo web-audio --profile web-release \
    && wasm-bindgen --target web --no-typescript --remove-name-section --out-dir /out/web --out-name crystal-audio \
        target/wasm32-unknown-unknown/web-release/crystal_audio.wasm

FROM wasm AS graphical
COPY --from=shared / ./
COPY crates/offset-allocator ./crates/offset-allocator
COPY crates/crystal-render-api ./crates/crystal-render-api
COPY crates/crystal-runtime ./crates/crystal-runtime
COPY crates/crystal-tui-view ./crates/crystal-tui-view
COPY crates/crystal-bevy ./crates/crystal-bevy

# Keep pixel-only builds independent of 3D art and shader edits.
FROM graphical AS renderer
RUN --mount=type=cache,target=/usr/local/cargo/registry,sharing=locked \
    --mount=type=cache,target=/usr/local/cargo/git,sharing=locked \
    --mount=type=cache,id=geothite-production,target=/source/rust/target,sharing=locked \
    docker-cargo web-renderer --profile web-release \
    && wasm-bindgen --target web --no-typescript --remove-name-section --out-dir /out/web --out-name crystal-bevy \
        target/wasm32-unknown-unknown/web-release/crystal-bevy.wasm

FROM scratch AS voxel-sources
COPY crates/crystal-voxel-view ./crates/crystal-voxel-view
COPY modpacks/voxel-view/profiles.json ./modpacks/voxel-view/profiles.json
COPY assets/terrain ./assets/terrain
COPY art/battles ./art/battles

FROM graphical AS voxel
COPY --from=voxel-sources / ./
COPY crates/crystal-terrain-worker ./crates/crystal-terrain-worker
COPY crates/crystal-actor-worker ./crates/crystal-actor-worker
RUN --mount=type=cache,target=/usr/local/cargo/registry,sharing=locked \
    --mount=type=cache,target=/usr/local/cargo/git,sharing=locked \
    --mount=type=cache,id=geothite-production,target=/source/rust/target,sharing=locked \
    set -eu; \
    wasm=target/wasm32-unknown-unknown/web-release; \
    bind() { wasm-bindgen --target web --no-typescript --remove-name-section --out-dir /out/web --out-name "$1" "$wasm/$2.wasm"; }; \
    docker-cargo web-workers --profile web-release; \
    bind crystal-terrain-worker crystal_terrain_worker; \
    bind crystal-actor-worker crystal_actor_worker; \
    cargo web-voxel --profile web-release; \
    bind crystal-bevy-voxel crystal-bevy; \
    cargo web-voxel --features browser-webgpu --profile web-release; \
    bind crystal-bevy-webgpu crystal-bevy

# Reuse the validated Rust model exporters. Never ship the source tree.
FROM workspace AS models
COPY --from=voxel-sources / ./
COPY crates/crystal-core ./crates/crystal-core
COPY crates/crystal-render-api ./crates/crystal-render-api
COPY crates/offset-allocator ./crates/offset-allocator
COPY planning/minnesota ./planning/minnesota
RUN --mount=type=cache,target=/usr/local/cargo/registry,sharing=locked \
    --mount=type=cache,target=/usr/local/cargo/git,sharing=locked \
    --mount=type=cache,id=geothite-production,target=/source/rust/target,sharing=locked \
    docker-cargo web-models --release \
    && install -D target/release/bundle_open_models /usr/local/bin/bundle_open_models \
    && install -D target/release/bundle_open_people /usr/local/bin/bundle_open_people
RUN --mount=type=bind,source=assets/open-models,target=/artwork \
    bundle_open_models /artwork /out/web/open-models.json \
    && bundle_open_people /artwork /out/web/open-people.json

FROM scratch AS browser
COPY --from=renderer /out/web/ /
COPY --from=voxel /out/web/ /
COPY --from=models /out/web/ /
COPY --from=audio /out/web/ /

# Native 2D audit assets come from the same source and hosted pack as the
# release. BuildKit reuses the shared serialized Cargo cache, and the site
# refuses a stale or missing manifest rather than silently reusing old maps.
FROM workspace AS world-guide
RUN apt-get update && apt-get install -y --no-install-recommends \
    pkg-config libudev-dev libasound2-dev libx11-dev libxi-dev libxrandr-dev \
    && rm -rf /var/lib/apt/lists/*
COPY --from=shared / ./
COPY crates/offset-allocator ./crates/offset-allocator
COPY crates/crystal-render-api ./crates/crystal-render-api
COPY crates/crystal-runtime ./crates/crystal-runtime
COPY crates/crystal-tui-view ./crates/crystal-tui-view
COPY crates/crystal-bevy ./crates/crystal-bevy
COPY crates/crystal-audio ./crates/crystal-audio
COPY web-client/explorer/manifest.json ./web-client/explorer/manifest.json
COPY tools/northstar-release.json ./tools/northstar-release.json
ARG CRYSTAL_SOURCE_COMMIT
RUN --mount=type=bind,from=game_content,target=/packs \
    --mount=type=cache,target=/usr/local/cargo/registry,sharing=locked \
    --mount=type=cache,target=/usr/local/cargo/git,sharing=locked \
    --mount=type=cache,id=geothite-production,target=/source/rust/target,sharing=locked \
    set -eu; \
    : "${CRYSTAL_SOURCE_COMMIT:?Missing source commit}"; \
    edition="$(sed -n 's/.*"edition": "\([^"]*\)".*/\1/p' tools/northstar-release.json)"; \
    export MN_BADGE_TRAILS_PACK="/packs/$edition.hosted.crystalpack" \
      NORTHSTAR_MAP_DIR=/out/world-guide NORTHSTAR_MAP_SOURCE="$CRYSTAL_SOURCE_COMMIT" RUST_MIN_STACK=67108864; \
    mkdir -p "$NORTHSTAR_MAP_DIR"; \
    docker-cargo test --locked --release -p crystal-bevy --lib --no-default-features --features standalone,fullscreen-scaling \
      bevy_shell::tests::overworld_explorer::export_maps -- --exact --ignored; \
    docker-cargo run --locked --release -p crystal-bevy --no-default-features --features standalone,fullscreen-scaling --example export_overworld_guide

FROM node:24-bookworm-slim@sha256:115c0283a4266dd3efe6c0cd3841738842d8fd66fb8b4fd2eebbaee2ff7d27b8 AS site
WORKDIR /source
COPY package.json package-lock.json ./
RUN npm ci --ignore-scripts --no-audit --no-fund
COPY web-client ./web-client
COPY crates/crystal-assets/examples/sound_explorer/ ./crates/crystal-assets/examples/sound_explorer/
COPY tools/stage-northstar.sh tools/stage-northstar-*.mjs tools/clean-northstar-web.mjs \
    tools/version-browser-bundle.sh tools/northstar-release.json tools/northstar-release.mjs \
    tools/northstar-policy.mjs tools/refresh-northstar-dex-shell.mjs \
    tools/world-atlas.mjs tools/northstar-story-route.mjs ./tools/
# Git for Windows may have checked the shell scripts out with CRLF.
RUN sed -i 's/\r$//' tools/stage-northstar.sh tools/version-browser-bundle.sh
COPY --from=world-guide /out/world-guide /world-guide
ENV NORTHSTAR_MAP_DIR=/world-guide \
    CRYSTAL_NORTHSTAR_RELEASE=1 \
    CRYSTAL_NORTHSTAR_DOWNLOADS=/content/downloads \
    CRYSTAL_NORTHSTAR_UPDATES=/content/downloads/updates
ARG NORTHSTAR_WEB_ANALYTICS_TOKEN
# Leave the large, signed downloads, guide and recordings in a stable layer.
# Only top-level browser files participate in the WASM name rewrites.
RUN --mount=type=bind,from=northstar_content,target=/content \
    set -eu; \
    sh tools/stage-northstar.sh /content/northstar /out/web; \
    grep -Fq 'url=/#play/2d' /out/web/tui/index.html; \
    mkdir /out/player; \
    mv /out/web/*.js /out/web/*.css /out/web/*.html /out/player/

FROM site AS versioned
COPY --from=browser / /out/player/
RUN set -eu; sh tools/version-browser-bundle.sh /out/player; \
    mkdir /out/renderer /out/audio /out/models /out/voxel /out/workers; \
    mv /out/player/open-models-*.json* /out/player/open-people-*.json* /out/models/; \
    mv /out/player/crystal-bevy-voxel-* /out/player/crystal-bevy-webgpu-* /out/voxel/; \
    mv /out/player/crystal-*-worker-* /out/workers/; \
    mv /out/player/crystal-bevy-* /out/renderer/; \
    mv /out/player/crystal-audio-* /out/player/audio-worker-????????*.js* /out/audio/

FROM site AS checked
COPY --from=versioned /out/player/ /out/web/
COPY --from=versioned /out/renderer/ /out/web/
COPY --from=versioned /out/voxel/ /out/web/
COPY --from=versioned /out/workers/ /out/web/
COPY --from=versioned /out/models/ /out/web/
COPY --from=versioned /out/audio/ /out/web/
COPY --from=server /out/crystal-web-server /out/crystal-web-server
# These arguments identify the assembled release. Keep them out of all
# compilation, staging and compression cache keys.
ARG CRYSTAL_SOURCE_COMMIT
ARG CRYSTAL_SOURCE_TREE
RUN --mount=type=bind,from=game_content,target=/packs \
    set -eu; \
    : "${CRYSTAL_SOURCE_COMMIT:?Missing source commit}" "${CRYSTAL_SOURCE_TREE:?Missing source tree}"; \
    edition="$(node -p 'require("./tools/northstar-release.json").edition')"; \
    mkdir -p /out/input; \
    export CRYSTAL_SOURCE_PACK=/out/input/core-modular.browser.crystalpack CRYSTAL_HOSTED_PACK="/packs/$edition.hosted.crystalpack"; \
    cp "/packs/$edition.crystalpack" "$CRYSTAL_SOURCE_PACK"; \
    node tools/northstar-policy.mjs /out/web /out/input/policy.json; \
    node tools/northstar-release.mjs check /out/web --record /out/input/release.json /out/input/policy.json /out/crystal-web-server

FROM gcr.io/distroless/cc-debian12:nonroot@sha256:9dac0a79194e45a7da0158a9c6da57b217585af0786db3845d1f0ec1a0dd182f AS runtime
COPY --link --from=site --chown=65532:65532 /out/web /srv/crystal/web
COPY --link --from=versioned --chown=65532:65532 /out/player /srv/crystal/web
COPY --link --from=versioned --chown=65532:65532 /out/renderer /srv/crystal/web
COPY --link --from=versioned --chown=65532:65532 /out/voxel /srv/crystal/web
COPY --link --from=versioned --chown=65532:65532 /out/workers /srv/crystal/web
COPY --link --from=versioned --chown=65532:65532 /out/models /srv/crystal/web
COPY --link --from=versioned --chown=65532:65532 /out/audio /srv/crystal/web
COPY --link --from=server /out/crystal-web-server /usr/local/bin/crystal-web-server
COPY --link --from=checked --chown=65532:65532 /out/input/core-modular.browser.crystalpack /srv/crystal/input/
COPY --link --from=checked --chown=65532:65532 /out/input/*.json /srv/crystal/input/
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
