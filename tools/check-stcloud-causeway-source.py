#!/usr/bin/env python3
"""Validate the released St Cloud native causeway without building or changing a pack."""
import argparse,hashlib,importlib.util,json
from pathlib import Path
ap=argparse.ArgumentParser();ap.add_argument('--pack',type=Path,required=True);ap.add_argument('--out',type=Path,required=True);args=ap.parse_args()
spec=importlib.util.spec_from_file_location('decoder',Path(__file__).with_name('check-park-scenery-source.py'));mod=importlib.util.module_from_spec(spec);spec.loader.exec_module(mod)
p=mod.load(args.pack);d=p['data'];name='MnStCloud';bank='mn_outdoor_modern_stairs_glacier_rail';r=d['maps'][name];t=d['tilesets'][bank];a=p['runtime_files']['data/tilesets/'+bank+'_metatiles.bin']
assert r['attributes']['tileset_name']==bank and (r['attributes']['width'],r['attributes']['height'])==(24,18)
expect={0x44:([74,6,6,6]*4,['WALL','FLOOR','WALL','FLOOR']),0x46:([6,6,6,74]*4,['FLOOR','WALL','FLOOR','WALL'])};cells=[]
for b,(pixels,roles) in expect.items():assert list(a[b*16:b*16+16])==pixels and t['collision'][f'{b:02x}']==roles
for y in range(8,11):
 for x,b in [(11,0x44),(12,0x46)]:
  assert r['blocks'][y*24+x]==b;cells.append({'metatile':[x,y],'block':b,'glyphs':expect[b][0],'roles':expect[b][1]})
role=lambda x,y:t['collision'][f"{r['blocks'][(y//2)*24+x//2]:02x}"][2*(y%2)+x%2]
assert all(role(x,y)=='FLOOR' for x in (23,24) for y in range(16,22));assert all(role(x,y)=='WALL' for x in (22,25) for y in range(16,22));assert all(role(x,y)=='WATER' for x in (21,26) for y in range(16,22))
receipt={'pack_sha256':hashlib.sha256(args.pack.read_bytes()).hexdigest(),'map':name,'tileset':bank,'dimensions_metatiles':[24,18],'metatile_rectangle_exclusive':[11,8,13,11],'walk_rectangle_exclusive':[22,16,26,22],'glyph_rectangle_exclusive':[44,32,52,44],'deck_walk_cells':12,'rail_walk_cells':12,'deck_glyph_cells':48,'rail_glyph_cells':48,'layout_sha256':hashlib.sha256(bytes(a)).hexdigest(),'exact_native_cells':cells,'native_object_count':len(r['objects']),'draw_only':True,'pack_assets_changed':False,'native_after_capture':'pending exact integrated build'}
assert not args.out.exists();args.out.write_text(json.dumps(receipt,indent=2));print('Verified 6 exact metatiles, 24 original roles, 96 source glyph cells and WATER margins.')
