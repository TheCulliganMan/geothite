#!/usr/bin/env python3
"""Build a SOURCE-REGISTERED native 3D Guide sidecar.

No perspective screenshots, resizing, generated pictures or fallback classic
images are permitted. Every section is a direct GPU readback from the
orthographic capture mode and is composed at the existing Guide tile offsets.
Use --probe <view-id> first; probes never publish a complete sidecar.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import tempfile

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


def native_capture(exe, pack, image, receipt, job, binding):
    image.parent.mkdir(parents=True, exist_ok=True)
    for path in (image, receipt):
        path.unlink(missing_ok=True)
    day = job["date"]
    date = f'{day["year"]:04d}-{day["month"]:02d}-{day["day"]:02d}'
    env = dict(os.environ)
    for key in list(env):
        if key.startswith("CRYSTAL_RENDER_TEST_"):
            env.pop(key)
    cmd = [str(exe),"--pack",str(pack),"--map",job["map"],"--view","3d","--guide-overview",
           "--date",date,"--hour",str(job["hour"]),"--screenshot",str(image)]
    subprocess.run(cmd, env=env, check=True)
    proof = load(receipt)
    proof["binding"], proof["imageSha256"] = binding, sha(image)
    write_json(receipt, proof)
    validate(image, receipt, job, binding)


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
    ap=argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--manifest",type=Path,required=True)
    ap.add_argument("--pack",type=Path,required=True)
    ap.add_argument("--exe",type=Path,required=True)
    ap.add_argument("--output",type=Path,required=True)
    ap.add_argument("--cache",type=Path,required=True)
    ap.add_argument("--source",required=True,help="exact native executable source commit")
    ap.add_argument("--probe",action="append",default=[],help="capture selected view only; no publishable manifest")
    ap.add_argument("--capture-all",action="store_true",help="explicitly capture missing maps; use only after probe verification")
    args=ap.parse_args()
    m=load(args.manifest); c=m["capture"]
    assert args.source==c["source"], "guide and capture source differ"
    assert sha(args.pack)==c["packSha256"], "pack differs from Guide identity"
    binding={"source":args.source,"packSha256":c["packSha256"],"executableSha256":sha(args.exe)}
    views=[v for v in m["maps"] if not args.probe or v["id"] in args.probe]
    assert views and len({v["id"] for v in views}) == len(views)
    assert not args.probe or set(args.probe)=={v["id"] for v in views}
    requested=jobs(m,views)
    print(f"{len(views)} views / {len(requested)} distinct source-time captures")
    cache=args.cache / binding["source"] / binding["packSha256"] / binding["executableSha256"]
    args.output.mkdir(parents=True,exist_ok=True)
    records={}
    for key,job in requested.items():
        map_name,season,hour=key
        assert map_name.isascii() and map_name.replace("_","").isalnum()
        image=cache/f"{map_name}-{season}-{hour}.png"
        receipt=image.with_suffix(".guide.json")
        try:
            proof=validate(image,receipt,job,binding)
        except (AssertionError,KeyError,ValueError,OSError):
            if not (args.probe or args.capture_all):
                raise
            native_capture(args.exe.resolve(),args.pack.resolve(),image.resolve(),receipt.resolve(),job,binding)
            proof=validate(image,receipt,job,binding)
        records[key]=(image,proof)
    sidecar=assemble(m,views,records,args.output,binding)
    # A partial diagnostic can never advertise itself as full World Guide.
    path=args.output/("overview3d-probe.json" if args.probe else "overview3d.json")
    if not args.probe:
        assert set(sidecar["maps"])=={v["id"] for v in m["maps"]}
        assert all(set(sidecar["maps"][v["id"]])==set(required_periods(v)) for v in m["maps"])
    tmp=path.with_suffix(".tmp")
    write_json(tmp,sidecar)
    tmp.replace(path)
    print(path)


if __name__ == "__main__":
    main()
