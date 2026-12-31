"""Verify the signing transaction with inert headers and a temporary Ed25519 key."""
import importlib.util
import json
from pathlib import Path
import struct
import sys
import tempfile
import unittest
from unittest.mock import patch

script = Path(__file__).resolve().with_name("northstar-updates.py")
spec = importlib.util.spec_from_file_location("northstar_updates", script)
updates = importlib.util.module_from_spec(spec)
with patch.object(sys, "path", [str(script.parent), *sys.path]):
    spec.loader.exec_module(updates)

VERSION = 1234567890
VIEWS = b"Northstar views: 2D + 3D\n"
MARKER = VIEWS + b"Northstar release: 1234567890\n"
OLD = b"Northstar release: 1234567889\n"


def linux(machine=62):
    header = struct.pack("<16sHHIQQQIHHHHHH", b"\x7fELF\2\1\1", 3, machine, 1,
                         120, 64, 0, 0, 64, 56, 1, 0, 0, 0)
    size = 120 + len(MARKER)
    return header + struct.pack("<IIQQQQQQ", 1, 5, 0, 0, 0, size, size, 4096) + MARKER


def mac(arm=MARKER, cpu=0x0100000C):
    return struct.pack("<IIIIIIII", 0xFEEDFACF, cpu, 0, 2, 0, 0, 0, 0) + arm


