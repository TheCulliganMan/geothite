#!/bin/sh
# Publish generated wasm-bindgen glue and WASM as one content-addressed pair.
set -eu
cd "${1:?usage: version-browser-bundle.sh WEB_DIRECTORY}"
if [ "${2:-}" != "--flygon-only" ]; then
player=index.html
if test -f player.html; then player=player.html; fi
test -s crystal-bevy.js
test -s crystal-bevy_bg.wasm
if test -f renderer-bundle.js; then
    grep -Fq "'./crystal-bevy.js'" renderer-bundle.js
else
    grep -Fq "'./crystal-bevy.js'" "$player"
fi
# The two 3D backends share model bytes but require different shader layouts.
# Pin both the pair hash (URL) and the decoded WASM hash (Cache Storage).
version_renderer() {
    grep -Fq "'$1_bg.wasm'" "$1.js"
    test -s "$1_bg.wasm"
    pair_hash=$(cat "$1.js" "$1_bg.wasm" | sha256sum | cut -d ' ' -f 1)
    pair="$1-$pair_hash"
    sed "s/$1_bg\\.wasm/$pair.wasm/g" "$1.js" > "$pair.js"
    mv "$1_bg.wasm" "$pair.wasm"
    gzip -n -9 -c "$pair.wasm" > "$pair.wasm.gz"
    decoded=$(sha256sum "$pair.wasm" | cut -d ' ' -f 1)
    rm -f "$1.js" "$1.js.gz" "$1_bg.wasm.gz"
}
renderer_json() {
    printf '"%s":{"module":"./%s.js","binary":"./%s.wasm","digest":"%s"%s}' "$1" "$pair" "$pair" "$decoded" "$2"
}
version_model() {
    test -s "$1.json"
    name="$1-$(sha256sum "$1.json" | cut -d ' ' -f 1).json"
    mv "$1.json" "$name"
    if test -s "$1.json.gz"; then mv "$1.json.gz" "$name.gz"; else gzip -n -9 -c "$name" > "$name.gz"; fi
    printf './%s' "$name"
}
version_renderer crystal-bevy
bundle_name=$pair
engine_sha=$decoded
sed "s|'./crystal-bevy.js'|'./$bundle_name.js'|g; s|./crystal-bevy_bg.wasm|./$bundle_name.wasm|g" "$player" > "$player.versioned"
mv "$player.versioned" "$player"
if test -f renderer-bundle.js; then
    printf '{' > renderer-bundles.json
    renderer_json webgl '' >> renderer-bundles.json
    models=''
    if test -s crystal-bevy-voxel_bg.wasm; then
        scenery=$(version_model open-models)
        people=$(version_model open-people)
        models=",\"models\":\"$scenery\",\"people\":\"$people\""
        version_renderer crystal-bevy-voxel
        printf ',' >> renderer-bundles.json
        renderer_json voxel "$models" >> renderer-bundles.json
    fi
    if test -s crystal-bevy-webgpu_bg.wasm; then
        version_renderer crystal-bevy-webgpu
        printf ',' >> renderer-bundles.json
        renderer_json webgpu "$models" >> renderer-bundles.json
    fi
    printf '}\n' >> renderer-bundles.json
    grep -Fq 'const releaseBundles = null;' renderer-bundle.js
    sed "s|const releaseBundles = null;|const releaseBundles = $(cat renderer-bundles.json);|; s|./crystal-bevy.js|./$bundle_name.js|g; s|./crystal-bevy_bg.wasm|./$bundle_name.wasm|g" renderer-bundle.js > renderer-bundle.next.js
    mv renderer-bundle.next.js renderer-bundle.js
fi

# Worker protocols and their Rust modules must update together as well.
# Normalize authored entry points before hashing. Git Bash can otherwise
# convert CRLF during the import rewrite and invalidate the worker pair.
for entry in audio-worker.js terrain-worker.js actor-worker.js; do
    test -f "$entry" || continue
    sed 's/\r$//' "$entry" > "$entry.next"
    mv "$entry.next" "$entry"
done
cpu_workers=0
for role in terrain actor; do
    module="crystal-$role-worker"
    if ! test -s "${module}_bg.wasm"; then continue; fi
    cpu_workers=1
    worker_hash=$(cat "$module.js" "${module}_bg.wasm" "$role-worker.js" | sha256sum | cut -d ' ' -f 1)
    worker_name="$module-$worker_hash"
    sed "s/${module}_bg\\.wasm/$worker_name.wasm/g" "$module.js" > "$worker_name.js"
    mv "${module}_bg.wasm" "$worker_name.wasm"
    gzip -n -9 -c "$worker_name.wasm" > "$worker_name.wasm.gz"
    sed "s|./$module.js|./$worker_name.js|g; s|./${module}_bg.wasm|./$worker_name.wasm|g" "$role-worker.js" > "$role-worker-$worker_hash.js"
    for client in terrain-worker-client.js actor-worker-bridge.js; do
        sed "s|./$role-worker.js|./$role-worker-$worker_hash.js|g" "$client" > "$client.next"
        mv "$client.next" "$client"
    done
    rm "$module.js" "$role-worker.js"
done
# The session and its controls import one another. Give both imports a
# single revision so the browser creates just one session module instance.
if test -f browser-session.js && test -f session-controls.js; then
    revision=$(cat browser-session.js session-controls.js | sha256sum | cut -d ' ' -f 1)
    for source in "$player" browser-session.js session-controls.js; do
        sed -E "s#(\./(browser-session|session-controls)\.js)(\?v=[a-zA-Z0-9-]+)?#\1?v=$revision#g" "$source" > "$source.next"
        mv "$source.next" "$source"
    done
