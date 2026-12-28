#!/usr/bin/env python3
"""Create the exhaustive, conservative Northstar art-review ledger from a native
inventory. Review status is never inferred from pixel difference or reused art.
Location-specific treatments need their own map/metatile evidence.
"""
import argparse
import collections
import csv
import hashlib
import json
import pathlib

ACCEPTED = {"upgraded", "retained_quality", "intentional_blank", "duplicate_verified"}
STATES = ACCEPTED | {"needs_work", "pending", "unresolved"}
FIELDS = ["bank","kind","id","map","guide_view","guide_uses","all_static_uses",
          "script_refs","border_refs","fingerprint","status","evidence","alias_candidates"]

def digest(data):
    return hashlib.sha256(json.dumps(data, sort_keys=True, separators=(",",":")).encode()).hexdigest()

def read_decisions(path):
    decisions={}
    if path:
        with path.open(newline="",encoding="utf-8-sig") as f:
            for row in csv.DictReader(f):
                key=(row["bank"],row["kind"],row["id"],row.get("map",""))
                if key in decisions: raise ValueError(f"duplicate decision {key}")
                if row["status"] not in STATES: raise ValueError(f"invalid status {key}")
                if row["status"] in ACCEPTED and not row.get("evidence","").strip():
                    raise ValueError(f"accepted review needs relevant visual/source evidence: {key}")
                decisions[key]=row
    return decisions

def run(inv, folder, decisions):
    rows=[]
    seen=set()
    glyph_by_bank={}
    blocks_by_bank={}
    errors=[]
    stale=[]
    def row(bank,kind,id,identity,uses=None,map="",view="",aliases="",default="pending"):
        uses=uses or {}
        key=(bank,kind,str(id),map)
        if key in seen: raise ValueError(f"duplicate inventory key {key}")
        seen.add(key)
        fingerprint=digest(identity)
        decision=decisions.get(key)
        if decision and decision["fingerprint"]!=fingerprint:
            stale.append(key)
            decision=None
        status=decision["status"] if decision else default
        evidence=decision.get("evidence","") if decision else ""
        rows.append(dict(bank=bank,kind=kind,id=id,map=map,guide_view=view,
            guide_uses=uses.get("guide_static",0),all_static_uses=uses.get("all_runtime_static",0),
            script_refs=uses.get("script_change_refs",0),border_refs=uses.get("map_border_refs",0),
            fingerprint=fingerprint,status=status,evidence=evidence,alias_candidates=aliases))
        return fingerprint
    for bank,defn in sorted(inv["banks"].items()):
        if "error" in defn:
            errors.append((bank,defn["error"]))
            row(bank,"unresolved_bank","all",defn,default="unresolved")
            continue
        glyphs=defn["logical_glyphs"]
        physical=defn["physical_glyphs"]
        aliases=collections.defaultdict(list)
        for g in glyphs:
            identity={k:v for k,v in g.items() if k not in ("id","usage")}
            aliases[digest(identity)].append(str(g["id"]))
        gids={}
        for g in glyphs:
            identity={k:v for k,v in g.items() if k not in ("id","usage")}
            gid=str(g["id"])
            gids[int(gid)]=row(bank,"logical_glyph",gid,identity,g["usage"],
                aliases=",".join(v for v in aliases[digest(identity)] if v!=gid))
        glyph_by_bank[bank]=gids
        for g in physical:
            row(bank,"physical_glyph",str(g["index"]),g,aliases=",".join(map(str,g["logical_ids"])))
        bids={}
        for block in defn["metatiles"]:
            i=block["id"]
            identity={"layout":block["glyphs"],"glyphs":[gids[g] for g in block["glyphs"]],
                "bank_collision":defn["collision"].get(str(i),defn["collision"].get(f"0x{i:02x}"))}
            bids[i]=row(bank,"metatile",str(i),identity,block["usage"])
        blocks_by_bank[bank]=bids
    for name,m in sorted(inv["maps"].items()):
        view=m["guide_view"] or ""
        bank=m["bank"]
        bid=blocks_by_bank.get(bank,{})
        usage=collections.Counter(m["blocks"])
        dynamic=collections.Counter(c["block_id"] for c in m["scripted_blocks"])
        for i in sorted(set(usage)|set(dynamic)|{m["border_block"]}):
            identity={"map":name,"bank":bank,"block":i,"block_art":bid.get(i),
                "grid_locations":[idx for idx,b in enumerate(m["blocks"]) if b==i],
                "width":m["width"],"height":m["height"],"environment":m["environment"],
                "dynamic":[c for c in m["scripted_blocks"] if c["block_id"]==i],"border":i==m["border_block"]}
            row(bank,"map_metatile",str(i),identity,
                {"all_runtime_static":usage[i],"guide_static":usage[i] if view else 0,
                 "script_change_refs":dynamic[i],"map_border_refs":int(i==m["border_block"])},
                name,view,default="pending" if i in bid else "unresolved")
    unknown=set(decisions)-seen
    if unknown: raise ValueError(f"decisions reference {len(unknown)} nonexistent inventory rows")
    with (folder/"tile-review-ledger.csv").open("w",newline="",encoding="utf-8-sig") as f:
        writer=csv.DictWriter(f,fieldnames=FIELDS)
        writer.writeheader();writer.writerows(rows)
    by_kind={}
    for kind in sorted({r["kind"] for r in rows}):
        items=[r for r in rows if r["kind"]==kind]
        by_kind[kind]={"rows":len(items),"status":dict(collections.Counter(r["status"] for r in items)),
            "guide_uses_pending":sum(r["guide_uses"] for r in items if r["status"] not in ACCEPTED)}
    ranked=sorted((r for r in rows if r["kind"]=="logical_glyph" and r["status"] not in ACCEPTED),
        key=lambda r:(-r["guide_uses"],r["bank"],int(r["id"])))
    summary={"source":inv["source"],"pack_sha256":inv["pack_sha256"],"native_summary":inv["summary"],
        "kind_counts":by_kind,"unresolved_bank_errors":errors,"stale_review_decisions":stale,
        "highest_usage_pending_glyphs":ranked[:100],
        "art_review_complete":all(r["status"] in ACCEPTED for r in rows) and not errors,
        "note":"Approval requires explicit evidence tied to current art identity. A raw pixel match or duplicate candidate is not automatic approval. Counts by kind overlap and must not be added as tile occurrences."}
    (folder/"tile-review-summary.json").write_text(json.dumps(summary,indent=2),encoding="utf-8")
    print(json.dumps({k:summary[k] for k in ("source","native_summary","kind_counts","art_review_complete")},indent=2))
    return rows

