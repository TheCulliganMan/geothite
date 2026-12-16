"""Filesystem contracts that protect installed apps and exclude source artifacts."""
import hashlib
import importlib.util
import os
from pathlib import Path
import plistlib
import subprocess
import sys
import tarfile
import tempfile
import unittest
from unittest.mock import patch

spec = importlib.util.spec_from_file_location("desktop", Path(__file__).with_name("desktop.py"))
desktop = importlib.util.module_from_spec(spec)
spec.loader.exec_module(desktop)


class DesktopPackagingTests(unittest.TestCase):
    def staged_linux(self, root):
        fixtures = root / "fixture"
        rigs = fixtures / "models/people/kenney"
        rigs.mkdir(parents=True)
        for name in ["human-male", "human-female"]:
            (rigs / f"{name}.glb").write_bytes(b"runtime art")
        (fixtures / "game.crystalpack").write_bytes(b"fixture pack")
        # Never run the game. This executable only accepts the non-GUI check.
        binary = fixtures / "crystal-bevy"
        binary.write_bytes(b"""#!/bin/sh
set -eu
test "$#" = 1 && test "$1" = --check-installation
test -z "${CRYSTAL_OPEN_MODEL_ROOT+x}"
test "$HOME" = "$PWD"
test "$XDG_DATA_HOME" = "$HOME/data"
test "$(cat "$(dirname "$0")/core-modular.crystalpack")" = 'fixture pack'
test -f "$(dirname "$0")/assets/open-models/people/kenney/human-male.glb"
""")
        return desktop.stage_linux(root, fixtures, fixtures / "game.crystalpack", fixtures / "models")[0]

    def test_linux_archive_is_reproducible_and_checks_extracted_client(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            staged = self.staged_linux(root)
            with patch.object(desktop, "check_installation") as check:
                archive = desktop.package_linux(staged, "1.2.3", root)
                executable = check.call_args.args[0]
                self.assertNotEqual(executable, staged / "Geothite")
                self.assertEqual(executable.parts[-2:], ("Geothite", "Geothite"))
                self.assertFalse(executable.exists())
                original = archive.read_bytes()
                os.utime(staged / "LICENSE", (10, 10))
                os.utime(staged, (99, 99))
                self.assertEqual(desktop.package_linux(staged, "1.2.3", root).read_bytes(), original)
            with tarfile.open(archive) as stream:
                for name in ["Geothite/Geothite", "Geothite/install-menu.sh"]:
                    self.assertEqual(stream.getmember(name).mode, 0o755)
                self.assertEqual(stream.extractfile("Geothite/core-modular.crystalpack").read(), b"fixture pack")
                self.assertIn("Geothite/assets/open-models/people/kenney/human-female.glb", stream.getnames())
                self.assertIn("Geothite/geothite.png", stream.getnames())
                self.assertIn("Geothite/LICENSE", stream.getnames())
                guide = stream.extractfile("Geothite/README.txt").read()
                for text in [b"./Geothite", b"install-menu.sh", b"Updating", b"geothite/saves"]:
                    self.assertIn(text, guide)
                self.assertTrue(all(not m.uid and not m.gid and not m.mtime for m in stream))
            output = root / "published"
            output.mkdir()
            published = desktop.publish_package(staged, archive, output)
            checksum = published.with_name(archive.name + ".sha256")
            self.assertEqual(checksum.read_bytes(),
                             f"{hashlib.sha256(original).hexdigest()}  {archive.name}\n".encode())
            self.assertEqual(published.read_bytes(), original)

    def test_linux_validation_rejects_corruption_before_running_anything(self):
        with tempfile.TemporaryDirectory() as temporary, patch.object(desktop, "check_installation") as check:
            root = Path(temporary)
            staged = self.staged_linux(root)
            archive = desktop.package_linux(staged, "1.2.3", root)
            check.reset_mock()
            (staged / "core-modular.crystalpack").write_bytes(b"altered pack")
            with self.assertRaisesRegex(RuntimeError, "differs"):
                desktop.verify_linux_archive(archive, staged)
            (staged / "core-modular.crystalpack").write_bytes(b"fixture pack")
            archive.write_bytes(archive.read_bytes()[:-4])
            with self.assertRaises(EOFError):
                desktop.verify_linux_archive(archive, staged)
            with tarfile.open(archive, "w:gz") as stream:
                stream.add(staged, arcname="Geothite", filter=desktop.linux_metadata)
                stream.addfile(tarfile.TarInfo("../outside"))
            with self.assertRaisesRegex(RuntimeError, "Unexpected"):
                desktop.verify_linux_archive(archive, staged)
            self.assertFalse((root / "outside").exists())
            check.assert_not_called()

    def test_failed_publication_keeps_existing_app_archive_and_checksum(self):
        for failure in ["hash", "rename", "interrupt"]:
            with self.subTest(failure=failure), tempfile.TemporaryDirectory() as temporary:
                root = Path(temporary)
                scratch = root / ".stage"
                staged = scratch / "Geothite"
                staged.mkdir(parents=True)
                archive = scratch / "game.tar.gz"
                archive.write_bytes(b"new build")
                old = root / staged.name
                old.mkdir()
                (old / "Geothite").write_bytes(b"old binary")
                (root / archive.name).write_bytes(b"old build")
                checksum = root / "game.tar.gz.sha256"
                checksum.write_bytes(b"old checksum")
                replace = Path.replace

                def fail_on_checksum(source, target):
                    if target == checksum:
                        self.assertFalse(checksum.exists())
                        self.assertEqual((root / archive.name).read_bytes(), b"new build")
                        if failure == "interrupt":
                            replace(source, target)
                            raise KeyboardInterrupt
                        raise OSError("publication interrupted")
                    return replace(source, target)

                injected = (patch.object(desktop, "sha256", side_effect=OSError("cannot read archive"))
                            if failure == "hash" else patch.object(Path, "replace", fail_on_checksum))
                with injected, self.assertRaises(KeyboardInterrupt if failure == "interrupt" else OSError):
                    desktop.publish_package(staged, archive, root)
                self.assertEqual((old / "Geothite").read_bytes(), b"old binary")
                self.assertEqual((root / archive.name).read_bytes(), b"old build")
                self.assertEqual(checksum.read_bytes(), b"old checksum")

    @unittest.skipUnless(sys.platform.startswith("linux"), "needs a Linux shell and native file permissions")
    def test_extracted_payload_checks_and_installs_menu_in_isolated_xdg_home(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            home = root / "user"
            data = home / "custom data"
            home.mkdir()
            staged = self.staged_linux(root)
            with patch.dict(os.environ, HOME=str(home), XDG_DATA_HOME=str(data),
                            CRYSTAL_OPEN_MODEL_ROOT="/must-not-be-used"):
                archive = desktop.package_linux(staged, "1.2.3", root)
                self.assertFalse(data.exists())
                folder = root / '100% Games $1 "collection"'
                folder.mkdir()
                subprocess.run(["tar", "-xzf", archive, "-C", folder], check=True)
                published = root / "published"
                published.mkdir()
                desktop.publish_package(staged, archive, published)
                subprocess.run(["sha256sum", "--check", archive.name + ".sha256"], check=True, cwd=published)
                app = folder / "Geothite"
                subprocess.run(["sh", app / "install-menu.sh"], check=True, cwd=home)
                shortcut = data / "applications/geothite.desktop"
                entry = shortcut.read_text()
                self.assertIn(r'100%% Games \\$1 \\"collection\\"/Geothite/Geothite"', entry)
                self.assertIn(f"Icon={app / 'geothite.png'}", entry)
                self.assertEqual(list(shortcut.parent.iterdir()), [shortcut])
                self.assertFalse((data / "geothite/saves").exists())

    def test_linux_launch_uses_installed_path_and_separate_log(self):
        with tempfile.TemporaryDirectory() as temporary:
            home = Path(temporary)
            app = home / ".local/opt/geothite"
            app.mkdir(parents=True)
            (app / "Geothite").write_bytes(b"fixture")
            with patch.object(Path, "home", return_value=home), patch.dict(os.environ, XDG_STATE_HOME=""), \
                    patch.object(desktop.subprocess, "Popen") as start:
                desktop.launch("linux")
            self.assertEqual(start.call_args.args[0], [str(app / "Geothite")])
            self.assertEqual(start.call_args.kwargs["cwd"], app)
            self.assertTrue((home / ".local/state/geothite/game.log").is_file())

    def test_menu_failure_restores_install_and_portable_backups_stay_private(self):
        with tempfile.TemporaryDirectory() as temporary:
            home = Path(temporary)
            old = home / "install/geothite"
            (old / "saves").mkdir(parents=True)
            slot = old / "saves/original.crystalsave"
            slot.write_bytes(b"legacy fixture")
            new = home / "stage"
            new.mkdir()
            (new / "Geothite").write_bytes(b"new fixture")
            distribution = home / "Geothite"
            distribution.mkdir()
            (distribution / "Geothite").write_bytes(b"previous fixture")

            def fail():
                raise OSError("cannot create menu")

            with patch.dict(os.environ, XDG_DATA_HOME=str(home / "data")):
                with self.assertRaisesRegex(OSError, "cannot create menu"):
                    desktop.install_desktop(new, distribution, old, fail)
                self.assertEqual(slot.read_bytes(), b"legacy fixture")
                self.assertEqual((distribution / "Geothite").read_bytes(), b"previous fixture")
                self.assertEqual((new / "Geothite").read_bytes(), b"new fixture")
                desktop.install_desktop(new, distribution, old)
                self.assertEqual((distribution / "Geothite").read_bytes(), b"new fixture")
                self.assertFalse(new.exists())
                self.assertFalse((old / "saves").exists())
                backup = next((home / "data/geothite").glob("portable-backup-*/saves/original.crystalsave"))
                self.assertEqual(backup.read_bytes(), b"legacy fixture")

    def test_mac_image_is_verified_after_signing_and_stapling(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            app = root / "Geothite.app"
            app.mkdir()
            with patch.object(Path, "symlink_to"), patch.object(desktop, "run") as run:
                pending = desktop.package_macos(app, "1.2.3", "fixture identity", "fixture profile", root)
            self.assertTrue(app.is_dir())
            self.assertFalse((root / "image/Geothite.app").exists())
            self.assertEqual(pending.parent, root)
            self.assertIn("Application Support/Geothite/saves", (root / "image/README.txt").read_text())
            self.assertEqual([call.args[:2] for call in run.call_args_list], [
                ("codesign", "--verify"), ("hdiutil", "create"), ("codesign", "--sign"),
                ("xcrun", "notarytool"), ("xcrun", "stapler"), ("xcrun", "stapler"),
                ("hdiutil", "verify"),
            ])

    def test_artwork_copy_excludes_sources_and_rejects_missing_lfs(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            art = root / "input"
            rigs = art / "people/kenney"
            rigs.mkdir(parents=True)
            for name in ["human-male", "human-female"]:
                (rigs / f"{name}.glb").write_bytes(b"glTF runtime fixture")
            (art / "private.blend").write_bytes(b"source fixture")
            (art / "scratch.crystalpack").write_bytes(b"pack fixture")
            desktop.copy_artwork(art, root / "output")
            self.assertTrue((root / "output/people/kenney/human-male.glb").is_file())
            self.assertFalse((root / "output/private.blend").exists())
            self.assertFalse((root / "output/scratch.crystalpack").exists())
            (rigs / "human-male.glb").write_text("version https://git-lfs.github.com/spec/v1\n")
            with self.assertRaisesRegex(RuntimeError, "Git LFS pointer"):
                desktop.copy_artwork(art, root / "invalid")

    def test_failed_update_preserves_previous_install(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            source, destination = root / "source", root / "Geothite.app"
            distribution = root / "distribution"
            source.mkdir()
            destination.mkdir()
            (destination / "old").write_text("last working app")
            with patch.object(desktop.shutil, "copytree", side_effect=OSError("disk full")):
                with self.assertRaises(OSError):
                    desktop.install_desktop(source, distribution, destination)
            self.assertEqual((destination / "old").read_text(), "last working app")
            self.assertFalse(distribution.exists())
            (source / "new").write_text("next app")
            desktop.install_desktop(source, distribution, destination)
            self.assertEqual((destination / "new").read_text(), "next app")
            self.assertEqual((distribution / "new").read_text(), "next app")
            self.assertFalse((destination / "old").exists())
            self.assertEqual(sorted(path.name for path in root.iterdir()), ["Geothite.app", "distribution"])

    def test_mac_metadata_identifies_a_gui_app(self):
        metadata = plistlib.loads(plistlib.dumps(desktop.plist("0.1.0")))
        self.assertEqual(metadata["CFBundlePackageType"], "APPL")
        self.assertEqual(metadata["CFBundleExecutable"], "Geothite")
        self.assertNotIn("LSUIElement", metadata)
        self.assertNotIn("LSBackgroundOnly", metadata)


if __name__ == "__main__":
    unittest.main()
