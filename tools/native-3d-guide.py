#!/usr/bin/env python3
"""Build a SOURCE-REGISTERED native 3D Guide sidecar.

No perspective screenshots, resizing, generated pictures or fallback classic
images are permitted. Every section is a direct GPU readback from the
orthographic capture mode and is composed at the existing Guide tile offsets.
Use --probe <view-id> first; probes never publish a complete sidecar.
--plan is read-only. --capture-all --max-captures N creates only verified cache
receipts until coverage is complete. Default native capture uses one process per
source. Optional --verify-batch --batch-size N (2-8) proves actual native RGBA
pixel parity for all four clocks and retained sample receipts before allowing
--capture-all --batch-size N; no Guide sidecar is ever written by parity probes.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import tempfile
import time
import shutil
from contextlib import contextmanager

from PIL import Image


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def load(path):
    return json.loads(path.read_text(encoding="utf-8"))


def write_json(path, obj):
    path.write_text(json.dumps(obj, sort_keys=True, indent=2) + "\n", encoding="utf-8")


def required_periods(view):
    return [p for p in ("day", "night", "snow-day", "snow-night") if view.get(p, {}).get("file")]


def identity(capture):
    return {k: capture[k] for k in ("source", "packSha256", "catalogSha256", "contentSha256", "hostedVersion", "terrainDates", "hours", "tilePixels")}


def jobs(manifest, views):
    capture = manifest["capture"]
    tile = capture["tilePixels"]
    assert tile == 16, "native registered camera exports at 16 pixels per walking tile"
    found = {}
    for view in views:
        assert view.get("sections"), f'{view["id"]}: no source sections'
        assert type(view["width"]) is int and view["width"] > 0
        assert type(view["height"]) is int and view["height"] > 0
        sections = view["sections"]
        for i, part in enumerate(sections):
            assert all(type(part[k]) is int for k in ("x", "y", "width", "height"))
            assert 0 <= part["x"] < view["width"] and 0 <= part["y"] < view["height"]
            assert 0 < part["width"] <= view["width"] - part["x"] and 0 < part["height"] <= view["height"] - part["y"]
            for previous in sections[:i]:
                assert not (part["x"] < previous["x"] + previous["width"] and previous["x"] < part["x"] + part["width"]
                            and part["y"] < previous["y"] + previous["height"] and previous["y"] < part["y"] + part["height"]), f'{view["id"]}: overlapping source sections'
        periods = required_periods(view)
        assert "day" in periods and "night" in periods, f'{view["id"]}: missing base day/night capture'
        assert ("snow-day" in periods) == ("snow-night" in periods), f'{view["id"]}: missing snow time pair'
        for p in periods:
            season = "snow" if p.startswith("snow-") else "green"
            hour = capture["hours"][p.removeprefix("snow-")]
            date = capture["terrainDates"][season]
            assert type(hour) is int and 0 <= hour <= 23, f'{view["id"]}: invalid capture hour'
            assert all(type(date[k]) is int for k in ("year", "month", "day")), f'{view["id"]}: invalid capture date'
            for part in sections:
                key = (part["map"], season, hour)
                job = {"map": part["map"], "date": date, "hour": hour, "coreSize": [part["width"],part["height"]],
                       "pixels": [part["width"]*tile,part["height"]*tile]}
                assert key not in found or found[key] == job, f"source dimension disagreement {key}"
                found[key] = job
    return found


def validate_receipt(image, proof, job, binding):
    assert image.is_file(), f"missing native capture for {job}"
    for k in ("map", "date", "hour", "coreSize", "pixels"):
        assert proof[k] == job[k], f"native capture {k} disagreement: {proof[k]} != {job[k]}"
    assert proof["projection"] == "native-orthographic-north-up"
    assert proof["origin"] == [0,0] and proof["sourceGrid"] == [2*v for v in job["coreSize"]]
    assert proof.get("binding") == binding, "capture belongs to another pack, source, or executable"
    assert proof.get("imageSha256") == sha(image), "native image hash mismatch"
    with Image.open(image) as art:
        assert art.size == tuple(job["pixels"]), "native pixels not registered"
        assert len(art.getcolors(maxcolors=32) or []) != 1, "uniform GPU readback"
        assert art.convert("RGBA").getchannel("A").getextrema()[1] > 0, "fully transparent GPU readback"
    return proof


def validate(image, receipt, job, binding):
    assert receipt.is_file(), f"missing native receipt for {job}"
    return validate_receipt(image, load(receipt), job, binding)


def atomic_json(path, obj):
    with tempfile.NamedTemporaryFile(dir=path.parent,suffix=".json",delete=False) as t:
        tmp=Path(t.name)
    try:
        write_json(tmp,obj)
        tmp.replace(path)
    finally:
        tmp.unlink(missing_ok=True)


@contextmanager
def cache_lock(cache):
    """OS-held lock releases on crash; a stale filename never blocks resume."""
    cache.mkdir(parents=True,exist_ok=True)
    with (cache/"capture.lock").open("a+b") as gate:
        if os.name=="nt":
            import msvcrt
            if gate.tell()==0:
                gate.write(b"0");gate.flush()
            gate.seek(0)
            try: msvcrt.locking(gate.fileno(),msvcrt.LK_NBLCK,1)
            except OSError as e: raise RuntimeError("another capture owns this exact cache") from e
            try: yield
            finally:
                gate.seek(0);msvcrt.locking(gate.fileno(),msvcrt.LK_UNLCK,1)
        else:
            import fcntl
            try: fcntl.flock(gate,fcntl.LOCK_EX|fcntl.LOCK_NB)
            except OSError as e: raise RuntimeError("another capture owns this exact cache") from e
            try: yield
            finally: fcntl.flock(gate,fcntl.LOCK_UN)


def job_path(cache,key,suffix=""):
    map_name,season,hour=key
    assert map_name.isascii() and map_name.replace("_","").isalnum()
    return cache/f"{map_name}-{season}-{hour}{suffix}.png"


def cached(cache, expected, binding, allow_batch=False):
    records={}
    for key,job in expected.items():
        image=job_path(cache,key)
        try:
            proof=validate(image,image.with_suffix(".guide.json"),job,binding)
            runner=proof.get("captureRunner","native-single")
            if runner=="native-single" or runner=="native-headless-fresh-shell" and allow_batch:
                records[key]=(image,proof)
        except (AssertionError,KeyError,ValueError,OSError): pass
    return records


def chronology(key):
    return (key[1],key[2],key[0])


def capture_chunks(keys, size):
    # One process can share immutable pack data only for one exact clock.
    sorted_keys=sorted(keys,key=chronology)
    for group in sorted({(s,h) for _,s,h in sorted_keys}):
        same=[k for k in sorted_keys if k[1:]==group]
        for i in range(0,len(same),size):yield same[i:i+size]


def runner_env(batch=False):
    env={k:v for k,v in os.environ.items() if not k.startswith("CRYSTAL_RENDER_TEST_")}
    if batch:
        env.update(CRYSTAL_RENDER_TEST_HEADLESS="1",CRYSTAL_RENDER_TEST_CAPTURE_TARGET="image")
    return env


def date_arg(job):
    d=job["date"]
    return f'{d["year"]:04d}-{d["month"]:02d}-{d["day"]:02d}'


def bind_capture(image,raw_receipt,job,binding,runner):
    proof=load(raw_receipt)
    proof.update(binding=binding,imageSha256=sha(image),captureRunner=runner)
    validate_receipt(image,proof,job,binding)
    atomic_json(raw_receipt,proof)
    return proof


def promote(image,receipt,target):
    # Same filesystem; receipt is the commit marker. If interrupted between
    # replacements, next scan rejects a mismatched SHA and captures anew.
    target.parent.mkdir(parents=True,exist_ok=True)
    image.replace(target)
    receipt.replace(target.with_suffix(".guide.json"))


def native_capture(exe,pack,image,receipt,job,binding,timeout=300,immutable_inputs=lambda:None):
    image.parent.mkdir(parents=True,exist_ok=True)
    assert receipt==image.with_suffix(".guide.json")
    with tempfile.TemporaryDirectory(prefix=".capture-",dir=image.parent) as d:
        stage=Path(d)/"native.png"
        raw=stage.with_suffix(".guide.json")
        cmd=[str(exe),"--pack",str(pack),"--map",job["map"],"--view","3d","--guide-overview",
             "--date",date_arg(job),"--hour",str(job["hour"]),"--screenshot",str(stage)]
        immutable_inputs()
        subprocess.run(cmd,env=runner_env(),check=True,timeout=timeout)
        immutable_inputs()
        proof=bind_capture(stage,raw,job,binding,"native-single")
        promote(stage,raw,image)
        return proof


def native_batch(exe,pack,keys,expected,targets,binding,timeout=300,immutable_inputs=lambda:None):
    """A fresh App/renderer per source, shared immutable runtime load only."""
    assert 2<=len(keys)<=8 and len({key[1:] for key in keys})==1
    assert len({key[0].casefold() for key in keys})==len(keys)
    parent=next(iter(targets.values())).parent
    assert all(p.parent==parent for p in targets.values())
    parent.mkdir(parents=True,exist_ok=True)
    good={};errors=[]
    with tempfile.TemporaryDirectory(prefix=".batch-",dir=parent) as d:
        stage=Path(d); job=expected[keys[0]]
        assert all(expected[k]["date"]==job["date"] and expected[k]["hour"]==job["hour"] for k in keys)
        cmd=[str(exe),"--pack",str(pack),"--maps",",".join(k[0] for k in keys),"--view","3d","--guide-overview",
             "--date",date_arg(job),"--hour",str(job["hour"]),"--output-dir",str(stage)]
        immutable_inputs()
        try: subprocess.run(cmd,env=runner_env(True),check=True,timeout=timeout*len(keys))
        except (subprocess.CalledProcessError,subprocess.TimeoutExpired) as e:
            errors.append(str(e))
        immutable_inputs()
        # Earlier sources may have completed before a later map failed.
        # Only independently validated exact readbacks can survive the chunk.
        for key in keys:
            src=stage/f"{key[0]}.png"; raw=src.with_suffix(".guide.json")
            try:
                proof=bind_capture(src,raw,expected[key],binding,"native-headless-fresh-shell")
                promote(src,raw,targets[key]);good[key]=(targets[key],proof)
            except (AssertionError,KeyError,ValueError,OSError) as e:
                errors.append(f"{key}: {e}")
    return good,errors


def pixel_sha(image):
    with Image.open(image) as art:
        return hashlib.sha256(art.convert("RGBA").tobytes()).hexdigest()


def parity_samples(full,selection,size):
    groups=sorted({k[1:] for k in full})
    out=[]
    for group in groups:
        choices=sorted((k for k in selection if k[1:]==group),
             key=lambda k:(selection[k]["pixels"][0]*selection[k]["pixels"][1],k[0]))
        assert len(choices)>=size,f"parity group {group} needs {size} distinct maps; expand --probe selection"
        # Traverse different render-target dimensions through the shared
        # process, including its last allowed shell. No synthetic maps.
        keys=[choices[i*(len(choices)-1)//(size-1)] for i in range(size)]
        assert len({tuple(full[k]["coreSize"]) for k in keys})>=2, f"parity group {group} needs different native dimensions"
        out.append(keys)
    return out


def parity_indices(size):
    return sorted({0,size//2,size-1})


def parity_gate(cache,full,binding,requested_size):
    """Revalidate both retained native captures, not a naked success flag."""
    marker=load(cache/"batch-parity.json")
    size=marker["batchSize"]
    assert marker["schema"]==1 and marker["binding"]==binding and type(size) is int and requested_size<=size<=8
    groups=marker["groups"]
    assert isinstance(groups,list) and all(isinstance(g,list) and len(g)==size for g in groups)
    assert all(isinstance(k,list) and len(k)==3 for g in groups for k in g)
    assert len(groups)==len({k[1:] for k in full})
    assert {tuple(g[0][1:]) for g in groups}=={k[1:] for k in full}
    for group in groups:
        keys=[tuple(k) for k in group]
        assert len(keys)==size and len(set(keys))==size and len({k[1:] for k in keys})==1
        assert all(k in full for k in keys)
        assert len({tuple(full[k]["coreSize"]) for k in keys})>=2
        for i,key in enumerate(keys):
            batch=job_path(cache/"parity",key,"-batch")
            proof=validate(batch,batch.with_suffix(".guide.json"),full[key],binding)
            assert proof.get("captureRunner")=="native-headless-fresh-shell"
            if i in parity_indices(size):
                single=job_path(cache/"parity",key,"-single")
                p=validate(single,single.with_suffix(".guide.json"),full[key],binding)
                assert p.get("captureRunner")=="native-single"
                assert pixel_sha(single)==pixel_sha(batch),f"native batch pixels differ for {key}"
    return marker


def copy_pair(image,target,job,binding):
    with tempfile.TemporaryDirectory(prefix=".promote-",dir=target.parent) as d:
        stage=Path(d)/"native.png";raw=stage.with_suffix(".guide.json")
        shutil.copyfile(image,stage);shutil.copyfile(image.with_suffix(".guide.json"),raw)
        validate(stage,raw,job,binding);promote(stage,raw,target)


def verify_batch(exe,pack,cache,full,selected,binding,size,timeout,immutable_inputs=lambda:None):
    groups=parity_samples(full,selected,size)
    parity=cache/"parity";parity.mkdir(parents=True,exist_ok=True)
    marker=cache/"batch-parity.json";marker.unlink(missing_ok=True)
    for keys in groups:
        print(f"verifying actual native batch {keys[0][1:]} ({len(keys)} fresh shells)")
        for i in parity_indices(size):
            key=keys[i];image=job_path(parity,key,"-single")
            native_capture(exe,pack,image,image.with_suffix(".guide.json"),full[key],binding,timeout,immutable_inputs)
            # Completed single capture is valid even if parity fails later.
            copy_pair(image,job_path(cache,key),full[key],binding)
        targets={k:job_path(parity,k,"-batch") for k in keys}
        good,errors=native_batch(exe,pack,keys,full,targets,binding,timeout,immutable_inputs)
        assert not errors and len(good)==len(keys),f"native parity batch failed: {errors}"
        for i in parity_indices(size):
            key=keys[i]
            assert pixel_sha(job_path(parity,key,"-single"))==pixel_sha(targets[key]),f"native single/batch RGBA pixels differ: {key}"
    immutable_inputs()
    atomic_json(marker,{"schema":1,"binding":binding,"batchSize":size,"groups":groups})
    parity_gate(cache,full,binding,size)
    # Only after exact parity of every temporal group may we preserve
    # additional batch results in the ordinary production capture cache.
    for group in groups:
        for key in group:
            if key not in cached(cache,{key:full[key]},binding,allow_batch=True):
                copy_pair(job_path(parity,key,"-batch"),job_path(cache,key),full[key],binding)
    print(f"native batch parity verified through {size} fresh shells; no Guide sidecar published")


def has_parity(cache,full,binding):
    try:
        parity_gate(cache,full,binding,2)
        return True
    except (AssertionError,KeyError,ValueError,OSError,TypeError,IndexError):
        return False


def stat_stamp(path):
    s=path.stat()
    return s.st_size,s.st_mtime_ns


def assemble(manifest, views, records, output, binding):
    capture = manifest["capture"]
    tile = capture["tilePixels"]
    results = {}
    # Revalidate each unique source from the exact bytes used for assembly.
    # A stale or substituted file/forged receipt cannot get a canonical sidecar
    # merely because the caller handed assemble an in-memory record.
    expected = jobs(manifest, views)
    assert set(records) == set(expected), "incomplete or extra native source records"
    for key, job in expected.items():
        image, proof = records[key]
        validate_receipt(image, proof, job, binding)
    for view in views:
        sizes = (view["width"]*tile,view["height"]*tile)
        periods = {}
        for p in required_periods(view):
            season = "snow" if p.startswith("snow-") else "green"
            hour = capture["hours"][p.removeprefix("snow-")]
            canvas = Image.new("RGBA", sizes)
            occupied = Image.new("1", sizes)
            sources = []
            for part in view["sections"]:
                image, proof = records[(part["map"],season,hour)]
                xy = (part["x"]*tile, part["y"]*tile)
                with Image.open(image) as art:
                    assert art.size == (part["width"]*tile,part["height"]*tile)
                    box = (*xy,xy[0]+art.width,xy[1]+art.height)
                    assert not occupied.crop(box).getbbox(), f'{view["id"]}: overlapping source sections'
                    occupied.paste(1,box)
                    canvas.paste(art.convert("RGBA"),xy)
                sources.append({"map":part["map"],"x":part["x"],"y":part["y"],"width":part["width"],"height":part["height"],
                                "imageSha256":proof["imageSha256"],"receipt":proof})
            # Outside the actual map-section rectangles only, keep transparent.
            with tempfile.NamedTemporaryFile(dir=output,suffix=".png",delete=False) as temp:
                tmp=Path(temp.name)
            try:
                canvas.save(tmp)
                checksum=sha(tmp)
                name=f'overview3d-{view["id"]}-{p}-{checksum}.png'
                tmp.replace(output/name)
            finally:
                tmp.unlink(missing_ok=True)
            periods[p]={"file":name,"sha256":checksum,"width":sizes[0],"height":sizes[1],"sections":sources}
        results[view["id"]]=periods
    return {"schema":1,"renderer":"native-orthographic-north-up","identity":identity(capture),
            "executableSha256":binding["executableSha256"],"maps":results}


def main():
    if not __debug__:
        raise RuntimeError("Native Guide capture requires validation assertions")
    ap=argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--manifest",type=Path,required=True)
    ap.add_argument("--pack",type=Path,required=True)
    ap.add_argument("--exe",type=Path,required=True)
    ap.add_argument("--output",type=Path,required=True)
    ap.add_argument("--cache",type=Path,required=True)
    ap.add_argument("--source",required=True,help="exact native executable source commit")
    ap.add_argument("--probe",action="append",default=[],help="selected view(s); never publish complete sidecar")
    ap.add_argument("--capture-all",action="store_true",help="capture missing maps; use only after probe verification")
    ap.add_argument("--plan",action="store_true",help="read-only exact cache coverage; no capture or output writes")
    ap.add_argument("--max-captures",type=int,help="stop after this many missing jobs; resume safely later")
    ap.add_argument("--keep-going",action="store_true",help="retain verified jobs and report failures; never publish incomplete sidecar")
    ap.add_argument("--timeout",type=int,default=300,help="bounded seconds per native source")
    ap.add_argument("--batch-size",type=int,default=1,help="optional 2-8 fresh-shell process reuse; requires exact native parity gate")
    ap.add_argument("--verify-batch",action="store_true",help="actual native single/batch pixel parity probes, no sidecar")
    args=ap.parse_args()
    assert 1<=args.batch_size<=8 and 60<=args.timeout<=600
    assert args.max_captures is None or args.max_captures>0
    assert not args.verify_batch or args.batch_size>1 and not args.plan and not args.capture_all and args.max_captures is None
    m=load(args.manifest); c=m["capture"]
    assert args.source==c["source"], "guide and capture source differ"
    exe=args.exe.resolve();pack=args.pack.resolve()
    assert sha(pack)==c["packSha256"], "pack differs from Guide identity"
    binding={"source":args.source,"packSha256":c["packSha256"],"executableSha256":sha(exe)}
    stamp=(stat_stamp(exe),stat_stamp(pack))
    def immutable_inputs():
        assert stamp==(stat_stamp(exe),stat_stamp(pack)),"native executable or pack changed during capture"
    views=[v for v in m["maps"] if not args.probe or v["id"] in args.probe]
    assert views and len({v["id"] for v in views})==len(views)
    assert not args.probe or set(args.probe)=={v["id"] for v in views}
    full=jobs(m,m["maps"]); requested=jobs(m,views)
    print(f"{len(views)} views / {len(requested)} distinct source-time captures")
    cache=args.cache.resolve()/binding["source"]/binding["packSha256"]/binding["executableSha256"]
    if args.plan:
        records=cached(cache,requested,binding,allow_batch=has_parity(cache,full,binding)); missing=set(requested)-set(records)
        print(f"Verified cached: {len(records)}; missing or invalid: {len(missing)}")
        for group in sorted({k[1:] for k in requested}):
            count=sum(k[1:]==group for k in requested)
            done=sum(k[1:]==group for k in records)
            print(f"  {group[0]} {group[1]:02}:00: {done}/{count} verified")
        print(f"Planned native processes at batch size {args.batch_size}: {sum(1 for _ in capture_chunks(missing,args.batch_size))}")
        if args.batch_size>1:
            try: parity_gate(cache,full,binding,args.batch_size); print("Native batch parity: verified")
            except (AssertionError,KeyError,ValueError,OSError,TypeError,IndexError) as e: print(f"Native batch parity: not available ({e})")
        return
    with cache_lock(cache):
        immutable_inputs()
        if args.verify_batch:
            verify_batch(exe,pack,cache,full,requested,binding,args.batch_size,args.timeout,immutable_inputs)
            immutable_inputs()
            assert sha(exe)==binding["executableSha256"] and sha(pack)==binding["packSha256"]
            return
        records=cached(cache,requested,binding,allow_batch=has_parity(cache,full,binding))
        missing=sorted(set(requested)-set(records),key=chronology)
        print(f"Verified cached: {len(records)}; missing: {len(missing)}")
        if missing and not (args.probe or args.capture_all):
            raise RuntimeError("incomplete native cache; run with --capture-all or --probe")
        if missing and args.batch_size>1: parity_gate(cache,full,binding,args.batch_size)
        failures=[];attempted=0
        to_capture=missing[:args.max_captures] if args.max_captures is not None else missing
        for keys in capture_chunks(to_capture,args.batch_size):
            immutable_inputs()
            started=time.monotonic();attempted+=len(keys)
            if len(keys)==1:
                key=keys[0];image=job_path(cache,key)
                try:
                    proof=native_capture(exe,pack,image,image.with_suffix(".guide.json"),requested[key],binding,args.timeout,immutable_inputs)
                    records[key]=(image,proof)
                    errors=[]
                except (AssertionError,KeyError,ValueError,OSError,subprocess.CalledProcessError,subprocess.TimeoutExpired) as e:
                    errors=[f"{key}: {e}"]
            else:
                targets={k:job_path(cache,k) for k in keys}
                good,errors=native_batch(exe,pack,keys,requested,targets,binding,args.timeout,immutable_inputs)
                records.update(good)
            immutable_inputs()
            print(f"Native jobs verified {len(records)}/{len(requested)}; chunk {len(keys)} in {time.monotonic()-started:.1f}s",flush=True)
            failures.extend(errors)
            if errors and not args.keep_going:break
        if set(records)!=set(requested) or failures:
            print(f"Resume safe: {len(records)}/{len(requested)} verified; attempted {attempted}; no sidecar written")
            if failures:
                for error in failures: print(error)
                raise RuntimeError("Native captures failed; valid jobs retained for exact resume")
            return
        immutable_inputs()
        assert sha(exe)==binding["executableSha256"] and sha(pack)==binding["packSha256"]
        args.output.mkdir(parents=True,exist_ok=True)
        sidecar=assemble(m,views,records,args.output,binding)
        # A partial diagnostic can never advertise itself as full World Guide.
        path=args.output/("overview3d-probe.json" if args.probe else "overview3d.json")
        if not args.probe:
            assert set(sidecar["maps"])=={v["id"] for v in m["maps"]}
            assert all(set(sidecar["maps"][v["id"]])==set(required_periods(v)) for v in m["maps"])
        atomic_json(path,sidecar)
        print(path)


if __name__=="__main__":
    main()
