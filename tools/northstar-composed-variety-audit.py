#!/usr/bin/env python3
"""Scan every actual native Guide terrain PNG at the 8px source glyph grid.
This witnesses composed visual reuse, independent of base asset identity.
It neither infers collision nor approves art from a repeated raster hash.
"""
import argparse
import collections
import csv
import hashlib
import json
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont

def media_sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def scan(directory, source, pack, expected, output):
    manifest=json.loads((directory/"manifest.json").read_text(encoding="utf-8-sig"))
    capture=manifest["capture"]
    if capture["source"]!=source or capture["packSha256"]!=pack:
        raise ValueError("not the exact requested native Guide")
    views=manifest["maps"]
    if len(views)!=expected or capture["tilePixels"]!=16:
        raise ValueError("unexpected native view inventory or walk-tile scale")
    output.mkdir(parents=True,exist_ok=False)
    groups={}
    per_view=[]
    seen_maps=set()
    phase_totals=collections.Counter()
    def family(view):
        n=view["id"]
        if "cave" in n or "iron" in n or "voyageursice" in n or "boundaryintake" in n:return "cave/industrial"
        if n.startswith("room-"):return "interior"
        if n.startswith("route-"):return "route"
        return "outdoor landmark/city"
    for view in views:
        vid=view["id"]
        width,height=view["width"]*16,view["height"]*16
        covered=set()
        for section in view["sections"]:
            name=section["map"]
            if name in seen_maps: raise ValueError(f"duplicate native section {name}")
            seen_maps.add(name)
            x0,y0,w,h=(section[k]*2 for k in ("x","y","width","height"))
            for y in range(y0,y0+h):
                for x in range(x0,x0+w):
                    if not (0<=x<width//8 and 0<=y<height//8) or (x,y) in covered:
                        raise ValueError(f"invalid native section extent {name}")
                    covered.add((x,y))
        periods=("day","night","snow-day","snow-night") if view.get("snowPreview") else ("day","night")
        for period in periods:
            entry=view[period]
            file=directory/entry["file"]
            if file.parent.resolve()!=directory.resolve() or media_sha(file)!=entry["sha256"]:
                raise ValueError(f"native image identity mismatch {vid}/{period}")
            with Image.open(file) as src:
                if src.format!="PNG" or src.size!=(width,height):
                    raise ValueError(f"native image dimensions mismatch {vid}/{period}")
                im=src.convert("RGBA")
            raw=im.tobytes()
            stride=width*4
            count=collections.Counter()
            partial=outside=0
            # Exact source-tile grid; no resizing or sampling.
            for y in range(height//8):
                for x in range(width//8):
                    offset=y*8*stride+x*8*4
                    data=b"".join(raw[offset+d*stride:offset+d*stride+32] for d in range(8))
                    if (x,y) not in covered:
                        if any(data[i] for i in range(3,256,4)):
                            raise ValueError(f"nontransparent outside native section {vid}/{period} {x},{y}")
                        outside+=1
                        continue
                    if any(data[i]!=255 for i in range(3,256,4)):
                        partial+=1
                    sid=hashlib.blake2b(data,digest_size=16).hexdigest()
                    key=(period,sid)
                    count[sid]+=1
                    if key not in groups:
                        unique=len(set(data[i:i+4] for i in range(0,256,4)))
                        groups[key]={"count":0,"colors":unique,"views":set(),"families":set(),
                            "example":[vid,x,y],"pixels":data}
                    g=groups[key]
                    g["count"]+=1;g["views"].add(vid);g["families"].add(family(view))
            if sum(count.values())!=len(covered):raise ValueError(f"coverage mismatch {vid}/{period}")
            phase_totals[period]+=sum(count.values())
            per_view.append({"view":vid,"period":period,"category":family(view),"native_glyphs":sum(count.values()),
                "distinct_visuals":len(count),"dominant_share":round(max(count.values())/max(1,sum(count.values())),6),
                "outside_section":outside,"partial_alpha_inside":partial,"top":[[h,n] for h,n in count.most_common(8)]})
    ranked=[]
    for (period,identity),g in groups.items():
        ranked.append({"period":period,"pixel_id":identity,"occurrences":g["count"],"distinct_colors":g["colors"],
            "view_count":len(g["views"]),"category_count":len(g["families"]),"categories":sorted(g["families"]),
            "example":g["example"]})
    ranked.sort(key=lambda x:(-x["occurrences"],-x["view_count"],x["period"],x["pixel_id"]))
    eligible=[r for r in ranked if r["view_count"]>=2 and r["distinct_colors"]>1]
    fields=("period","pixel_id","occurrences","distinct_colors","view_count","category_count","categories","example")
    with (output/"composed-visual-families.csv").open("w",newline="",encoding="utf-8-sig") as f:
        w=csv.DictWriter(f,fieldnames=fields);w.writeheader();w.writerows(ranked)
    summary={"identity":{"source":source,"pack_sha256":pack,"manifest_sha256":media_sha(directory/"manifest.json")},
        "views":len(views),"sections":len(seen_maps),"native_pngs":len(per_view),
        "phase_placements":dict(phase_totals),"total_placements":sum(phase_totals.values()),
        "distinct_period_visual_families":len(ranked),"nonuniform_repeated_families":len(eligible),
        "top_nonuniform_repeated":eligible[:100],"views_by_climate":per_view,
        "note":"Exact composed RGBA glyph repetition only. High counts can be correct continuous terrain or coherent architectural material. They identify motifs for manual audit, not defects, collision, or art approval."}
    (output/"composed-visual-summary.json").write_text(json.dumps(summary,indent=2),encoding="utf-8")
    font=ImageFont.load_default(size=14);heading=ImageFont.load_default(size=24)
    for period in phase_totals:
        rows=[r for r in eligible if r["period"]==period][:84]
        cols=7;cw,ch=176,100
        page=Image.new("RGB",(cols*cw+20,((len(rows)+cols-1)//cols)*ch+80),"#111c2e")
        draw=ImageDraw.Draw(page)
        draw.text((12,10),f"NORTHSTAR | Actual composed repeated glyphs | {period}",font=heading,fill="#eff6ff")
        draw.text((12,42),"Exact 8px source cells, 7x nearest. Occurrence and map counts are not approval scores.",font=font,fill="#b5cedb")
        for i,r in enumerate(rows):
            x=10+(i%cols)*cw;y=68+(i//cols)*ch
            draw.rectangle((x,y,x+cw-6,y+ch-5),fill="#23344a")
            g=groups[(period,r["pixel_id"])]
            tile=Image.frombytes("RGBA",(8,8),g["pixels"]).resize((56,56),Image.Resampling.NEAREST)
            page.paste(tile,(x+5,y+6),tile)
            draw.text((x+65,y+8),f"{r['occurrences']:,}",font=font,fill="#f4d99b")
            draw.text((x+65,y+26),f"{r['view_count']} maps",font=font,fill="#d1e7f2")
            draw.text((x+65,y+44),f"{r['category_count']} types",font=font,fill="#d1e7f2")
            draw.text((x+5,y+70),r["example"][0][:22],font=font,fill="#c7d4e7")
        page.save(output/f"actual-repeated-{period}.png")
    print(json.dumps({k:v for k,v in summary.items() if k not in ("top_nonuniform_repeated","views_by_climate")},indent=2))

if __name__=="__main__":
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("guide",type=Path);p.add_argument("output",type=Path)
    p.add_argument("--source",required=True);p.add_argument("--pack-sha",required=True)
    p.add_argument("--expected-maps",type=int,required=True)
    a=p.parse_args();scan(a.guide,a.source,a.pack_sha,a.expected_maps,a.output)
