#!/usr/bin/env python3
"""Build a post-capture QA gallery of *actual* paired native 3D/2D frames.

Never invokes the renderer or edits its receipts. HTML requires only stdlib;
PNG sheets use Pillow (optional only with --html-only).
"""
import argparse
import collections
import html
import importlib.util
import json
import math
from pathlib import Path
import re
import sys
from urllib.parse import quote

CAPTURE_TOOL = Path(__file__).with_name("native-northstar-225-review.py")
_spec = importlib.util.spec_from_file_location("native_review", CAPTURE_TOOL)
capture = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(capture)
METRICS = re.compile(r"verified visible Bevy screenshot: .*?(native-[23]d\.png)\s*\((\d+)x(\d+),\s*(\d+) colors, luma range ([\d.]+)\)", re.I)

def html_escape(value):
    return html.escape(str(value), quote=True)

def source_links(folder):
    return {name: "../" + quote(folder.name + "/" + name, safe="/") for name in
            ("native-3d.png", "native-2d.png", "native-3d.paired-state.txt", "native.log", "receipt.json")}

def identify(args):
    manifest = capture.load(args.review / "manifest.json")
    identity, entries = manifest["identity"], manifest["roster"]
    require = capture.require
    require(identity["source"] == args.source, "review manifest is not the requested exact source")
    require(identity["schema"] == capture.SCHEMA and identity["harness_sha256"] == capture.digest(CAPTURE_TOOL),
            "capture harness differs from the authenticated review")
    require(identity["executable_sha256"] == capture.digest(args.exe), "review executable changed")
    require(identity["build_receipt_sha256"] == capture.digest(args.build_receipt), "native build receipt changed")
    build = capture.load(args.build_receipt)
    require(build["source"].lower() == args.source and build["battle"].lower() == identity["executable_sha256"],
            "native build receipt does not match source and executable")
    require(identity["pack_sha256"] == capture.digest(args.pack), "review pack changed")
    records, provenance = args.dex_dir / "records.json", args.dex_dir / "provenance.json"
    require(identity["dex_records_sha256"] == capture.digest(records), "canonical roster changed")
    require(identity["dex_provenance_sha256"] == capture.digest(provenance), "canonical provenance changed")
    require(entries == capture.roster(capture.load(records), capture.load(provenance), identity["pack_sha256"]),
            "review roster is not the exact canonical 225")
    return identity, entries

def gather(review, identity, entries):
    rows = []
    groups = collections.defaultdict(list)
    size = tuple(identity["size"])
    for entry in entries:
        folder = review / f"{entry['number']:03d}-{entry['id']}-{entry['name'].lower()}"
        receipt_path = folder / "receipt.json"
        row = {**entry, "folder": folder.name, "status": "pending", "warnings": [], "links": {}}
        if not receipt_path.exists():
            row["reason"] = "No native capture receipt yet."
        elif not capture.valid_resume(folder, entry, identity, size):
            row.update(status="invalid", reason="Receipt or native image/log/proof failed authentication.")
            try:
                old = capture.load(receipt_path)
                if old.get("status") == "failed" and old.get("identity") == identity and old.get("species") == entry:
                    row.update(status="failed", reason=old.get("reason", "Native capture failed"))
            except (OSError, ValueError, TypeError, KeyError):
                pass
            row["links"]["receipt.json"] = source_links(folder)["receipt.json"]
            if (folder/"native.log").is_file():
                row["links"]["native.log"] = source_links(folder)["native.log"]
        else:
            receipt = capture.load(receipt_path)
            row.update(status="verified", links=source_links(folder), files=receipt["files"],
                       native=receipt["native"], metrics={})
            text = (folder / "native.log").read_text(encoding="utf8", errors="replace")
            for fn, w, h, colors, luma in METRICS.findall(text):
                if (int(w), int(h)) == size:
                    row["metrics"][fn] = {"unique_colors": int(colors), "luma_range": float(luma)}
            for fn in ("native-3d.png", "native-2d.png"):
                groups[(fn, row["files"][fn]["sha256"])].append(row)
            if row["native"]["scenery_fallback"] != "None":
                row["warnings"].append("Scenery camera fallback: " + row["native"]["scenery_fallback"])
            if row["files"]["native-3d.png"]["sha256"] == row["files"]["native-2d.png"]["sha256"]:
                row["warnings"].append("3D and 2D PNG bytes are identical; inspect native presentation.")
            if len(row["metrics"]) != 2:
                row["warnings"].append("Native screenshot validator provided no parseable color/luma diagnostics.")
        rows.append(row)
    for (fn, _), duplicates in groups.items():
        if len(duplicates) > 1:
            ids = ", ".join(str(r["number"]) for r in duplicates)
            for row in duplicates:
                row["warnings"].append(f"Exact duplicate {fn} bytes across Dex IDs {ids}.")
    return rows