fi
if test -f asset-progress.js; then
    revision=$(sha256sum asset-progress.js | cut -d ' ' -f 1)
    sed -E "s#\./asset-progress\.js(\?v=[a-zA-Z0-9-]+)?#./asset-progress.js?v=$revision#g" "$player" > "$player.next"
    mv "$player.next" "$player"
fi
# Dependency order: shared leaves first, then importing bridges and page.
version_client() {
    client_hash=$(sha256sum "$1.$2" | cut -d ' ' -f 1)
    mv "$1.$2" "$1-$client_hash.$2"
    rm -f "$1.$2.gz"
    for source in "$player" *.js; do
        # Rewriting even an unchanged file can convert CRLF on Windows,
        # invalidating already published dependency hashes.
        grep -Fq "/$1.$2" "$source" || continue
        sed -E "s|/$1\.$2(\?v=[a-zA-Z0-9-]+)?|/$1-$client_hash.$2|g" "$source" > "$source.next"
        mv "$source.next" "$source"
    done
}
if test "$cpu_workers" = 1; then
    for client in cpu-worker-lifecycle cpu-worker-pool terrain-worker-client terrain-worker-bridge actor-worker-bridge cpu-worker-policy gpu-shaders; do
        version_client "$client" js
    done
fi
for client in view-preference view-toggle view-navigation renderer-bundle; do
    if test -s "$client.js"; then version_client "$client" js; fi
done
if test -s view-navigation.css; then version_client view-navigation css; fi

# The audio worker and its Rust module must also update as one versioned pair.
# A CSP-only change does not alter these bytes: use an explicit policy URL
# revision so an immutable pre-fix WebKit response cannot block module imports.
audio_hash=$(cat crystal-audio.js crystal-audio_bg.wasm audio-worker.js | sha256sum | cut -d ' ' -f 1)
audio_name="crystal-audio-$audio_hash"
sed "s/crystal-audio_bg\.wasm/$audio_name.wasm/g" crystal-audio.js > "$audio_name.js"
mv crystal-audio_bg.wasm "$audio_name.wasm"
gzip -n -9 -c "$audio_name.wasm" > "$audio_name.wasm.gz"
sed "s|'./crystal-audio.js'|'./$audio_name.js'|g; s|./crystal-audio_bg.wasm|./$audio_name.wasm|g" audio-worker.js > audio-worker.versioned.js
mv audio-worker.versioned.js "audio-worker-$audio_hash.js"
sed "s|'./audio-worker.js'|'./audio-worker-$audio_hash.js?csp=20261229-v2'|g; s|./crystal-audio_bg.wasm|./$audio_name.wasm|g" "$player" > "$player.versioned"
mv "$player.versioned" "$player"
rm -f crystal-audio.js crystal-audio_bg.wasm.gz audio-worker.js
# Pair hashes include glue. Cache validation needs the decoded binary hashes.
audio_sha=$(sha256sum "$audio_name.wasm" | cut -d ' ' -f 1)
sed 's/data-engine=""/data-engine="'$engine_sha'"/; s/data-audio=""/data-audio="'$audio_sha'"/' "$player" > "$player.next"
mv "$player.next" "$player"
fi

# Optional Flygon: version both worker imports against one neural module pair.
if test -s flygon/crystal_flygon_bg.wasm; then
    flygon_hash=$(cat flygon/crystal_flygon.js flygon/crystal_flygon_bg.wasm | sha256sum | cut -d ' ' -f 1)
    flygon_name="crystal_flygon-$flygon_hash"
    sed "s/crystal_flygon_bg\\.wasm/$flygon_name.wasm/g" flygon/crystal_flygon.js > "flygon/$flygon_name.js"
    mv flygon/crystal_flygon_bg.wasm "flygon/$flygon_name.wasm"
    gzip -n -9 -c "flygon/$flygon_name.wasm" > "flygon/$flygon_name.wasm.gz"
    for worker in flygon-worker flygon-view-worker; do
        sed "s|flygon/crystal_flygon.js|flygon/$flygon_name.js|g; s|flygon/crystal_flygon_bg.wasm|flygon/$flygon_name.wasm|g" "$worker.js" > "$worker.next"
        mv "$worker.next" "$worker.js"
        worker_hash=$(sha256sum "$worker.js" | cut -d ' ' -f 1)
        mv "$worker.js" "$worker-$worker_hash.js"
        for ui in flygon.js flygon-view.js; do
            sed "s|./$worker.js|./$worker-$worker_hash.js|g" "$ui" > "$ui.next"
            mv "$ui.next" "$ui"
        done
    done
    view_hash=$(sha256sum flygon-view.js | cut -d ' ' -f 1)
    mv flygon-view.js "flygon-view-$view_hash.js"
    sed "s|./flygon-view.js|./flygon-view-$view_hash.js|g" flygon.js > flygon.next.js
    mv flygon.next.js flygon.js
    ui_hash=$(sha256sum flygon.js | cut -d ' ' -f 1)
    mv flygon.js "flygon-$ui_hash.js"
    sed "s|./flygon.js|./flygon-$ui_hash.js|g" flygon.html > flygon.next.html
    mv flygon.next.html flygon.html
    rm flygon/crystal_flygon.js
fi

# Additive images can retain older precompressed sidecars. Refresh every page
# and browser asset written by this build so gzip requests get the same release.
for asset in ./*.html ./*.js ./*.css; do
    test -f "$asset" || continue
    gzip -n -9 -c "$asset" > "$asset.gz"
done
