"""Isolated browser packaging cases. No Cargo, game packs or network required."""

from pathlib import Path
import tarfile
import tempfile
import unittest
from unittest.mock import patch

import web_build


class WebBuildTests(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)
        self.artifact = self.root / "artifact"
        self.artifact.mkdir()
        self.metadata = {
            "source.json": {"source_commit": "a" * 40, "source_tree": "b" * 40},
            "identity.json": {"edition": "test", "raw": "c" * 64,
                              "hosted": "d" * 64, "content": "e" * 64},
        }
        self.modules = ["crystal-bevy.wasm", "crystal_audio.wasm"]
        for name in self.modules:
            (self.artifact / name).write_bytes(name.encode())
        web_build.write_receipt(self.artifact, self.modules, self.metadata)

    def test_rejects_changed_source_or_pack_even_with_valid_checksums(self):
        for name, field in [("source.json", "source_tree"), ("identity.json", "hosted")]:
            with self.subTest(field=field):
                changed = {**self.metadata, name: {**self.metadata[name], field: "different"}}
                with self.assertRaisesRegex(ValueError, "differs"):
                    web_build.require_receipt(self.artifact, self.modules, changed)

    def test_rejects_corrupt_or_missing_module(self):
        renderer = self.artifact / self.modules[0]
        renderer.write_bytes(b"changed")
        with self.assertRaisesRegex(ValueError, "Checksum mismatch"):
            web_build.require_receipt(self.artifact, self.modules, self.metadata)
        renderer.unlink()
        with self.assertRaisesRegex(ValueError, "Missing"):
            web_build.require_receipt(self.artifact, self.modules, self.metadata)

    def test_repack_selects_one_pair_and_reuses_only_an_intact_product(self):
        def bindings(parts, source, output):
            self.assertEqual(parts, ["renderer"])
            names = ["crystal-bevy.js", "crystal-bevy_bg.wasm"]
            (output / names[0]).write_bytes(b"glue")
            (output / names[1]).write_bytes((source / self.modules[0]).read_bytes())
            return names

        dist = self.root / "dist"
        argv = ["web_build.py", "package", "renderer", "--from-artifact", str(self.artifact)]
        with patch("sys.argv", argv), patch.object(web_build, "DIST", dist), \
                patch.object(web_build, "release_inputs", return_value=self.metadata), \
                patch.object(web_build, "compile_wasm", side_effect=AssertionError("unexpected build")), \
                patch.object(web_build, "generate_bindings", side_effect=bindings) as generate:
            web_build.main()
            web_build.main()
            generate.assert_called_once()
            archive, = dist.rglob("browser.tgz")
            with tarfile.open(archive) as bundle:
                self.assertEqual(bundle.getnames(), ["wasm2d/crystal-bevy.js", "wasm2d/crystal-bevy_bg.wasm"])
            archive.write_bytes(b"incomplete")
            with self.assertRaisesRegex(ValueError, "Checksum mismatch"):
                web_build.main()

    def test_scene_artifact_keeps_both_backends_and_workers_together(self):
        raw = [web_build.MODULES[part][0] for part in web_build.SCENE] + list(web_build.MODELS)
        for name in raw:
            (self.artifact / name).write_bytes(name.encode())
        web_build.write_receipt(self.artifact, raw, self.metadata)

        def bindings(parts, source, output):
            names = []
            for part in parts:
                wasm, stem = web_build.MODULES[part]
                (output / (stem + ".js")).write_bytes(b"glue")
                (output / (stem + "_bg.wasm")).write_bytes((source / wasm).read_bytes())
                names.extend([stem + ".js", stem + "_bg.wasm"])
            return names

        dist = self.root / "dist"
        argv = ["web_build.py", "package", "voxel", "--from-artifact", str(self.artifact)]
        with patch("sys.argv", argv), patch.object(web_build, "DIST", dist), \
                patch.object(web_build, "release_inputs", return_value=self.metadata), \
                patch.object(web_build, "compile_wasm", side_effect=AssertionError("unexpected build")), \
                patch.object(web_build, "generate_bindings", side_effect=bindings):
            web_build.main()
            archive, = dist.rglob("browser.tgz")
            with tarfile.open(archive) as bundle:
                self.assertEqual(len(bundle.getnames()), 10)
                for name in web_build.MODELS:
                    self.assertEqual(bundle.extractfile("wasm3d/" + name).read(), name.encode())
                for part in web_build.SCENE:
                    wasm, stem = web_build.MODULES[part]
                    self.assertEqual(bundle.extractfile("wasm3d/" + stem + "_bg.wasm").read(), wasm.encode())
            (self.artifact / "open-people.json").unlink()
            with self.assertRaisesRegex(ValueError, "Missing"):
                web_build.main()


if __name__ == "__main__":
    unittest.main()