def render_pngs(review, gallery, batches, identity):
    try:
        from PIL import Image, ImageDraw, ImageFont
    except ImportError as e:
        raise ValueError("PNG contact sheets require Pillow; use a private Python environment or --html-only") from e
    # Full-frame aspect is unchanged, including HUDs, so no invented subject
    # segmentation or scale comparison enters the review.
    thumb_w = 344
    thumb_h = round(thumb_w * identity["size"][1] / identity["size"][0])
    card_w, card_h = 2*thumb_w+36, thumb_h+108
    columns = 3
    x0, y0, gap = 22, 104, 12
    def font(size, bold=False):
        candidates = ["DejaVuSans-Bold.ttf" if bold else "DejaVuSans.ttf",
                      "C:/Windows/Fonts/segoeuib.ttf" if bold else "C:/Windows/Fonts/segoeui.ttf"]
        for name in candidates:
            try:
                return ImageFont.truetype(name, size)
            except OSError:
                pass
        return ImageFont.load_default(size=size)
    title, heading, small = font(34, True), font(21, True), font(15)
    sheets = []
    for index, batch in enumerate(batches, 1):
        w = 2*x0 + columns*card_w+(columns-1)*gap
        h = y0 + math.ceil(len(batch)/columns)*(card_h+gap) + 22
        canvas = Image.new("RGB", (w,h), "#0d1727")
        draw = ImageDraw.Draw(canvas)
        draw.text((x0,22), f"NORTHSTAR   /   Native species review   {index:02d}/{len(batches):02d}",
                  font=title, fill="#d9f5ff")
        draw.text((x0,67), f"#{batch[0]['number']:03d}–#{batch[-1]['number']:03d}  ·  full frames  ·  {identity['source'][:12]}  ·  receipt verified ≠ art approved",
                  font=small, fill="#94a9bd")
        for i, row in enumerate(batch):
            x = x0+(i%columns)*(card_w+gap); y = y0+(i//columns)*(card_h+gap)
            draw.rounded_rectangle((x,y,x+card_w,y+card_h), radius=12, fill="#18283d")
            draw.text((x+12,y+8), f"#{row['number']:03d}   {row['name']}   /   {row['id']}", font=heading, fill="#f2f7fc")
            if row["status"] != "verified":
                draw.rounded_rectangle((x+12,y+45,x+card_w-12,y+card_h-16),radius=6,fill="#28313f")
                draw.text((x+24,y+58), row["status"].upper()+" — NO AUTHENTICATED IMAGE",font=heading,fill="#efb175")
                reason = row.get("reason", "")
                draw.text((x+24,y+100), reason[:76],font=small,fill="#e9d5c4")
                continue
            for side, fn in enumerate(("native-3d.png","native-2d.png")):
                px=x+12+side*(thumb_w+12)
                picture=Image.open(review/row["folder"]/fn).convert("RGB")
                picture=picture.resize((thumb_w,thumb_h), Image.Resampling.LANCZOS)
                canvas.paste(picture,(px,y+59))
                draw.text((px,y+37), "NATIVE 3D" if side==0 else "SAME-STATE 2D",font=small,fill="#77e6d1")
                metric=row["metrics"].get(fn)
                if metric:
                    draw.text((px,y+65+thumb_h),f"{metric['unique_colors']:,} colors / luma range {metric['luma_range']:.1f}",font=small,fill="#afc3d5")
            state = f"{len(row['warnings'])} QA flag(s) — inspect originals" if row["warnings"] else "Native pair verified / manual art review pending"
            draw.text((x+12,y+88+thumb_h),state,font=small,fill="#ffd293" if row["warnings"] else "#b1dacb")
        name=f"sheet-{index:02d}.png"
        canvas.save(gallery/name, optimize=False)
        sheets.append({"file":name,"sha256":capture.digest(gallery/name),"width":w,"height":h})
    return sheets

def render_html(gallery, batches, sheets, identity, counts):
    esc=html_escape
    parts=["""<!doctype html><html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>Northstar Native 225 QA</title><style>
:root{color-scheme:dark;font-family:system-ui,sans-serif;background:#0d1727;color:#f1f6fa}
body{max-width:1760px;margin:auto;padding:24px}h1{font-size:clamp(28px,4vw,52px);margin:4px 0}
h2{border-bottom:1px solid #35506d;padding-bottom:9px;color:#c4eaf6}
small,.muted{color:#a5b6c8}a{color:#7ce4cb}a:focus-visible{outline:3px solid #ffd293}
nav{display:flex;gap:9px;flex-wrap:wrap;margin:18px 0}nav a{border:1px solid #34526b;padding:8px;border-radius:5px}
.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(480px,100%),1fr));gap:14px}
article{background:#18283d;border:1px solid #324960;border-radius:9px;padding:13px;min-width:0}
article h3{margin:0 0 8px}.pairs{display:grid;grid-template-columns:1fr 1fr;gap:9px}
figure{margin:0;min-width:0}figure img{width:100%;height:auto;display:block;background:#0b101c}
figcaption{font-size:13px;color:#a8cbdd}ul{padding-left:20px}.warn{color:#ffcd85}
.missing{background:#282f3b;color:#efbf87;padding:30px 12px;margin:7px 0}.files{display:flex;gap:10px;flex-wrap:wrap;font-size:13px}
.badge{color:#81eacb}.divider{margin-top:42px}p{line-height:1.55}
</style><body>"""]
    parts.append(f"<small>ACTUAL NATIVE FRAME EVIDENCE / {esc(identity['source'])}</small><h1>All 225 species review</h1>")
    parts.append("<p>Every card represents one canonical Northstar entry. 3D and 2D frames are the renderer's held native battle state. Receipt verification is <strong>not art approval</strong>. No subject size or quality score is inferred from full-frame color/luma diagnostics.</p>")
    parts.append(f"<p><strong>{counts['verified']}</strong> verified native pairs · <strong>{counts['failed']}</strong> failed · <strong>{counts['invalid']}</strong> invalid · <strong>{counts['pending']}</strong> pending. Missing cards never substitute artwork.</p>")
    parts.append('<p><a href="gallery-manifest.json">Machine-readable evidence manifest</a></p><nav>')
    for i,b in enumerate(batches,1):
        parts.append(f'<a href="#batch-{i:02d}">#{b[0]["number"]:03d}–#{b[-1]["number"]:03d}</a>')
    parts.append("</nav>")
    for i,b in enumerate(batches,1):
        sheet = sheets[i-1]["file"] if sheets else None
        parts.append(f'<section class="divider" id="batch-{i:02d}"><h2>#{b[0]["number"]:03d}–#{b[-1]["number"]:03d}'+
                     (f' · <a href="{esc(sheet)}">PNG contact sheet</a>' if sheet else '')+'</h2><div class="grid">')
        for row in b:
            parts.append(f'<article id="dex-{row["number"]:03d}"><h3>#{row["number"]:03d} {esc(row["name"])} <small>{esc(row["id"])}</small></h3>')
            if row["status"]=="verified":
                parts.append('<div class="pairs">')
                for fn,label in [("native-3d.png","Native 3D"),("native-2d.png","Same-state 2D")]:
                    url=esc(row["links"][fn])
                    metric=row["metrics"].get(fn)
                    desc=f'{metric["unique_colors"]:,} colors · luma range {metric["luma_range"]:.1f}' if metric else "No parsed diagnostic"
                    parts.append(f'<figure><a href="{url}"><img loading="lazy" src="{url}" alt="#{row["number"]:03d} {esc(row["name"])} {label}"></a><figcaption>{label} · {desc}<br>Click full native frame</figcaption></figure>')
                parts.append('</div><p class="badge">Native model &amp; same-state proof verified</p>')
                if row["warnings"]:
                    parts.append('<ul class="warn">'+''.join(f'<li>{esc(w)}</li>' for w in row["warnings"])+'</ul>')
            else:
                parts.append(f'<div class="missing">{esc(row["status"].upper())}: {esc(row["reason"])}</div>')
            if row["links"]:
                parts.append('<div class="files">'+''.join(f'<a href="{esc(p)}">{esc(n)}</a>' for n,p in row["links"].items() if not n.endswith(".png"))+'</div>')
            parts.append("</article>")
        parts.append("</div></section>")
    parts.append("</body></html>")
    (gallery/"index.html").write_text("".join(parts), encoding="utf8")

def main():
    p=argparse.ArgumentParser(description=__doc__)
    for name in ("review","exe","build-receipt","pack","dex-dir"):
        p.add_argument("--"+name,required=True,type=Path)
    p.add_argument("--source",required=True)
    p.add_argument("--batch-size",type=int,default=12)
    p.add_argument("--html-only",action="store_true")
    args=p.parse_args()
    args.review=args.review.resolve()
    capture.require("target" in args.review.parts, "review must reside under target/")
    capture.require(not (args.review/".native-review.lock").exists(), "native capture is running; wait until the gallery is stable")
    capture.require(1<=args.batch_size<=12,"batch size must be 1..12")
    identity,entries=identify(args)
    rows=gather(args.review,identity,entries)
    counts={s:sum(r["status"]==s for r in rows) for s in ("verified","failed","invalid","pending")}
    batches=[rows[i:i+args.batch_size] for i in range(0,len(rows),args.batch_size)]
    gallery=args.review/"qa-gallery"
    gallery.mkdir(exist_ok=True)
    sheets=[] if args.html_only else render_pngs(args.review,gallery,batches,identity)
    for i,batch in enumerate(batches):
        for row in batch:
            row["contact_sheet"]=sheets[i]["file"] if sheets else None
            row["html_anchor"]=f"index.html#dex-{row['number']:03d}"
    capture.write_json(gallery/"gallery-manifest.json",{"identity":identity,"counts":counts,"sheets":sheets,"species":rows,
                       "note":"Receipt verification only; manual art review pending. No inferred subject quality score.",
                       "metric_definition":"Unique colors and luma range are full-image diagnostics from the native screenshot validator, not creature-segment measurements."})
    render_html(gallery,batches,sheets,identity,counts)
    print(gallery/"index.html",json.dumps(counts))
    return 0
if __name__=="__main__":
    try:
        sys.exit(main())
    except (OSError,ValueError,TypeError,KeyError) as err:
        print(f"native gallery rejected: {err}",file=sys.stderr)
        sys.exit(2)
