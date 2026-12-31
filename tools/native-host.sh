#!/bin/bash
# Run over a trusted SSH connection or directly on the builder. Standard
# input and output carry binary streams. Diagnostics always go to stderr.
set -euo pipefail
umask 077
exec 3>&1 1>&2
action=$1
root=$2
expected_host=$3
installed=northstar-builder:current
image=$installed
if [[ -n "$expected_host" && $(hostname) != "$expected_host" ]]; then
    echo 'Unexpected release host'
    exit 1
fi

require_space() {
    df -h "$1"
    df -Pk "$1" | awk -v extra="$2" 'NR==2 {
        free = $4 - extra * 1048576
        if (free < 0.15 * $2 || ($2 >= 524288000 && free < 104857600)) {
            print "Insufficient free space for the native builder"
            exit 1
        }
    }'
}

[[ $(uname -sm) == 'Linux x86_64' ]] || { echo 'Use an x86-64 Linux Docker host'; exit 1; }
if [[ -z "$root" ]]; then
    root="$HOME/.local/share/northstar-builder"
    mkdir -p "$root"
fi
cd "$root"
root=$PWD
exec 9>>.geothite-build.lock
flock -n 9 || { echo 'Another Geothite build is active'; exit 1; }
if [[ -e releases/.geothite-build.lock ]]; then
    exec 8>>releases/.geothite-build.lock
    flock -n 8 || { echo 'Another Geothite release is active'; exit 1; }
fi

live_release() {
    local tag id health
    read -r tag id health < <(docker inspect -f '{{.Config.Image}} {{.Image}} {{.State.Health.Status}}' homelab-geothite-1)
    [[ $health == healthy && $tag =~ ^geothite:([a-z0-9][a-z0-9._-]*)-final$ ]]
    live="$root/releases/${BASH_REMATCH[1]}"
    [[ -d $live && ! -L $live ]]
    python3 - "$live/web-rollout.json" "$tag" "$id" <<'PY'
import json, sys
with open(sys.argv[1]) as f:
    record = json.load(f)
if (record['image'], record['image_id']) != tuple(sys.argv[2:]):
    sys.exit("The active image differs from its release receipt")
PY
    downloads="$live/image/web/downloads"
}

case "$action" in
    promote-mac|rehearse-mac)
        exec 7>>/mnt/homelab/.geothite-build.lock
        flock -n 7 || { echo 'Homelab build lock is busy'; exit 1; }
        live_release
        require_space . 12
        work=$(mktemp -d "$root/.mac-publish.XXXXXXXX")
        trap 'rm -r -- "$work"' EXIT
        tar --no-same-owner -C "$work" -xf - mac_pop.py mac_layers.py
        python3 -B "$work/mac_pop.py" "$live" "$action" "${5:-}" "${6:-}"
        df -h .
        exit ;;
    current)
        live_release
        tar -C "$downloads" -cf - SHA256SUMS.txt updates/{linux,macos,windows}.signed >&3
        exit ;;
    stage)
        live_release
        require_space . 12
        work=$(mktemp -d "$root/.native-stage.XXXXXXXX")
        trap 'rm -rf -- "$work"' EXIT
        cd "$work"
        tar --no-same-owner -xf -
        python3 -B native_stage.py "$live" "$root"
        exit ;;
    setup|linux|macos|dmg)
        [[ -c /dev/kvm ]] || { echo 'The Linux builder needs /dev/kvm'; exit 1; }
        if [[ $action == dmg || -n ${5:-} ]]; then live_release; fi ;;
    *) echo "Unknown release action"; exit 1 ;;
esac

work=$(mktemp -d "$root/.native-job.XXXXXXXX")
cleanup() {
    if [[ $image != "$installed" ]]; then
        docker image rm "$image" >/dev/null 2>&1 || true
    fi
    rm -rf -- "$work"
}
trap cleanup EXIT
label='{{index .Config.Labels "io.northstar.builder"}}'
if [[ $action == setup ]]; then
    if [[ $(docker image inspect --format "$label" "$installed" 2>/dev/null || true) == "$4" ]]; then
        cat >/dev/null
        echo 'The installed Northstar builder already matches this checkout.'
    else
        require_space "$root" 28
        image="northstar-builder:setup-${work##*.}"
        docker build --pull=false --tag "$image" --label "io.northstar.builder=$4" -
    fi
    # A deployment probe boots the toolchain only. No game sources are present.
    action=ready
fi
[[ $(docker image inspect --format "$label" "$image" 2>/dev/null || true) == "$4" ]] || {
    echo 'Builder inputs changed. Run just release-setup.'
    exit 1
}
cd "$work"
args=(--rm --read-only --cap-drop ALL --security-opt no-new-privileges
      --user "$(id -u):$(id -g)" --pids-limit 256 --cpus 2 --memory 5g
      --device /dev/kvm:/dev/kvm:rw --group-add "$(stat -c %g /dev/kvm)"
      --mount "type=bind,src=$work,dst=/work" --tmpfs /tmp:rw,nosuid,nodev,size=128m)
if [[ $action == dmg ]]; then
    require_space . 24
    pkg="$downloads/Northstar-macOS.pkg"
    [[ -f $pkg && ! -L $pkg && "$5" =~ ^[a-f0-9]{64}$ ]]
    printf '%s  %s\n' "$5" "$pkg" | sha256sum -c -
    tar -xzf -
    args+=(--network none --mount "type=bind,src=$pkg,dst=/installer.pkg,readonly")
else
    if [[ $action != ready ]]; then
        require_space . 72
        mkdir -p "$root/.native-registry" cargo/registry
        args+=(--mount "type=bind,src=$root/.native-registry,dst=/work/cargo/registry")
        if [[ -n ${5:-} ]]; then
            pack="$live/input.crystalpack"
            [[ -f $pack && ! -L $pack && "$5" =~ ^[a-f0-9]{64}$ ]]
            printf '%s  %s\n' "$5" "$pack" | sha256sum -c -
            args+=(--mount "type=bind,src=$pack,dst=/work/core-modular.crystalpack,readonly")
        fi
        tar -xzf -
    else
        args+=(--network none)
    fi
fi
docker run "${args[@]}" "$image" "$action" >&3
if [[ $action == ready && $image != "$installed" ]]; then
    old=$(docker image inspect --format '{{.Id}}' "$installed" 2>/dev/null || true)
    docker tag "$image" "$installed"
    if [[ -n $old && $(docker image inspect --format '{{len .RepoTags}}' "$old") == 0 ]]; then
        docker image rm "$old"
    fi
fi
