#!/bin/bash
# Linux release host with NSIS, libarchive, GNU cpio and bomutils.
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
bsdtar xf "$input/Geothite-Windows.zip"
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
  File Geothite\Geothite.exe
  File Geothite\core-modular.crystalpack
  File Geothite\LICENSE
  File Geothite\geothite.ico
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  CreateShortcut "$SMPROGRAMS\Northstar.lnk" "$INSTDIR\Geothite.exe" "" "$INSTDIR\geothite.ico"
  WriteRegStr HKCU "${KEY}" "DisplayName" "Northstar"
  WriteRegStr HKCU "${KEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${KEY}" "DisplayIcon" "$INSTDIR\geothite.ico"
  WriteRegStr HKCU "${KEY}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
SectionEnd
Section "Uninstall"
  Delete "$SMPROGRAMS\Northstar.lnk"
  Delete "$INSTDIR\Geothite.exe"
  Delete "$INSTDIR\geothite.ico"
  Delete "$INSTDIR\LICENSE"
  Delete "$INSTDIR\core-modular.crystalpack"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
  DeleteRegKey HKCU "${KEY}"
SectionEnd
EOF
makensis -DVERSION="$version" setup.nsi
mkdir mac pkg
bsdtar -C mac -xf "$input/Geothite-macOS.zip" "Northstar.app"
test -x mac/Northstar.app/Contents/MacOS/NorthStar
(cd mac; find . -print0 | cpio --null -o -H odc --owner=0:0 | gzip -n > ../pkg/Payload)
mkbom -u 0 -g 0 mac pkg/Bom
cat > pkg/PackageInfo <<EOF
<?xml version="1.0" encoding="utf-8"?>
<pkg-info format-version="2" identifier="com.ryanculligan.northstar" version="$version" install-location="/Applications" auth="root" relocatable="false">
  <payload installKBytes="$(du -sk mac | cut -f1)" numberOfFiles="$(find mac | wc -l)"/>
</pkg-info>
EOF
# Payload is already a gzip-compressed cpio stream. Apple Installer reads
# that stream directly, so it must not have a second XAR compression layer.
bsdtar --format xar --options xar:compression=none -cf Northstar-macOS.pkg -C pkg PackageInfo Bom Payload
python3 - <<'PY'
import struct
import xml.etree.ElementTree as xml
import zlib

with open("Northstar-macOS.pkg", "rb") as archive:
    header = struct.unpack(">4sHHQQI", archive.read(28))
    toc = xml.fromstring(zlib.decompress(archive.read(header[3])))
    payload = toc.find("toc/file[name='Payload']/data")
    archive.seek(int(payload.findtext("offset")), 1)
    if archive.read(2) != b"\x1f\x8b":
        raise SystemExit("Mac installer requires a directly readable gzip payload")
PY

# A user-local self-extractor also works on SteamOS with a read-only system.
tar xzf "$input/Geothite-Linux-x86_64.tar.gz" Geothite/Geothite Geothite/core-modular.crystalpack Geothite/LICENSE Geothite/geothite.png
tar czf payload.tgz -C Geothite Geothite core-modular.crystalpack LICENSE geothite.png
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
install -m 755 "$tmp/Geothite" "$dir/"
cat > "$entry" <<END
[Desktop Entry]
Name=Northstar
Type=Application
Categories=Game;
Exec="$dir/Geothite"
Path=$dir
Icon=$dir/geothite.png
Terminal=false
END
cat > "$dir/uninstall.sh" <<'END'
#!/bin/sh
set -eu
cd "$(dirname "$0")"
rm -f -- ../applications/northstar.desktop Geothite geothite.png core-modular.crystalpack LICENSE uninstall.sh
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
