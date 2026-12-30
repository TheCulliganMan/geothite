#!/bin/bash
# Use only checksum-verified installers. The client receives no inputs and
# stays at startup, with all installs, saves and updates in temporary homes.
set -euo pipefail
current=$(realpath "${1:?current .run}")
version=${2:?expected release number}
[[ "$version" =~ ^[1-9][0-9]{9}$ ]]
work=$(mktemp -d)
pid=
wm=
stop() {
    if [[ -n "$pid" ]]; then
        kill "$pid" 2>/dev/null || true
        wait "$pid" || true
        pid=
    fi
}
cleanup() {
    stop
    if [[ -n "${wm:-}" ]]; then
        kill "$wm" 2>/dev/null || true
        wait "$wm" || true
    fi
    rm -rf -- "$work"
}
trap cleanup EXIT
trap 'tail -n 30 "$work"/*.log 2>/dev/null || true' ERR
cd "$work"
# Headless CI has no sound card. Keep the real audio initialization path
# with a private ALSA sink, independent of the host's devices and volume.
printf 'pcm.!default { type null }\n' > "$work/alsa.conf"
export ALSA_CONFIG_PATH="$work/alsa.conf"
unset XDG_DATA_HOME XDG_CONFIG_HOME XDG_CACHE_HOME XDG_STATE_HOME WAYLAND_DISPLAY
export HOME="$work/current"
mkdir -p "$HOME"
# Xvfb needs a window manager to honor borderless fullscreen requests.
openbox --sm-disable > wm.log 2>&1 &
wm=$!
sh "$current"
fresh="$HOME/.local/share/northstar"
grep -Fx "Exec=\"$fresh/Northstar\"" "$HOME/.local/share/applications/northstar.desktop"
"$fresh/Northstar" --check-installation > current.log
grep -Fx "Northstar release: $version" current.log
grep -F "Save: $HOME/.local/share/geothite/saves/" current.log
if "$fresh/Northstar" --check-installation --multiplayer-server ws://127.0.0.1:1; then
    echo 'Expected the single-player build to reject multiplayer options.' >&2
    exit 1
fi

export SteamDeck=1
shortcut="$fresh/Northstar"
sha256sum "$shortcut" > shortcut.sha256
"$shortcut" > relaunch.log 2>&1 &
pid=$!
for _ in {1..60}; do
    kill -0 "$pid"
    kill -0 "$wm"
    if [[ "$(readlink "/proc/$pid/exe")" == "$shortcut" ]] &&
        window=$(xdotool search --onlyvisible --limit 1 --pid "$pid") &&
        xdotool getwindowgeometry "$window" | grep -Fx '  Geometry: 1280x800'; then
        sleep 5
        kill -0 "$pid"
        sha256sum -c shortcut.sha256
        echo "Linux installer launched release $version"
        exit 0
    fi
    sleep 1
done
echo "No visible 1280x800 window for the verified update $version" >&2
tail -n 30 relaunch.log
exit 1
