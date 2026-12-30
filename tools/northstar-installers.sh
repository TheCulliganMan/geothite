#!/bin/bash
# GNU tar on Linux. Only the three-platform assembly also needs NSIS.
# Both views ship in one executable per platform, including the signed Mac app.
set -euo pipefail
input=$(realpath "${1:?standalone builds}")
out=$(realpath -m "${2:?installer output directory}")
version=${3:?ten-digit NORTHSTAR_RELEASE}
mode=${4:-all}
[[ $mode == all || $mode == --linux-only ]] || { echo 'Expected --linux-only or no mode' >&2; exit 1; }
[[ $version =~ ^[1-9][0-9]{9}$ ]] || { echo 'Expected a ten-digit NORTHSTAR_RELEASE' >&2; exit 1; }
(cd "$input"; sha256sum --check --strict SHA256SUMS.txt)
mkdir -p "$out"
work=$(mktemp -d)
trap 'rm -rf -- "$work"' EXIT
cd "$work"
mkdir Geothite
cp "$input"/{core-modular.crystalpack,LICENSE,geothite.png,Northstar} Geothite/
if [[ $mode == all ]]; then
    cp "$input"/{geothite.ico,Northstar.exe} Geothite/
    cp "$input/Northstar-macOS.pkg" .
    cat > setup.nsi <<'EOF'
Unicode true
RequestExecutionLevel user
Name "Northstar"
OutFile "Northstar-Windows.exe"
InstallDir "$LOCALAPPDATA\Programs\Northstar"
Icon "Geothite\geothite.ico"
!define KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\Northstar"
Page directory
Page instfiles
UninstPage uninstConfirm
UninstPage instfiles
Section
  SetOutPath "$INSTDIR"
  File Geothite\Northstar.exe
  File Geothite\core-modular.crystalpack
  File Geothite\LICENSE
  File Geothite\geothite.ico
  ReadRegStr $0 HKCU "${KEY}" "UninstallString"
  StrCmp $0 '"$INSTDIR\Uninstall.exe"' 0 +2
  Delete "$INSTDIR\Geothite.exe"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  CreateShortcut "$SMPROGRAMS\Northstar.lnk" "$INSTDIR\Northstar.exe" "" "$INSTDIR\geothite.ico"
  WriteRegStr HKCU "${KEY}" "DisplayName" "Northstar"
  WriteRegStr HKCU "${KEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${KEY}" "DisplayIcon" "$INSTDIR\geothite.ico"
  WriteRegStr HKCU "${KEY}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
SectionEnd
Section "Uninstall"
  Delete "$SMPROGRAMS\Northstar.lnk"
  Delete "$INSTDIR\Northstar.exe"
  Delete "$INSTDIR\geothite.ico"
  Delete "$INSTDIR\LICENSE"
  Delete "$INSTDIR\core-modular.crystalpack"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
  DeleteRegKey HKCU "${KEY}"
SectionEnd
EOF
    makensis -DVERSION="$version" setup.nsi
fi
# An oversized executable uses a signed launcher that pins the original .run.
# Rebuilding its tar payload would invalidate that pin.
if [[ $mode == all && -d "$input/linux-update" ]]; then
    cp "$input/Northstar-Linux-x86_64.run" .
    chmod +x Northstar-Linux-x86_64.run
