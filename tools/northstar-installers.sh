#!/bin/bash
# Linux release host with NSIS and GNU tar.
# Inputs are the verified 2D portable builds, including the signed Mac app.
set -euo pipefail
input=$(realpath "${1:?2D portable builds}")
out=$(realpath -m "${2:?installer output directory}")
version=${3:?numeric release version}
[[ $version =~ ^[0-9]+(\.[0-9]+)*$ ]]
(cd "$input"; sha256sum --check --strict SHA256SUMS.txt)
mkdir -p "$out"
work=$(mktemp -d)
trap 'rm -rf -- "$work"' EXIT
cd "$work"
mkdir Geothite
cp "$input"/{core-modular.crystalpack,LICENSE,geothite.ico,geothite.png,Northstar.exe,Northstar} Geothite/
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
# A user-local self-extractor also works on SteamOS with a read-only system.
tar czf payload.tgz -C Geothite Northstar core-modular.crystalpack LICENSE geothite.png
cat > Northstar-Linux-x86_64.run <<'EOF'
#!/bin/sh
set -eu
data=${XDG_DATA_HOME:-"$HOME/.local/share"}
dir="$data/northstar"
entry="$data/applications/northstar.desktop"
case "$data" in /*) ;; *) exit 1;; esac
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
tail -n +"$(awk '/^__PAYLOAD__$/ {print NR+1;exit}' "$0")" "$0" > "$tmp/game.tgz"
EOF
echo "echo '$(sha256sum payload.tgz | cut -d' ' -f1)  game.tgz' | (cd \"\$tmp\" && sha256sum -c -)" >> Northstar-Linux-x86_64.run
cat >> Northstar-Linux-x86_64.run <<'EOF'
tar xzf "$tmp/game.tgz" -C "$tmp"
mkdir -p "$dir" "$data/applications"
install -m 644 "$tmp/core-modular.crystalpack" "$tmp/geothite.png" "$tmp/LICENSE" "$dir/"
install -m 755 "$tmp/Northstar" "$dir/"
if test -f "$entry" && grep -Fxq "Exec=\"$dir/Geothite\"" "$entry"; then
    ln -sf Northstar "$dir/Geothite"
fi
cat > "$entry" <<END
[Desktop Entry]
Name=Northstar
Type=Application
Categories=Game;
Exec="$dir/Northstar"
Path=$dir
Icon=$dir/geothite.png
Terminal=false
END
cat > "$dir/uninstall.sh" <<'END'
#!/bin/sh
set -eu
cd "$(dirname "$0")"
if [ "$(readlink Geothite || true)" = Northstar ]; then rm -f Geothite; fi
rm -f -- ../applications/northstar.desktop Northstar geothite.png core-modular.crystalpack LICENSE uninstall.sh
END
chmod +x "$dir/uninstall.sh"
echo "Installed Northstar in Games. To remove it, run $dir/uninstall.sh"
exit 0
__PAYLOAD__
EOF
cat payload.tgz >> Northstar-Linux-x86_64.run
chmod +x Northstar-Linux-x86_64.run
sha256sum Northstar-Linux-x86_64.run Northstar-macOS.pkg Northstar-Windows.exe > SHA256SUMS.txt
cp Northstar-* SHA256SUMS.txt "$out/"
