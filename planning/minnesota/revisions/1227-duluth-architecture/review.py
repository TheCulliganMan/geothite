from pathlib import Path
import json, argparse, collections
from PIL import Image,ImageDraw
HERE=Path(__file__).resolve().parent
def rgb(t,p):
 return bytes(v for y,r in enumerate(t['rows']) for x,n in enumerate(r) for q in p[int(t['inks'][(y//8)*2+x//8])][int(n)*3:int(n)*3+3] for v in [(q<<3)|(q>>2)])
ap=argparse.ArgumentParser();ap.add_argument('guide',type=Path);ap.add_argument('out',type=Path);a=ap.parse_args();a.out.mkdir(exist_ok=True)
old=json.loads((HERE.parent/'rooms-v01/duluth-rooms.json').read_text());new=json.loads((HERE/'art.json').read_text());roles=json.loads((HERE/'profiles.json').read_text());manifest=json.loads((a.guide/'manifest.json').read_text())
parts=('Crown','Front','Foot','PostL','PostR')
lookup={rgb(old['tiles']['dl'+p],old['palettes']['duluthPort']):p for p in parts}
assert len(lookup)==5
counts={};examples={}
for v in manifest['maps']:
 for s in v['sections']:
  name=s['map']
  if name not in roles:continue
  role=roles[name];before=Image.open(a.guide/v['day']['file']).convert('RGB');after=before.copy();c=collections.Counter();cells=[]
  for y in range(before.height//16):
   for x in range(before.width//16):
    box=(16*x,16*y,16*x+16,16*y+16);p=lookup.get(before.crop(box).tobytes())
    if p is None:continue
    b=rgb(new['tiles'][f'df_{role}_{p}'],new['palettes']['df_'+role]);after.paste(Image.frombytes('RGB',(16,16),b),(16*x,16*y));c[p]+=1;cells.append((x,y,p))
  counts[name]={'role':role,'source_exact_cells':dict(c),'pixels':sum(a!=b for a,b in zip(before.getdata(),after.getdata())),'cells':cells}
  if c:examples.setdefault(role,[]).append((sum(c.values()),name,before,after))
  sheet=Image.new('RGB',(before.width*2,before.height+20),(18,25,37));sheet.paste(before,(0,20));sheet.paste(after,(before.width,20));d=ImageDraw.Draw(sheet);d.text((4,4),name+' native before',fill='white');d.text((before.width+4,4),role+' source after',fill='white');sheet.save(a.out/f'{name}-compare.png')
assert len(counts)==40 and all(sum(c['source_exact_cells'].values()) for c in counts.values())
(a.out/'source-ownership.json').write_text(json.dumps(counts,indent=2))
sheet=Image.new('RGB',(850,1100),(18,25,37));d=ImageDraw.Draw(sheet)
for i,(role,ex) in enumerate(examples.items()):
 _,name,b,c=max(ex,key=lambda x:x[0]);d.text((6,i*220+5),name+' / '+role,fill='white');d.text((6,i*220+18),'Actual native a670',fill='white');d.text((426,i*220+18),'Exact source substitution',fill='white')
 for j,p in enumerate((b,c)):
  p=p.resize((p.width,p.height),Image.Resampling.NEAREST);sheet.paste(p,(j*420+6,i*220+33))
sheet.save(a.out/'five-role-architecture.png')
print(len(counts),sum(sum(c['source_exact_cells'].values()) for c in counts.values()),sum(c['pixels'] for c in counts.values()))
