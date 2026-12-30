"""Make an update for installed Macs whose signed file limit predates 3D."""
import json
import os
from pathlib import Path
import shutil
import sys
from tempfile import TemporaryDirectory

from desktop import run, sha256


def package(directory, version):
    assert version.isdigit() and len(version) == 10
    original = directory / "Northstar.app"
    installer = directory / "Northstar-macOS.pkg"
    hashes = {path.relative_to(original).as_posix(): sha256(path)
              for path in original.rglob("*") if path.is_file()}
    pins = {"packageHash": sha256(installer), "packageSize": installer.stat().st_size,
            "releaseNumber": version, "appHashes": hashes}
    app = directory / "update/Northstar.app"
    shutil.copytree(original, app, ignore=shutil.ignore_patterns("Northstar", "_CodeSignature"))
    executable = app / "Contents/MacOS/Northstar"
    with TemporaryDirectory() as tmp:
        work = Path(tmp)
        source = work / "main.swift"
        template = Path(__file__).with_name("northstar-mac-update.swift").read_text()
        # Swift dictionaries use brackets. The other pins are scalar literals.
        literals = {key: json.dumps(value) for key, value in pins.items()}
        literals["appHashes"] = "[" + literals["appHashes"][1:-1] + "]"
        source.write_text("".join(f"let {key} = {value}\n"
                                  for key, value in literals.items()) + template)
        slices = []
        for arch in ("arm64", "x86_64"):
            slices.append(work / arch)
            run("xcrun", "swiftc", "-O", "-target", arch + "-apple-macosx12.0",
                source, "-o", slices[-1])
        run("lipo", "-create", *slices, "-output", executable)
        executable.chmod(0o755)
        run("codesign", "--force", "--sign", "-", app)
        run("codesign", "--verify", "--strict", app)
        env = dict(os.environ, HOME=str(work), NORTHSTAR_OFFLINE_INSTALLER=str(installer))
        run(executable, "--check-installation", env=env)
        del env["NORTHSTAR_OFFLINE_INSTALLER"]
        run(executable, "--check-installation", env=env)
    (directory / "update/pins.json").write_text(json.dumps(pins, indent=2))


if __name__ == "__main__":
    package(Path(sys.argv[1]).resolve(), sys.argv[2])
