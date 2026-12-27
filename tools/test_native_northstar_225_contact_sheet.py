"""Pure gallery tests with synthetic PNGs; never renders/starts the game."""
import importlib.util
from pathlib import Path
import tempfile
import unittest

def module(name,path):
    spec=importlib.util.spec_from_file_location(name,Path(__file__).with_name(path))
    m=importlib.util.module_from_spec(spec);spec.loader.exec_module(m)
    return m

g=module("gallery","native-northstar-225-contact-sheet.py")
fixtures=module("capture_fixtures","test_native_northstar_225_review.py")

class GalleryTests(unittest.TestCase):
    def setUp(self):
        self.tmp=tempfile.TemporaryDirectory()
        self.review=Path(self.tmp.name)
        self.identity={"size":[4,4],"source":"0123456789abcdef"*2+"01234567"}
        self.roster=[{"name":"TESTMON"+str(i),"number":i,"id":f"MN_{i:03d}"} for i in range(1,5)]
    def tearDown(self):
        self.tmp.cleanup()
    def folder(self,entry):
        return self.review/f"{entry['number']:03d}-{entry['id']}-{entry['name'].lower()}"
    def native_pair(self,entry):
        folder=self.folder(entry);folder.mkdir()
        for fn in ("native-3d.png","native-2d.png"):
            (folder/fn).write_bytes(fixtures.tiny_png((4,4)))
        (folder/"native-3d.paired-state.txt").write_text(
            f'state_preserved=true\npresentation=battle|MnTest|modeled=["{entry["name"]}"]|source=[]|fallback=None\n')
        (folder/"native.log").write_text(
            "verified visible Bevy screenshot: C:/example/native-3d.png (4x4, 22 colors, luma range 240.1)\n"
            "verified visible Bevy screenshot: C:/example/native-2d.png (4x4, 4 colors, luma range 255.0)\n")
        native,files=g.capture.inspect_files(folder,entry["name"],(4,4))
        g.capture.write_json(folder/"receipt.json",{"species":entry,"identity":self.identity,"native":native,"files":files,"status":"success"})
    def test_authentication_and_no_substitution(self):
        self.native_pair(self.roster[0])
        self.native_pair(self.roster[1])
        # Alter a previously authenticated file; the card must show no images.
        (self.folder(self.roster[1])/"native-3d.png").write_bytes(b"tampered")
        bad=self.folder(self.roster[2]);bad.mkdir()
        g.capture.write_json(bad/"receipt.json",{"species":self.roster[2],"identity":self.identity,"status":"failed","reason":"timeout"})
        rows=g.gather(self.review,self.identity,self.roster)
        self.assertEqual([r["status"] for r in rows],["verified","invalid","failed","pending"])
        self.assertEqual(rows[0]["metrics"]["native-3d.png"],{"unique_colors":22,"luma_range":240.1})
        self.assertIn("identical",rows[0]["warnings"][0])
        self.assertNotIn("native-3d.png",rows[1]["links"])
        self.assertTrue(rows[2]["reason"]=="timeout")
        gallery=self.review/"qa-gallery";gallery.mkdir()
        g.render_html(gallery,[rows],[],self.identity,{"verified":1,"invalid":1,"failed":1,"pending":1})
        html=(gallery/"index.html").read_text(encoding="utf8")
        self.assertIn("Receipt verification is",html)
        self.assertEqual(html.count("<img"),2)
        self.assertIn("PENDING",html)
    def test_duplicate_frames_warn_across_ids(self):
        self.native_pair(self.roster[0]);self.native_pair(self.roster[1])
        rows=g.gather(self.review,self.identity,self.roster)
        self.assertTrue(all(any("Exact duplicate native-3d.png bytes" in w for w in row["warnings"]) for row in rows[:2]))
    def test_png_sheets_when_pillow_available(self):
        try:
            from PIL import Image
        except ImportError:
            self.skipTest("Pillow isn't installed")
        self.native_pair(self.roster[0])
        rows=g.gather(self.review,self.identity,self.roster)
        gallery=self.review/"qa-gallery";gallery.mkdir()
        sheets=g.render_pngs(self.review,gallery,[rows],self.identity)
        self.assertEqual(len(sheets),1)
        with Image.open(gallery/sheets[0]["file"]) as picture:
            self.assertEqual(picture.size,(sheets[0]["width"],sheets[0]["height"]))
        self.assertEqual(g.capture.digest(gallery/sheets[0]["file"]),sheets[0]["sha256"])
if __name__=="__main__":
    unittest.main()
