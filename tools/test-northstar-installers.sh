#!/bin/bash
# Exercise the generated .run with isolated data and a non-graphical test client.
set -euo pipefail
builder=$(realpath "$(dirname "$0")/northstar-installers.sh")
work=$(mktemp -d)
trap 'rm -rf -- "$work"' EXIT
cd "$work"
export HOME="$work/Deck User"
unset XDG_DATA_HOME
mkdir bin input
export PATH="$work/bin:$PATH"
# Only the Linux self-extractor is under test.
printf '#!/bin/sh\ntouch Northstar-Windows.exe\n' > bin/makensis
chmod +x bin/makensis
touch input/{LICENSE,geothite.ico,geothite.png,Northstar.exe,Northstar-macOS.pkg}
cat > client <<'EOF'
#!/bin/sh
set -eu
test "$#" = 1
test "$1" = --check-installation
test "$HOME" = "$(dirname "$0")"
test "$XDG_DATA_HOME" = "$HOME/data"
test "$(cat "$HOME/core-modular.crystalpack")" = '@VERSION@'
echo 'Northstar release: @VERSION@'
echo 'Northstar views: 2D + 3D'
test "${FAIL_CHECK:-0}" = 0
EOF

installer="$work/output/Northstar-Linux-x86_64.run"
package() {
    sed "s/@VERSION@/$1/g" client > input/Northstar
    printf '%s\n' "$1" > input/core-modular.crystalpack
    printf '%s\n' "$1" > input/geothite.png
    (cd input && sha256sum Northstar Northstar.exe Northstar-macOS.pkg core-modular.crystalpack \
        LICENSE geothite.ico geothite.png > SHA256SUMS.txt)
    bash "$builder" input output "${2:-$1}" > build.log
    (cd output && sha256sum --check --quiet SHA256SUMS.txt)
}

expect_failure() {
    if "$@" >failure.log 2>&1; then
        echo "Unexpected success: $*" >&2
        exit 1
    fi
    sha256sum --check --quiet previous.sha256
    if compgen -G "$dir/.install.*" || compgen -G "$data/applications/.northstar.*"; then
        echo "Installer left temporary files" >&2
        exit 1
    fi
}

data="$HOME/.local/share"
dir="$data/northstar"
entry="$data/applications/northstar.desktop"
mkdir -p "$data/geothite/saves" "$data/geothite/northstar-updates/2000000001"
printf 'progress\n' > "$data/geothite/saves/test.crystalsave"
printf 'backup\n' > "$data/geothite/saves/test.crystalsave.bak"
printf 'update\n' > "$data/geothite/northstar-updates/2000000001/release.signed"
sha256sum "$data"/geothite/{saves/*,northstar-updates/*/*} > user.sha256
package 1000000001
sh "$installer"
test -x "$dir/Northstar"
test -x "$dir/uninstall.sh"
grep -Fxq "Exec=\"$dir/Northstar\"" "$entry"
sha256sum "$dir"/* "$entry" > previous.sha256

printf 'tampered\n' >> "$installer"
expect_failure sh "$installer"
package 1000000001 1000000002
expect_failure sh "$installer"
grep -Fq 'could not verify release 1000000002' failure.log
package 1000000002
expect_failure env FAIL_CHECK=1 sh "$installer"
grep -Fq 'could not verify release 1000000002' failure.log
expect_failure flock -x "$dir" sh "$installer"
grep -Fq 'installation already in progress' failure.log

# Fail only the final menu rename, after the client and pack have changed.
cat > bin/mv <<'EOF'
#!/bin/sh
case "$3" in */applications/northstar.desktop) echo 'Menu rename failed' >&2; exit 1 ;; esac
exec /usr/bin/mv "$@"
EOF
chmod +x bin/mv
expect_failure sh "$installer"
grep -Fq 'Menu rename failed' failure.log
rm bin/mv
TMPDIR="$work/missing" bash --posix "$installer"
cmp input/Northstar "$dir/Northstar"
cmp input/core-modular.crystalpack "$dir/core-modular.crystalpack"
grep -Fxq "Exec=\"$dir/Northstar\"" "$entry"
"$dir/uninstall.sh"
test ! -e "$entry"
test ! -e "$dir/Northstar"
sha256sum --check --quiet user.sha256

# Keep old Steam shortcuts usable and escape field codes in custom menu paths.
export XDG_DATA_HOME="$work/100% Games"
dir="$XDG_DATA_HOME/northstar"
entry="$XDG_DATA_HOME/applications/northstar.desktop"
mkdir -p "$dir" "$XDG_DATA_HOME/applications"
touch "$dir/Geothite"
printf 'Exec="%s/Geothite"\n' "$dir" > "$entry"
sh "$installer"
test "$(readlink "$dir/Geothite")" = Northstar
grep -Fxq "Exec=\"$work/100%% Games/northstar/Northstar\"" "$entry"
"$dir/uninstall.sh"
test ! -L "$dir/Geothite"
