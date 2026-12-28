import importlib.util
import json
from pathlib import Path
import tempfile
import unittest
from PIL import Image

SPEC=importlib.util.spec_from_file_location("native_3d_guide",Path(__file__).with_name("native-3d-guide.py"))
MODULE=importlib.util.module_from_spec(SPEC); SPEC.loader.exec_module(MODULE)


def manifest():
    capture={"source":"commit","packSha256":"pack","catalogSha256":"catalog","contentSha256":"data",
             "hostedVersion":1,"tilePixels":16,"terrainDates":{"green":{"year":2026,"month":7,"day":1}},
             "hours":{"day":12,"night":22}}
    view={"id":"two-parts","width":3,"height":2,"day":{"file":"classic.png"}, "night":{"file":"classic-night.png"},
          "sections":[{"map":"A","x":0,"y":0,"width":2,"height":1},{"map":"B","x":2,"y":1,"width":1,"height":1}]}
    return {"capture":capture,"maps":[view]}


class OverheadContract(unittest.TestCase):
    def test_native_receipt_rejects_wrong_bound_hash_clock_and_projection(self):
        with tempfile.TemporaryDirectory() as d:
            root=Path(d); m=manifest()
            job=MODULE.jobs(m,m["maps"])[("A","green",12)]
            path=root/"A.png"; receipt=root/"A.guide.json"; binding={"source":"c"}
            art=Image.new("RGB",(32,16),"red");art.putpixel((0,0),(0,255,0));art.save(path)
            good={**job,"sourceGrid":[4,2],"origin":[0,0],"projection":"native-orthographic-north-up",
                  "binding":binding,"imageSha256":MODULE.sha(path)}
            MODULE.write_json(receipt,good)
            MODULE.validate(path,receipt,job,binding)
            for bad in ({"hour":22},{"origin":[1,0]},{"projection":"perspective"},{"binding":{"source":"old"}},{"pixels":[31,16]}):
                MODULE.write_json(receipt,{**good,**bad})
                with self.assertRaises(AssertionError):MODULE.validate(path,receipt,job,binding)

    def test_composite_uses_exact_offsets_and_transparent_non_map_margin(self):
        with tempfile.TemporaryDirectory() as d:
            root=Path(d);m=manifest();records={};binding={"executableSha256":"exe","source":"commit","packSha256":"pack"}
            for key,job in MODULE.jobs(m,m["maps"]).items():
                path=root/f'{job["map"]}-{job["hour"]}.png'
                art=Image.new("RGB",tuple(job["pixels"]), "red" if job["map"]=="A" else "green")
                art.putpixel((1,1),(0,0,255));art.save(path)
                records[key]=(path,{**job,"imageSha256":MODULE.sha(path),"origin":[0,0],
                                    "sourceGrid":[v*2 for v in job["coreSize"]],
                                    "projection":"native-orthographic-north-up","binding":binding})
            result=MODULE.assemble(m,m["maps"],records,root,binding)
            row=result["maps"]["two-parts"]["day"]
            self.assertEqual((row["width"],row["height"]),(48,32))
            with Image.open(root/row["file"]) as art:
                self.assertEqual(art.getpixel((0,0)),(255,0,0,255))
                self.assertEqual(art.getpixel((34,17)),(0,128,0,255))
                self.assertEqual(art.getpixel((2,20)),(0,0,0,0))
            first=next(iter(records)); image,proof=records[first]
            records[first]=(image,{**proof,"hour":7})
            with self.assertRaises(AssertionError):
                MODULE.assemble(m,m["maps"],records,root,binding)
            records[first]=(image,proof)
            m["maps"][0]["sections"][1].update(x=1,y=0)
            with self.assertRaises(AssertionError):
                MODULE.jobs(m,m["maps"])
            m=manifest(); del m["maps"][0]["night"]
            with self.assertRaises(AssertionError):
                MODULE.jobs(m,m["maps"])


if __name__=="__main__":unittest.main()