class SigningTests(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)
        self.source = self.root / "build"
        self.source.mkdir()
        mac_package = updates.INSTALLERS["macos"]
        (self.source / mac_package).write_bytes(mac_package.encode())
        self.destination = self.root / "updates"
        self.destination.mkdir()
        self.installers = self.root / "installers"
        self.installers.mkdir()
        sums = []
        for name in updates.INSTALLERS.values():
            package = self.installers / name
            package.write_bytes(name.encode())
            sums.append(f"{updates.sha256(package)}  {name}\n")
        (self.installers / "SHA256SUMS.txt").write_text("".join(sums))
        self.key = self.root / "key"
        self.public = self.root / "public"
        updates.openssl("genpkey", "-algorithm", "ED25519", "-out", self.key)
        updates.openssl("pkey", "-in", self.key, "-pubout", "-outform", "DER", "-out", self.public)
        windows = struct.pack("<60sI", b"MZ", 64) + b"PE\0\0\x64\x86" + MARKER
        for platform, client in (("linux", linux()), ("windows", windows), ("macos", mac())):
            names = updates.FILES[platform]
            for name in names:
                file = self.source / name
                file.parent.mkdir(exist_ok=True, parents=True)
                file.write_bytes(file.name.encode())
            (self.source / names[0]).write_bytes(client)
            (self.destination / (platform + ".signed")).write_bytes(b"previous")
        fixtures = patch.multiple(updates, PUBLIC=self.public.read_bytes()[-32:],
                                  RELEASE={"version": VERSION, "previousVersion": VERSION - 1,
                                           "views": ["2d", "3d"]},
                                  SAVE_COMPATIBLE_PACK=updates.sha256(self.source / updates.PACK))
        fixtures.start()
        self.addCleanup(fixtures.stop)

    def publish(self):
        updates.publish(self.source, self.destination, self.key, VERSION, self.installers)

    def test_linux_only_preserves_unrequested_platforms(self):
        installer = self.installers / updates.INSTALLERS["linux"]
        (self.installers / "SHA256SUMS.txt").write_text(f"{updates.sha256(installer)}  {installer.name}\n")
        for platform in ("windows", "macos"):
            (self.installers / updates.INSTALLERS[platform]).unlink()
            (self.source / updates.FILES[platform][0]).unlink()
        updates.publish(self.source, self.destination, self.key, VERSION, self.installers, platforms=["linux"])
        data = (self.destination / "linux.signed").read_bytes()
        self.assertEqual(updates.read_manifest(data, "linux")["installer"], updates.sha256(installer))
        with self.assertRaisesRegex(ValueError, "Malformed"):
            updates.read_manifest(data, "windows")
        for platform in ("windows", "macos"):
            self.assertEqual((self.destination / (platform + ".signed")).read_bytes(), b"previous")

    def test_corrupted_parent_cannot_supply_a_retained_installer(self):
        self.publish()
        data = bytearray((self.destination / "macos.signed").read_bytes())
        data[0] ^= 1
        with self.assertRaises(updates.subprocess.CalledProcessError):
            updates.read_manifest(data, "macos")

    def test_signatures_cover_same_version_and_verified_platform_files(self):
        self.publish()
        self.publish()  # Exercise verified reuse of content-addressed files.
        for platform, names in updates.FILES.items():
            signed = (self.destination / (platform + ".signed")).read_bytes()
            signature, body = self.root / "signature", self.root / "body"
            signature.write_bytes(signed[:64])
            body.write_bytes(signed[64:])
            updates.openssl("pkeyutl", "-verify", "-rawin", "-pubin", "-inkey", self.public,
                            "-keyform", "DER", "-sigfile", signature, "-in", body)
            hashes = [updates.sha256(self.source / name) for name in names]
            installer = updates.sha256(self.installers / updates.INSTALLERS[platform])
            self.assertEqual(json.loads(signed[64:]), dict(version=VERSION, platform=platform,
                                                         files=hashes, installer=installer,
                                                         views=["2d", "3d"],
                                                         rendererSha256=updates.PLAN['rendererSha256'],
                                                         hosted=updates.PLAN['hosted']))
            for digest in hashes:
                self.assertEqual(updates.sha256(self.destination / digest), digest)

    def assert_rejected(self, reason):
        before = {p.name: p.read_bytes() for p in self.destination.iterdir()}
        with self.assertRaisesRegex(ValueError, reason):
            self.publish()
        self.assertEqual(before, {p.name: p.read_bytes() for p in self.destination.iterdir()})

    def test_missing_mixed_or_stale_markers_are_rejected_before_signing(self):
        for platform, client in (
            ("linux", linux().replace(MARKER, MARKER.rstrip() + b"\0")),
            ("linux", linux() + OLD),
            ("windows", (self.source / "Northstar.exe").read_bytes().replace(MARKER, OLD)),
            ("macos", mac(arm=OLD)),
            ("macos", mac(arm=b"")),
        ):
            with self.subTest(platform=platform), patch.object(updates, "openssl", wraps=updates.openssl) as openssl:
                path = self.source / updates.FILES[platform][0]
                original = path.read_bytes()
                path.write_bytes(client)
                self.assert_rejected("NORTHSTAR_RELEASE")
                self.assertEqual([call.args[0] for call in openssl.call_args_list], ["pkey"])
                path.write_bytes(original)

    def test_mac_requires_thin_apple_silicon_executable(self):
        path = self.source / updates.FILES["macos"][0]
        for client in (mac(cpu=0x01000007), struct.pack(">II", 0xCAFEBABE, 2) + mac()):
            with self.subTest(header=client[:8]):
                path.write_bytes(client)
                self.assert_rejected("Apple Silicon")

    def test_2d_only_game_cannot_be_signed_as_a_dual_view_download(self):
        path = self.source / updates.FILES["macos"][0]
        path.write_bytes(mac(arm=MARKER.removeprefix(VIEWS)))
        self.assert_rejected("both views")

    def test_cannot_sign_a_dual_view_download_under_a_legacy_plan(self):
        del updates.RELEASE["views"]
        self.assert_rejected("desktop.views")

    def test_steam_deck_requires_native_x86_64_elf(self):
        for client in (linux(machine=183), linux()[:64] + MARKER,
                       (self.source / "Northstar.exe").read_bytes(), b"#!/bin/sh\n" + MARKER):
            (self.source / "Northstar").write_bytes(client)
            self.assert_rejected("Linux x86-64")

    def test_invalid_last_blob_keeps_previous_manifests(self):
        digest = updates.sha256(self.source / updates.FILES["macos"][-1])
        (self.destination / digest).write_bytes(b"bad blob")
        self.assert_rejected("blob failed verification")

    def test_changed_pack_keeps_previous_manifests(self):
        (self.source / updates.FILES["macos"][1]).write_bytes(b"different pack")
        self.assert_rejected("save identity")

    def test_changed_installer_keeps_previous_manifests(self):
        (self.installers / updates.INSTALLERS["linux"]).write_bytes(b"other build")
        self.assert_rejected("Installer checksum")

    def test_reused_or_unapproved_version_is_rejected(self):
        for version, previous in [(VERSION, VERSION), (VERSION + 1, VERSION - 1)]:
            with patch.dict(updates.RELEASE, version=version, previousVersion=previous):
                self.assert_rejected("advance the previous version")

    def test_final_signature_failure_preserves_previous_release(self):
        openssl = updates.openssl

        def fail_last(*args):
            if args[0] == "pkeyutl" and args[-1].name == "macos.signed":
                return b"short"
            return openssl(*args)

        with patch.object(updates, "openssl", fail_last):
            self.assert_rejected("Ed25519 signature")

    def test_last_manifest_rename_failure_rolls_back_all_platforms(self):
        replace = Path.replace

        def fail_last(path, destination):
            if destination == self.destination / "macos.signed":
                raise OSError("rename failed")
            return replace(path, destination)

        with patch.object(Path, "replace", fail_last), self.assertRaisesRegex(OSError, "rename failed"):
            self.publish()
        self.assertEqual({p.name: p.read_bytes() for p in self.destination.iterdir()},
                         {platform + ".signed": b"previous" for platform in updates.FILES})


if __name__ == "__main__":
    unittest.main()
