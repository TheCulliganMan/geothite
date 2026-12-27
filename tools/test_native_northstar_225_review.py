"""Pure tooling tests; never starts a native executable/render or game."""
import importlib.util
from pathlib import Path
import struct
import tempfile
import unittest
import zlib

spec = importlib.util.spec_from_file_location("native_review", Path(__file__).with_name("native-northstar-225-review.py"))
review = importlib.util.module_from_spec(spec)
spec.loader.exec_module(review)

def tiny_png(size):
    def chunk(kind, data):
        return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))
    w, h = size
    return (b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 2, 0, 0, 0))
            + chunk(b"IDAT", zlib.compress((b"\x00" + b"\xff\x00\x00" * w) * h)) + chunk(b"IEND", b""))

class ReviewTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.folder = Path(self.temp.name)
        self.entry = {"name": "PINIT", "id": "MN_001", "number": 1}
        self.identity = {"source": "a" * 40, "pack_sha256": "b" * 64}
        self.size = (4, 4)
        for name in ("native-3d.png", "native-2d.png"):
            (self.folder / name).write_bytes(tiny_png(self.size))
        (self.folder / "native.log").write_text(
            "verified visible Bevy screenshot: native-3d.png\nverified visible Bevy screenshot: native-2d.png\n")
        self.proof = self.folder / "native-3d.paired-state.txt"
        self.proof.write_text('state_preserved=true\npresentation=battle|MnDevilsKettle|modeled=["PINIT","NIBBIN"]|source=[]|fallback=None\n')
    def tearDown(self):
        self.temp.cleanup()
    def receipt(self):
        proof, hashes = review.inspect_files(self.folder, "PINIT", self.size)
        review.write_json(self.folder / "receipt.json", {"status": "success", "identity": self.identity,
                          "species": self.entry, "native": proof, "files": hashes})
    def test_exact_native_identity_and_hash_resume(self):
        self.receipt()
        self.assertTrue(review.valid_resume(self.folder, self.entry, self.identity, self.size))
        self.assertFalse(review.valid_resume(self.folder, self.entry, {"source": "changed"}, self.size))
        other = {"name": "OTHER", "id": "MN_001", "number": 1}
        self.assertFalse(review.valid_resume(self.folder, other, self.identity, self.size))
        with (self.folder / "native.log").open("a") as f:
            f.write("new bytes")
        self.assertFalse(review.valid_resume(self.folder, self.entry, self.identity, self.size))
    def test_no_source_fallback_or_wrong_requested_species(self):
        for modeled, source in [('"NIBBIN"', ''), ('"PINIT"', '"NIBBIN"')]:
            self.proof.write_text(f'state_preserved=true\npresentation=battle|MnX|modeled=[{modeled}]|source=[{source}]|fallback=None\n')
            with self.assertRaises(ValueError):
                review.inspect_files(self.folder, "PINIT", self.size)
    def test_bad_png_and_no_native_visibility_receipt(self):
        self.receipt()
        with (self.folder / "native-3d.png").open("ab") as f:
            f.write(b"x")
        self.assertFalse(review.valid_resume(self.folder, self.entry, self.identity, self.size))
        (self.folder / "native-3d.png").write_bytes(tiny_png(self.size))
        (self.folder / "native.log").write_text("the process exited 0")
        with self.assertRaises(ValueError):
            review.inspect_files(self.folder, "PINIT", self.size)
    def test_roster_requires_exact_complete_authoritative_pack(self):
        records = [{"name": f"Mon{i}", "id": f"MN_{i}", "number": i} for i in range(1, 226)]
        provenance = {"species": 225, "pack_sha256": "a" * 64}
        self.assertEqual(len(review.roster(records, provenance, "a" * 64)), 225)
        with self.assertRaises(ValueError):
            review.roster(records, provenance, "c" * 64)
        records[0]["id"] = records[1]["id"]
        with self.assertRaises(ValueError):
            review.roster(records, provenance, "a" * 64)
    def test_environment_disallows_stale_controls(self):
        import os
        old = os.environ.get("CRYSTAL_RENDER_TEST_CAPTURE_SOURCE_FALLBACK")
        os.environ["CRYSTAL_RENDER_TEST_CAPTURE_SOURCE_FALLBACK"] = "1"
        try:
            env = review.env_for_review(120)
            self.assertNotIn("CRYSTAL_RENDER_TEST_CAPTURE_SOURCE_FALLBACK", env)
            self.assertEqual(env["CRYSTAL_RENDER_TEST_SECOND_VIEW"], "toggle")
        finally:
            if old is None: os.environ.pop("CRYSTAL_RENDER_TEST_CAPTURE_SOURCE_FALLBACK")
            else: os.environ["CRYSTAL_RENDER_TEST_CAPTURE_SOURCE_FALLBACK"] = old

if __name__ == "__main__":
    unittest.main()