def contact_sheets(inv,src,out,rows):
    from PIL import Image,ImageDraw,ImageFont
    path=out/"bank-contact-sheets";path.mkdir()
    indexed={(r["bank"],r["kind"],r["id"]):r for r in rows if r["kind"]=="logical_glyph"}
    font=ImageFont.load_default(size=14)
    heading=ImageFont.load_default(size=24)
    colors={"pending":"#f8c66b","needs_work":"#ff835f","unresolved":"#ff5c85",
        "upgraded":"#7ee5b2","retained_quality":"#a2d8bc","intentional_blank":"#b1b8cf","duplicate_verified":"#b1b8cf"}
    for bank,defn in sorted(inv["banks"].items()):
        if "error" in defn: continue
        pictures=[]
        for name in ("day","night"):
            metadata=defn["base_bank_previews"][name]
            file=src/metadata["file"]
            if hashlib.sha256(file.read_bytes()).hexdigest()!=metadata["sha256"]:
                raise ValueError(f"native atlas changed {file}")
            pictures.append(Image.open(file).convert("RGBA"))
        glyphs=defn["logical_glyphs"];cols=12;w,h=116,91
        canvas=Image.new("RGB",(cols*w+20,((len(glyphs)+cols-1)//cols)*h+78),"#132033")
        draw=ImageDraw.Draw(canvas)
        draw.text((12,10),f"{bank} | {len(glyphs)} logical glyphs | DAY / NIGHT",font=heading,fill="#eff6ff")
        draw.text((12,44),"Native base bank, 5x nearest-neighbor; numbers are Guide occurrences, not quality scores.",font=font,fill="#b5ccd9")
        for g in glyphs:
            i=g["id"];x=10+(i%cols)*w;y=70+(i//cols)*h
            review=indexed[(bank,"logical_glyph",str(i))]
            draw.rectangle((x,y,x+w-4,y+h-4),fill="#23344a")
            draw.text((x+4,y+4),f"0x{i:02X}  {review['guide_uses']:,}",font=font,fill="#e9f5ff")
            for n,im in enumerate(pictures):
                cell=im.crop(((i%16)*8,(i//16)*8,(i%16)*8+8,(i//16)*8+8)).resize((40,40),Image.Resampling.NEAREST)
                canvas.paste(cell,(x+7+n*47,y+23),cell)
            draw.text((x+4,y+65),review["status"][:17],font=font,fill=colors[review["status"]])
        canvas.save(path/f"{bank}.png")

def main():
    ap=argparse.ArgumentParser(description=__doc__)
    ap.add_argument("inventory",type=pathlib.Path)
    ap.add_argument("output",type=pathlib.Path)
    ap.add_argument("--decisions",type=pathlib.Path)
    ap.add_argument("--contact-sheets",action="store_true")
    args=ap.parse_args()
    inv=json.loads(args.inventory.read_text(encoding="utf-8-sig"))
    if inv.get("schema")!=1: raise ValueError("unsupported native inventory schema")
    args.output.mkdir(parents=True,exist_ok=False)
    rows=run(inv,args.output,read_decisions(args.decisions))
    if args.contact_sheets: contact_sheets(inv,args.inventory.parent,args.output,rows)

if __name__=="__main__":
    main()
