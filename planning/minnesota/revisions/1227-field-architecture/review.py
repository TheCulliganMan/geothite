from pathlib import Path
import json,collections,argparse
from PIL import Image,ImageDraw
H=Path(__file__).resolve().parent
j=json.loads((H.parent/'rooms-v01/field-rooms.json').read_text());k=json.loads((H.parent/'rooms-v01/brainerd-station.json').read_text())
tiles=j['tiles']|k['tiles'];pals=j['palettes']|k['palettes'];new=json.loads((H/'art.json').read_text());roles=json.loads((H/'profiles.json').read_text())
parts=['rangerWall','rangerLeft','rangerRight','rangerSill','keeperColumn','rangerWainscotL','rangerWainscotR']
def rgb(t,p):return bytes((q<<3)|(q>>2) for y,r in enumerate(t['rows']) for x,n in enumerate(r) for q in p[int(t['inks'][(y//8)*2+x//8])][int(n)*3:int(n)*3+3])
ap=argparse.ArgumentParser();ap.add_argument('guide',type=Path);ap.add_argument('out',type=Path);a=ap.parse_args();a.out.mkdir(exist_ok=True)
m=json.loads((a.guide/'manifest.json').read_text());lookup=collections.defaultdict(list)
for t in parts:
 for pn,p in pals.items():lookup[rgb(tiles[t],p)].append((t,pn))
counts={};examples=collections.defaultdict(list);exits=0;hits=[]
for v in m['maps']:
 if not v.get('generatedRoom'):continue
 name=v['sections'][0]['map']
 if name not in roles:continue
 role=roles[name];b=Image.open(a.guide/v['day']['file']).convert('RGB');c=b.copy();cells=[];n=collections.Counter()
 for y in range(b.height//16):
  for x in range(b.width//16):
   box=(x*16,y*16,x*16+16,y*16+16);old=b.crop(box).tobytes();matches=lookup.get(old,[])
   out={rgb(new['tiles'][f'fa_{role}_{t}'],new['palettes'][f'fa_{role}_{p}']):t for t,p in matches}
   if len(out)!=1:continue
   changed,t=next(iter(out.items()))
   if changed==old:continue
   c.paste(Image.frombytes('RGB',(16,16),changed),(16*x,16*y));cells.append((x,y,t));n[t]+=1
 for e in v['exits']:
  if 'x' not in e or 'y' not in e:continue
  exits+=1
  if (e['x'],e['y']) in {tuple(t[:2]) for t in cells}:hits.append((name,e))
 counts[name]={'role':role,'exact_cells':dict(n),'cells':cells,'pixels':sum(a!=b for a,b in zip(b.getdata(),c.getdata()))}
 examples[role].append((sum(n.values()),name,b,c))
 sheet=Image.new('RGB',(b.width*2,b.height+20),(18,25,37));sheet.paste(b,(0,20));sheet.paste(c,(b.width,20));d=ImageDraw.Draw(sheet);d.text((4,4),name,fill='white');d.text((b.width+4,4),role+' new source',fill='white');sheet.save(a.out/f'{name}-compare.png')
print('rooms',len(counts),'exact cells',sum(sum(c['exact_cells'].values()) for c in counts.values()),'exits',exits,'overlaps',hits)
print('per role', {r:sum(v[0] for v in e) for r,e in examples.items()})
(a.out/'source-ownership.json').write_text(json.dumps(counts,indent=2))
sheet=Image.new('RGB',(1100,1620),(18,25,37));d=ImageDraw.Draw(sheet)
for i,(role,rs) in enumerate(examples.items()):
 _,name,b,c=max(rs,key=lambda x:x[0]);d.text((8,i*270+5),name+' / '+role,fill='white');d.text((8,i*270+18),'Actual prior native',fill='white');d.text((558,i*270+18),'Exact source projection',fill='white')
 for j,img in enumerate((b,c)):
  img=img.copy();img.thumbnail((530,235),Image.Resampling.NEAREST);sheet.paste(img,(j*550+8,i*270+32))
sheet.save(a.out/'six-field-architecture-comparison.png')
