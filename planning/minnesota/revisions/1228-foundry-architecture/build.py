"""Derive native relief plans from the installed enlarged source and validated bank."""
import json,pathlib,importlib.util,argparse,collections
H=pathlib.Path(__file__).parent;ROOT=H.parents[3]
ap=argparse.ArgumentParser();ap.add_argument('pack',type=pathlib.Path);args=ap.parse_args()
s=importlib.util.spec_from_file_location('reader',ROOT/'tools/check-park-scenery-source.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m);pack=m.load(args.pack)
name='MnMinneapolisFoundryMuseum';p=json.load(open(ROOT/'planning/minnesota/revisions/rooms-v01/minneapolis.json'))[name]; source=json.load(open(ROOT/'planning/minnesota/revisions/1227-foundry-museum/receipt.json'));cases={tuple(a['at']):a for a in source};assert len(cases)==40
bank=p['bank'];w=len(p['blocks'][0])*2;h=len(p['blocks'])*2;assert (w,h)==(36,24)
c=pack['data']['tilesets'][bank]['collision'];rows=[];count=collections.Counter();visitors={tuple(v['tile']) for v in p['visitors']}
for z in range(h):
 row=''
 for x in range(w):
  b=p['blocks'][z//2][x//2];v=c[f'{b:02x}'][(z%2)*2+x%2];role='.'
  if (x,z) in cases:assert v=='WALL' and cases[(x,z)]['block']==b;role='D'
  elif v=='WALL':role='W' if z<2 or z>=h-2 or x<2 or x>=w-2 else 'S'
  elif v=='BOOKSHELF':role='S'
  if role!='.':assert (x,z) not in visitors
  row+=f'{b:02x}'+role;count[role]+=1
 rows.append(row)
print(name,count,visitors)
(H/'relief.json').write_text(json.dumps({'map':name,'bank':bank,'width':w,'height':h,'style':'foundry-museum','rows':rows},separators=(',',':'))+'\n')
