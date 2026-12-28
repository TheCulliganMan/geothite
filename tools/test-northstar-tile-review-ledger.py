"""Review-ledger contract test. Synthetic metadata proves accounting only, never game art."""
import importlib.util
import json
from pathlib import Path
import tempfile
import unittest

spec=importlib.util.spec_from_file_location("ledger",Path(__file__).with_name("northstar-tile-review-ledger.py"))
ledger=importlib.util.module_from_spec(spec)
spec.loader.exec_module(ledger)

class CompleteLedger(unittest.TestCase):
    def inventory(self):
        use={"guide_static":1,"all_runtime_static":1,"script_change_refs":0,"map_border_refs":1}
        glyph={"id":0,"source_index":0,"palette_byte":0,"raw_rgba_sha256":"raw","raw_distinct_colors":2,
            "raw_fully_transparent":False,"usage":{k:v*16 for k,v in use.items()},
            "day_rgba_sha256":"d","night_rgba_sha256":"n","day_animated":False,"night_animated":False}
        bank={"logical_glyphs":[glyph],
              "physical_glyphs":[{"index":0,"raw_rgba_sha256":"raw","logical_ids":[0],"raw_fully_transparent":False},
                  {"index":1,"raw_rgba_sha256":"unused","logical_ids":[],"raw_fully_transparent":True}],
              "metatiles":[{"id":0,"glyphs":[0]*16,"usage":use}],"collision":{"0":["FLOOR"]*4}}
        return {"schema":1,"source":"f"*40,"pack_sha256":"a"*64,"summary":{"guide_views":2},
            "guide_map_views":{"One":"one","Two":"two"},
            "banks":{"first":bank,"second":bank},
            "maps":{"One":{"guide_view":"one","bank":"first","width":1,"height":1,"blocks":[0],
                            "scripted_blocks":[],"border_block":0,"environment":"TOWN"},
                    "Two":{"guide_view":"two","bank":"second","width":1,"height":1,"blocks":[0],
                            "scripted_blocks":[],"border_block":0,"environment":"ROUTE"}}}
    def test_inventory_review_forces_all_scopes_and_detects_cross_bank_repetition(self):
        inv=self.inventory()
        with tempfile.TemporaryDirectory() as t:
            out=Path(t)
            rows=ledger.run(inv,out,{}, {})
            self.assertEqual(len(rows),10)
            self.assertTrue(all(r["status"]=="pending" for r in rows))
            s=json.loads((out/"tile-review-summary.json").read_text())
            self.assertFalse(s["art_review_complete"])
            self.assertEqual(s["repeated_cross_bank_base_families"],1)
            self.assertEqual(s["kind_counts"]["physical_glyph"]["rows"],4)
            self.assertEqual(s["kind_counts"]["map_metatile"]["rows"],2)
            motif=json.loads((out/"tile-variety-analysis.json").read_text())
            self.assertEqual(motif["shared_visual_families"][0]["uses"],32)
            self.assertEqual(motif["shared_visual_families"][0]["guide_views"],["one","two"])
    def test_map_evidence_changes_invalidate_only_corresponding_map_rows(self):
        inv=self.inventory()
        with tempfile.TemporaryDirectory() as t:
            out=Path(t)
            old=ledger.run(inv,out,{},{"one":{"day":"old","night":"one"},"two":{"day":"two","night":"two"}})
            old_map=next(r for r in old if r["map"]=="One")
            key=(old_map["bank"],old_map["kind"],old_map["id"],old_map["map"])
            decision={**old_map,"status":"upgraded","evidence":"unit fixture only"}
            newer=ledger.run(inv,out,{key:decision},{"one":{"day":"new","night":"one"},"two":{"day":"two","night":"two"}})
            new_map=next(r for r in newer if r["map"]=="One")
            self.assertEqual(new_map["status"],"pending")
            self.assertNotEqual(new_map["fingerprint"],old_map["fingerprint"])
            summary=json.loads((out/"tile-review-summary.json").read_text())
            self.assertEqual(len(summary["stale_review_decisions"]),1)

if __name__=="__main__":
    unittest.main()
