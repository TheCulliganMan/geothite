"""Focused checks for release caching and source isolation."""

import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import mac_layers
import mac_release
import native_release


class MacReleaseTests(unittest.TestCase):
    def test_base_never_contains_old_mac_downloads_or_pages(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "input").mkdir()
            (root / "Dockerfile").write_text(
                "FROM scratch\nCOPY --chown=65532:65532 input/ /srv/crystal/input/\n"
                "COPY --chown=65532:65532 web/ /srv/crystal/web/\nUSER nonroot:nonroot\nLABEL x=y\n"
            )
            files = [
                "index.html",
                "pokedex/one.html.gz",
                "downloads/Northstar-macOS.pkg",
                "downloads/SHA256SUMS.txt",
                "downloads/updates/macos.signed",
                "downloads/updates/blob",
            ]
            assets = dict.fromkeys(files, "old")
            assets["game.wasm"] = "fixed"

            def split():
                (root / "input/release.json").write_text(
                    json.dumps(dict(assets=assets, serverSha256="server"))
                )
                return mac_layers.split_site(root)

            tag, fixed, changing, _, overlay = split()
            self.assertEqual(set(files), changing)
            self.assertEqual({"game.wasm"}, set(fixed))
            self.assertTrue(overlay.startswith("FROM " + tag + "\n"))
            assets.update(dict.fromkeys(files, "new"))
            self.assertEqual(tag, split()[0])
            assets["game.wasm"] = "different"
            self.assertNotEqual(tag, split()[0])

    def test_dirty_source_or_changed_head_stops_release(self):
        for answers in (["other"], ["commit", " M crates/game.rs"]):
            with patch.object(native_release, "git", side_effect=answers):
                with self.assertRaises(ValueError):
                    mac_release.check_source("commit")

    def test_verified_preparation_skips_cargo(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            job = {"source_commit": "abc", "platform": "macos", "version": 2026123102}
            path = root / "macos"
            path.mkdir()
            (path / "receipt.json").write_text(json.dumps({"job": job}))
            with (
                patch.object(native_release, "OUTPUT", root),
                patch.object(native_release, "release_plan"),
                patch.object(native_release, "job_inputs", return_value=job),
                patch.object(mac_release, "check_source"),
                patch.object(native_release, "verify_output") as verify,
                patch.object(mac_release, "run") as run,
            ):
                self.assertEqual(job, mac_release.prepare({}, {}, root))
                verify.assert_called_once_with(path, job, pkg_only=True)
                run.assert_not_called()


if __name__ == "__main__":
    unittest.main()
