#!/bin/bash
# Seed a private installer smoke with the old game's exact slot. Leave any
# new slot empty so only the signed client's normal startup can migrate it.
set -euo pipefail
saves=${1:?isolated saves directory}
expected=${2:?fresh expected saves directory}
old=${3:?previous installation check log}
new=${4:?current installation check log}
[[ "$saves" = /* && "$expected" = /* && -d "$saves" && ! -L "$saves" ]]
[[ ! -e "$expected" && ! -L "$expected" ]]

slot() {
    local path
    path=$(sed -n 's/^Save: //p' "$1")
    if [[ "${path%/*}" != "$saves" || ! "${path##*/}" =~ ^[[:alnum:]_+-]+-[a-f0-9]{64}-[a-f0-9]{64}\.crystalsave$ ]]; then
        echo "Unexpected desktop save path in $1" >&2
        return 1
    fi
    printf '%s\n' "${path##*/}"
}
previous=$(slot "$old")
current=$(slot "$new")
for name in "$previous" "$previous.bak" "$current" "$current.bak"; do
    [[ ! -e "$saves/$name" && ! -L "$saves/$name" ]]
done

NORTHSTAR_PREVIOUS_PACK=$(sed -n 's/^Verified game pack: //p' "$old")
CRYSTAL_POLISH_TARGET=$(sed -n 's/^Verified game pack: //p' "$new")
[[ -f "$NORTHSTAR_PREVIOUS_PACK" && -f "$CRYSTAL_POLISH_TARGET" ]]
export NORTHSTAR_PREVIOUS_PACK CRYSTAL_POLISH_TARGET NORTHSTAR_UPGRADE_FIXTURES="$expected"
export RUST_MIN_STACK=67108864 CARGO_INCREMENTAL=0
check=desktop_update_imports_previous_checkpoint
if [[ "$previous" = "$current" ]]; then
    cmp "$NORTHSTAR_PREVIOUS_PACK" "$CRYSTAL_POLISH_TARGET"
    # Beacon reads saves through v29. A checkpoint written by the v31
    # runtime blocks Beacon before it can start its update worker. Use the
    # shipped runtime's own fixture writer and the verified installed pack.
    if grep -Fxq 'Northstar release: 2026121501' "$old"; then
        revision=619bdeb5d23732b11599d944e20ccc317511ad1f
        repo=$(cd "$(dirname "$0")/.." && pwd)
        export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$repo/target}"
        fixture=$(mktemp -d "${expected}.writer.XXXXXXXX")
        if ! git -C "$repo" cat-file -e "$revision^{commit}" 2>/dev/null; then
            # Release runners have only the triggering revision.
            git init -q "$fixture"
            git -C "$fixture" fetch -q --no-tags --depth=1 \
                https://github.com/TheCulliganMan/geothite.git "$revision"
            repo=$fixture
        fi
        git -C "$repo" archive "$revision" -- .cargo Cargo.toml Cargo.lock \
            rust-toolchain.toml crates modpacks planning/minnesota \
            tools/northstar-upgrade-saves.sh | tar -xf - -C "$fixture"
        exec bash "$fixture/tools/northstar-upgrade-saves.sh" "$@"
    fi
    check=desktop_code_update_keeps_the_existing_slot
fi
cd "$(dirname "$0")/.."
if [[ -n "${NORTHSTAR_CHECKPOINT:-}" ]]; then
    # Verify both installed archives before using the isolated Linux fixture.
    digest=$(cat "$NORTHSTAR_CHECKPOINT/pack.sha256")
    prior=$(cat "$NORTHSTAR_CHECKPOINT/previous.sha256")
    [[ "$digest" =~ ^[a-f0-9]{64}$ && "$prior" =~ ^[a-f0-9]{64}$ ]]
    echo "$digest  $CRYSTAL_POLISH_TARGET" | shasum -a 256 -c -
    echo "$prior  $NORTHSTAR_PREVIOUS_PACK" | shasum -a 256 -c -
    mkdir "$expected"
    cp "$NORTHSTAR_CHECKPOINT/current.crystalsave" "$expected/"
    if [[ "$previous" = "$current" ]]; then
        cmp "$expected/current.crystalsave" "$NORTHSTAR_CHECKPOINT/current.crystalsave.bak"
        cp "$NORTHSTAR_CHECKPOINT/current.crystalsave.bak" "$expected/"
    else
        cp "$NORTHSTAR_CHECKPOINT/previous.crystalsave" "$expected/"
    fi
else
    df -h .
    if [[ -d "${CARGO_TARGET_DIR:-target}" ]]; then du -sh "${CARGO_TARGET_DIR:-target}"; fi
    df -k . | awk 'NR==2 { if ($4 < $2 * .15 || ($2 >= 524288000 && $4 < 104857600)) exit 1 }'
    cargo test --locked -p crystal-runtime --test harbor_saves "$check" -- --ignored --exact
fi

# The Rust check validated both recovery copies and resumed the migrated save.
# Compare both generations against these bytes after the real client relaunches.
mv "$expected/current.crystalsave" "$expected/$current"
if [[ "$previous" = "$current" ]]; then
    mv "$expected/current.crystalsave.bak" "$expected/$current.bak"
else
    mv "$expected/previous.crystalsave" "$expected/$previous"
    cp "$expected/$previous" "$expected/$previous.bak"
    cp "$expected/$current" "$expected/$current.bak"
fi
set -C
cat "$expected/$previous" > "$saves/$previous"
cat "$expected/$previous.bak" > "$saves/$previous.bak"
