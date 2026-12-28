import importlib.util
import json
from pathlib import Path
import tempfile
import unittest
from unittest import mock
import subprocess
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


def fake_native(expected,*,bad=None,fail=False,different_batch=False,calls=None):
    """Only synthetic protocol fixtures; never a renderer or GPU."""
    by_key={(job["map"],MODULE.date_arg(job),job["hour"]):job for job in expected.values()}
    def run(cmd,**kwargs):
        if calls is not None: calls.append(cmd)
        get=lambda k:cmd[cmd.index(k)+1]
        batch="--maps" in cmd
        maps=get("--maps").split(",") if batch else [get("--map")]
        for name in maps:
            job=by_key[name,get("--date"),int(get("--hour"))]
            path=Path(get("--output-dir"))/(name+".png") if batch else Path(get("--screenshot"))
            rgb=(50+len(name),60+job["hour"],90 if not (batch and different_batch) else 180)
            art=Image.new("RGB",tuple(job["pixels"]),rgb);art.putpixel((0,0),(0,255,0));art.save(path)
            proof={**job,"origin":[0,0],"sourceGrid":[v*2 for v in job["coreSize"]],"projection":"native-orthographic-north-up"}
            if name==bad: proof["hour"]=7
            MODULE.write_json(path.with_suffix(".guide.json"),proof)
        if fail:raise subprocess.CalledProcessError(1,cmd)
        return subprocess.CompletedProcess(cmd,0)
    return run


class ResumableCapture(unittest.TestCase):
    def test_atomic_single_rejects_wrong_or_changed_source_without_overwriting_verified_pair(self):
        with tempfile.TemporaryDirectory() as d:
            cache=Path(d);m=manifest();expected=MODULE.jobs(m,m["maps"]);key=next(iter(expected));job=expected[key]
            image=MODULE.job_path(cache,key);receipt=image.with_suffix(".guide.json")
            binding={"source":"c","packSha256":"p","executableSha256":"e"}
            with mock.patch.object(MODULE.subprocess,"run",side_effect=fake_native(expected)):
                proof=MODULE.native_capture("exe","pack",image,receipt,job,binding)
            original=image.read_bytes();original_receipt=receipt.read_bytes()
            self.assertEqual(proof["captureRunner"],"native-single")
            with mock.patch.object(MODULE.subprocess,"run",side_effect=fake_native(expected,bad=key[0])):
                with self.assertRaises(AssertionError):MODULE.native_capture("exe","pack",image,receipt,job,binding)
            guard=mock.Mock(side_effect=[None,AssertionError("changed executable")])
            with mock.patch.object(MODULE.subprocess,"run",side_effect=fake_native(expected)):
                with self.assertRaises(AssertionError):MODULE.native_capture("exe","pack",image,receipt,job,binding,immutable_inputs=guard)
            self.assertEqual(image.read_bytes(),original);self.assertEqual(receipt.read_bytes(),original_receipt)
            self.assertFalse(list(cache.glob(".capture-*")))

    def test_partial_batch_retains_only_authenticated_completed_source_and_needs_parity_to_reuse(self):
        with tempfile.TemporaryDirectory() as d:
            cache=Path(d);m=manifest();expected=MODULE.jobs(m,m["maps"]);keys=list(next(MODULE.capture_chunks(expected,2)))
            targets={k:MODULE.job_path(cache,k) for k in keys};binding={"source":"c","packSha256":"p","executableSha256":"e"}
            with mock.patch.object(MODULE.subprocess,"run",side_effect=fake_native(expected,bad=keys[1][0],fail=True)):
                good,errors=MODULE.native_batch("exe","pack",keys,expected,targets,binding)
            self.assertEqual(set(good),{keys[0]});self.assertTrue(errors)
            self.assertFalse(targets[keys[1]].exists())
            self.assertEqual(MODULE.cached(cache,expected,binding),{})
            self.assertEqual(set(MODULE.cached(cache,expected,binding,allow_batch=True)),{keys[0]})
            self.assertFalse(list(cache.glob(".batch-*")))

    def test_batch_gate_rechecks_real_pixel_equivalence_and_every_clock(self):
        with tempfile.TemporaryDirectory() as d:
            cache=Path(d);m=manifest();expected=MODULE.jobs(m,m["maps"]);binding={"source":"c","packSha256":"p","executableSha256":"e"}
            calls=[]
            with mock.patch.object(MODULE.subprocess,"run",side_effect=fake_native(expected,calls=calls)):
                MODULE.verify_batch("exe","pack",cache,expected,expected,binding,2,300)
            self.assertTrue(MODULE.has_parity(cache,expected,binding))
            self.assertEqual(len(calls),6) # 2 clock groups, 2 independent + one actual batch each
            key=next(iter(expected));batch=MODULE.job_path(cache/"parity",key,"-batch")
            proof=MODULE.load(batch.with_suffix(".guide.json"))
            with Image.open(batch) as existing: art=existing.copy()
            art.putpixel((2,2),(12,34,56));art.save(batch)
            proof["imageSha256"]=MODULE.sha(batch);MODULE.write_json(batch.with_suffix(".guide.json"),proof)
            self.assertFalse(MODULE.has_parity(cache,expected,binding),"even a rehashed changed readback fails pixel parity")
            with mock.patch.object(MODULE.subprocess,"run",side_effect=fake_native(expected,different_batch=True)):
                with self.assertRaises(AssertionError):MODULE.verify_batch("exe","pack",cache,expected,expected,binding,2,300)
            self.assertFalse((cache/"batch-parity.json").exists())
            self.assertTrue(MODULE.cached(cache,expected,binding),"safe validated singles survive rejected batch")

    def test_plan_and_bounded_resume_do_not_publish_partial_guide(self):
        with tempfile.TemporaryDirectory() as d:
            root=Path(d);m=manifest();pack=root/"pack";pack.write_bytes(b"test")
            exe=root/"exe";exe.write_bytes(b"not an executable: mocked subprocess only")
            m["capture"]["packSha256"]=MODULE.sha(pack)
            manifest_path=root/"manifest.json";MODULE.write_json(manifest_path,m)
            cache=root/"cache";output=root/"output";calls=[]
            argv=["native-3d-guide.py","--manifest",str(manifest_path),"--pack",str(pack),"--exe",str(exe),
                  "--source","commit","--output",str(output),"--cache",str(cache)]
            with mock.patch.object(MODULE.subprocess,"run",side_effect=fake_native(MODULE.jobs(m,m["maps"]),calls=calls)):
                with mock.patch("sys.argv",argv+["--plan"]):MODULE.main()
                self.assertFalse(cache.exists());self.assertFalse(output.exists());self.assertFalse(calls)
                with mock.patch("sys.argv",argv+["--capture-all","--max-captures","1"]):MODULE.main()
                self.assertEqual(len(calls),1);self.assertFalse(output.exists())
                with mock.patch("sys.argv",argv+["--capture-all"]):MODULE.main()
                self.assertEqual(len(calls),4)
                self.assertTrue((output/"overview3d.json").exists())
                self.assertEqual(set(MODULE.load(output/"overview3d.json")["maps"]),{"two-parts"})


if __name__=="__main__":unittest.main()
