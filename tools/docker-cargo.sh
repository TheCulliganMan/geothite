#!/bin/bash
# Keep Cargo's mtime checks valid across archived checkouts in a locked
# BuildKit target cache. A change gets a new timestamp even on a rollback.
set -euo pipefail
mkdir -p target/input-stamps/files
now=$(date +%s.%N)
scratch=$(mktemp -d)

# Rows are NUL-terminated "time digest path". Sorting by time lets touch
# restore whole batches, including the first build, in a handful of calls.
restore_times() {
    local row fields time='' paths=()
    while IFS= read -r -d '' row; do
        if (( ${#paths[@]} )) && [[ ${row%% *} != "$time" || ${#paths[@]} -ge 256 ]]; then
            touch -h -d "@$time" -- "${paths[@]}"
            paths=()
        fi
        time=${row%% *}
        fields=${row#* }
        paths+=("${fields#* }")
    done
    if (( ${#paths[@]} )); then
        touch -h -d "@$time" -- "${paths[@]}"
    fi
}

# Keep separate histories for the actual inputs of each Docker stage. A
# renderer edit must not reset build.rs, its helpers or unrelated includes.
stamp_inputs() {
    local group=$1 index="target/input-stamps/files/${1//\//-}"
    local row fields path previous time
    local -A old=() digest=() changed=()
    find "$group" -type f -print0 -o -type d -fprint0 "$scratch/dirs" -o -fprint0 "$scratch/special" |
        xargs -0 -r sha256sum --zero -- > "$scratch/files"
    if [[ -s "$scratch/special" ]]; then
        # Symlink targets can change independently of the name in this tree.
        # Invalidate the group conservatively without following links.
        rm -f -- "$index"
        find "$group" -exec touch -h -- {} +
        return
    fi
    while IFS= read -r -d '' row; do
        # sha256sum --zero writes 64 hex digits and two separator bytes.
        digest["${row:66}"]=${row:0:64}
    done < "$scratch/files"
    while IFS= read -r -d '' path; do
        digest["$path"]=dir
    done < "$scratch/dirs"
    if [[ -f "$index" ]]; then
        while IFS= read -r -d '' row; do
            fields=${row#* }
            old["${fields#* }"]="${row%% *} ${fields%% *}"
        done < "$index"
    fi

    # Include vanished files so Cargo's directory watches see removals.
    for path in "${!old[@]}" "${!digest[@]}"; do
        previous=${old[$path]-}
        [[ ${previous#* } == "${digest[$path]-}" ]] && continue
        while [[ $path == "$group" || $path == "$group/"* ]]; do
            [[ ${changed[$path]-} ]] && break
            changed["$path"]=1
            [[ $path == "$group" ]] && break
            path=${path%/*}
        done
    done
    for path in "${!digest[@]}"; do
        previous=${old[$path]-}
        time=${previous%% *}
        if [[ ${changed[$path]-} ]]; then time=$now; fi
        printf '%s %s %s\0' "$time" "${digest[$path]}" "$path"
    done > "$index.next"
    LC_ALL=C sort -z "$index.next" | restore_times
    # Never let a partial index survive as the basis for the next build.
    mv "$index.next" "$index"
}

for group in crates/* planning/minnesota modpacks assets/terrain art/battles; do
    [[ -d "$group" ]] || continue
    stamp_inputs "$group"
done
rm -f -- "$scratch/dirs" "$scratch/special" "$scratch/files"
rmdir "$scratch"
# Cargo resolves every workspace member, even for a single --package.
for member in /layout/*; do
    [[ -d "$member" ]] || continue
    [[ -d "crates/${member##*/}" ]] || cp -r "$member" crates/
done
exec cargo "$@"