else
# A user-local self-extractor also works on SteamOS with a read-only system.
tar czf payload.tgz -C Geothite Northstar core-modular.crystalpack LICENSE geothite.png
cat > Northstar-Linux-x86_64.run <<'EOF'
#!/bin/sh
set -eu
case "${XDG_DATA_HOME:-}" in
    /*) data=$XDG_DATA_HOME ;;
    *) data="$HOME/.local/share" ;;
esac
case "$data" in
    *[[:cntrl:]]*) echo "Invalid data directory." >&2; exit 1 ;;
    /*) ;;
    *) echo "Use an absolute home directory." >&2; exit 1 ;;
esac
dir="$data/northstar"
entry="$data/applications/northstar.desktop"
mkdir -p "$dir" "$data/applications"
exec 9<"$dir"
flock -n 9 || { echo "Northstar installation already in progress." >&2; exit 1; }

# Stage on the installation filesystem. /tmp can be small or mounted noexec.
tmp=$(mktemp -d "$dir/.install.XXXXXXXX")
menu=
pending=
cleanup() {
    # Roll back a failed rename, including failure to publish the menu entry.
    for name in $pending; do
        if [ -e "$tmp/$name" ] || [ -L "$tmp/$name" ]; then continue; fi
        if [ -e "$tmp/old/$name" ] || [ -L "$tmp/old/$name" ]; then
            mv -fT "$tmp/old/$name" "$dir/$name"
        else
            rm -f "$dir/$name"
        fi
    done
    if [ -n "$menu" ]; then rm -f "$menu"; fi
    rm -rf -- "$tmp"
}
trap cleanup EXIT
trap 'exit 1' HUP INT TERM
tail -n +"$(awk '/^__PAYLOAD__$/ {print NR+1;exit}' "$0")" -- "$0" > "$tmp/game.tgz"
EOF
echo "version=$version" >> Northstar-Linux-x86_64.run
echo "echo '$(sha256sum payload.tgz | cut -d' ' -f1)  game.tgz' | (cd \"\$tmp\" && sha256sum -c -)" >> Northstar-Linux-x86_64.run
cat >> Northstar-Linux-x86_64.run <<'EOF'
tar xzf "$tmp/game.tgz" -C "$tmp"
rm "$tmp/game.tgz"
chmod 644 "$tmp/core-modular.crystalpack" "$tmp/geothite.png" "$tmp/LICENSE"
chmod 755 "$tmp/Northstar"
if ! HOME="$tmp" XDG_DATA_HOME="$tmp/data" "$tmp/Northstar" --check-installation > "$tmp/check" ||
   ! grep -Fxq "Northstar release: $version" "$tmp/check" ||
   ! grep -Fxq "Northstar views: 2D + 3D" "$tmp/check"; then
    echo "Northstar could not verify release $version. Installation cancelled." >&2
    exit 1
fi

# Desktop entries encode Exec arguments separately from plain path fields.
exec_path=$(printf '%s' "$dir" | sed 's/[\\`"$]/\\&/g; s/\\/\\\\/g; s/%/%%/g')
path=$(printf '%s' "$dir" | sed 's/\\/\\\\/g')
menu=$(mktemp "$data/applications/.northstar.XXXXXXXX")
cat > "$menu" <<END
[Desktop Entry]
Name=Northstar
Type=Application
Categories=Game;
Exec="$exec_path/Northstar"
Path=$path
Icon=$path/geothite.png
Terminal=false
END
chmod 644 "$menu"
cat > "$tmp/uninstall.sh" <<'END'
#!/bin/sh
set -eu
cd "$(dirname "$0")"
exec 9<.
flock -n 9 || { echo "Northstar installation already in progress." >&2; exit 1; }
if [ "$(readlink Geothite || true)" = Northstar ]; then rm -f Geothite; fi
rm -f -- ../applications/northstar.desktop Northstar geothite.png core-modular.crystalpack LICENSE uninstall.sh
END
chmod 755 "$tmp/uninstall.sh"

# Keep Steam's original target and any older Geothite shortcut working.
files="LICENSE geothite.png uninstall.sh core-modular.crystalpack Northstar"
if [ -f "$entry" ] && grep -Fxq "Exec=\"$dir/Geothite\"" "$entry"; then
    ln -s Northstar "$tmp/Geothite"
    files="$files Geothite"
fi
mkdir "$tmp/old"
for name in $files; do
    if [ -e "$dir/$name" ] || [ -L "$dir/$name" ]; then
        ln -P "$dir/$name" "$tmp/old/$name"
    fi
    pending="$name $pending"
    mv -fT "$tmp/$name" "$dir/$name"
done
mv -fT "$menu" "$entry"
pending=
printf 'Installed Northstar %s in Games.\n' "$version"
printf 'On Steam Deck, add "%s/Northstar" as a non-Steam game and use a Gamepad layout.\n' "$dir"
printf 'Choose Restart to update on the title screen, or update on your next launch.\n'
printf 'To uninstall, run "%s/uninstall.sh". Saves are kept.\n' "$dir"
exit 0
__PAYLOAD__
EOF
cat payload.tgz >> Northstar-Linux-x86_64.run
chmod +x Northstar-Linux-x86_64.run
fi
outputs=(Northstar-Linux-x86_64.run)
if [[ $mode == all ]]; then outputs+=(Northstar-macOS.pkg Northstar-Windows.exe); fi
sha256sum "${outputs[@]}" > SHA256SUMS.txt
cp Northstar-* SHA256SUMS.txt "$out/"
