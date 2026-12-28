#!/usr/bin/env python3
"""Validate causeway authoring on an external native Crystalpack. No edits/builds.
Raw 32px metatile and 16px walk cells use separate coordinates.
Usage: python tools/check-voyageurs-causeway-source.py --pack PACK --out RECEIPT
"""
import argparse,hashlib,importlib.util,json
from pathlib import Path
p=argparse.ArgumentParser();p.add_argument('--pack',type=Path,required=True);p.add_argument('--out',type=Path,required=True);args=p.parse_args()
spec=importlib.util.spec_from_file_location('decoder',Path(__file__).with_name('check-park-scenery-source.py')); mod=importlib.util.module_from_spec(spec);spec.loader.exec_module(mod)
pack=mod.load(args.pack);data=pack['data'];name='MnR20C00R00';bank='mn_winter_tamarack';r=data['maps'][name];t=data['tilesets'][bank];layout=pack['runtime_files']['data/tilesets/'+bank+'_metatiles.bin']
assert r['attributes']['tileset_name']==bank and (r['attributes']['width'],r['attributes']['height'])==(32,24)
expected={0x82:([32]*4+[48]*4+[6]*8,['WALL','WALL','FLOOR','FLOOR']),0x81:([6]*8+[32]*4+[48]*4,['FLOOR','FLOOR','WALL','WALL'])}
for b,(pixels,roles) in expected.items():
 assert list(layout[b*16:b*16+16])==pixels and t['collision'][f'{b:02x}']==roles
cells=[]
for y,b in [(20,0x82),(21,0x81)]:
 for x in range(19,25):
  assert r['blocks'][y*32+x]==b
  cells.append({'metatile':[x,y],'block':b,'glyphs':expected[b][0],'roles':expected[b][1]})
assert sum(b in expected for b in r['blocks'])==len(cells)
assert all(not any(b in expected for b in m['blocks']) for n,m in data['maps'].items() if n!=name and m['attributes']['tileset_name']==bank)
# User-visible source bridge lies between actual WATER channels. All walking,
# river and event state remains unchanged because correction is presentation-only.
role=lambda x,y:t['collision'][f"{r['blocks'][(y//2)*32+x//2]:02x}"][2*(y%2)+x%2]
assert all(role(x,y)=='FLOOR' for x in range(38,50) for y in (41,42))
assert all(role(x,y)=='WALL' for x in range(38,50) for y in (40,43))
assert all(role(x,39)=='WATER' and role(x,44)=='WATER' for x in range(40,48))
receipt={'pack_sha256':hashlib.sha256(args.pack.read_bytes()).hexdigest(),'map':name,'tileset':bank,'dimensions_metatiles':[32,24],'metatile_rectangle_exclusive':[19,20,25,22],'walk_rectangle_exclusive':[38,40,50,44],'glyph_rectangle_exclusive':[76,80,100,88],'deck_walk_cells':24,'rail_walk_cells':24,'deck_glyph_cells':96,'rail_glyph_cells':96,'layout_sha256':hashlib.sha256(bytes(layout)).hexdigest(),'exact_native_cells':cells,'native_object_count':len(r['objects']),'native_objects':[(o['x'],o['y'],o['script']) for o in r['objects']],'draw_only':True,'pack_assets_changed':False,'native_after_capture':'pending exact integrated build'}
assert not args.out.exists(), 'fresh receipt path required';args.out.write_text(json.dumps(receipt,indent=2));print('Verified 12 source blocks / 48 quadrants / 192 glyph cells, original WATER mouths; pack unchanged.')
