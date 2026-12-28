"""Project only whole exact 16px source-color matches into actual earlier Guide.

This is not a new native render and deliberately skips ambiguous old artwork
equivalences. The installed runtime fixture is the final ownership check.
"""
from pathlib import Path
import argparse,json,re,collections
from PIL import Image,ImageDraw
HERE=Path(__file__).resolve().parent;ROOT=HERE.parents[3]
FURN={'travelChest','mixedBooks','sideboard','receiver','lantern'}
FLOOR={'oakBoard','oakShade','oakJoin','oakShadeJoin','pine','pineLight','ash','ashLight'}
WALL={'dlCrown','dlFront','dlFoot'}
def rgb(t,p):
 data=bytearray()
 for y,row in enumerate(t['rows']):
  for x,k in enumerate(row):
   ink=int(t['inks'][(y//8)*2+x//8]);n=int(k);data.extend((v<<3)|(v>>2) for v in p[ink][n*3:n*3+3])
 return bytes(data)
def main():
 ap=argparse.ArgumentParser();ap.add_argument('guide',type=Path);ap.add_argument('output',type=Path);a=ap.parse_args();g=a.guide;d=a.output;d.mkdir(exist_ok=True)
 m=json.loads((g/'manifest.json').read_text());roles=json.loads((HERE/'profiles.json').read_text());new=json.loads((HERE/'art.json').read_text())['tiles']
 src=(ROOT/'crates/crystal-assets/src/timber_interiors.rs').read_text();tiles={};pals={}
 for q in re.findall(r'include_str!\(\s*"([^"]+\.json)"',src):
  path=(ROOT/'crates/crystal-assets/src'/q).resolve()
  if not path.exists():continue
  o=json.loads(path.read_text());tiles.update(o.get('tiles',{}));pals.update(o.get('palettes',{}))
 lookup=collections.defaultdict(list)
 for base in sorted(FURN|FLOOR|WALL):
  for pn,pal in pals.items():
   try:b=rgb(tiles[base],pal)
   except (TypeError,IndexError):continue
   lookup[b].append((base,pn))
 counts={};examples=collections.defaultdict(list);actual={}
 for v in m['maps']:
  for s in v['sections']:
   name=s['map']
   if name not in roles:continue
   role=roles[name];w,h=s['width']*16,s['height']*16
   before=Image.open(g/v['day']['file']).convert('RGB');assert before.size==(w,h)
   after=before.copy();c=collections.Counter();changed=[]
   for y in range(h//16):
    for x in range(w//16):
     box=(x*16,y*16,x*16+16,y*16+16);old=before.crop(box).tobytes();matches=lookup.get(old,())
     if not matches:continue
     outputs={};families=set()
     for base,pn in matches:
      if base in FURN:key=f'hv_{base}_{role}'
      else:
       if base in FLOOR and (x==0 or y==0 or x+1==w//16 or y+1==h//16):continue
       if (x*3+y*5+(x//3)*2)%7>2:continue
       style='water' if role in ('water','garden','craft') else 'civic' if role=='civic' else 'domestic'
       key=f'hv_{base}_{style}_{(x+2*y)%3}'
      a=rgb(new[key],pals[pn])
      if a!=old:outputs[a]=base;families.add('furniture' if base in FURN else 'material')
     if len(outputs)!=1 or len(families)!=1:continue
     a,base=next(iter(outputs.items()));family=next(iter(families))
     after.paste(Image.frombytes('RGB',(16,16),a),(x*16,y*16));c[family]+=1;c[base]+=1;changed.append((x,y,base))
   if changed:
    counts[name]={'role':role,'matched_exact_cells':dict(c),'changed_pixels':sum(a!=b for a,b in zip(before.getdata(),after.getdata())),'exact_cells':changed}
    actual[name]=(before,after);examples[role].append((c['furniture'],c['material'],name))
    sheet=Image.new('RGB',(w*2,h+22),(18,25,37));sheet.paste(before,(0,22));sheet.paste(after,(w,22));draw=ImageDraw.Draw(sheet)
    draw.text((5,4),name,fill='white');draw.text((w+5,4),f'{role}: {c["furniture"]} furniture / {c["material"]} material',fill='white')
    sheet.save(d/f'{name}-compare.png')
 for role,items in examples.items():
  items.sort(reverse=True);print(role,len(items),'best',items[:3])
 print('TOTAL rooms',len(counts),'furniture rooms',sum(c['matched_exact_cells'].get('furniture',0)>0 for c in counts.values()),'furniture cells',sum(c['matched_exact_cells'].get('furniture',0)for c in counts.values()),'material cells',sum(c['matched_exact_cells'].get('material',0)for c in counts.values()))
 (d/'source-ownership.json').write_text(json.dumps(counts,indent=2))
 sheet=Image.new('RGB',(1320,1050),(18,25,37));draw=ImageDraw.Draw(sheet)
 for i,role in enumerate(('domestic','water','civic','craft','hospitality','garden')):
  if not examples[role]:continue
  name=examples[role][0][2];a,b=actual[name];x=i%2*660;y=i//2*350
  for j,im in enumerate((a,b)):
   im=im.copy();im.thumbnail((320,300),Image.Resampling.NEAREST);sheet.paste(im,(x+j*330+(320-im.width)//2,y+30))
  draw.text((x+5,y+5),f'{role}: {name}',fill='white');draw.text((x+5,y+20),'actual a670 native',fill='#A1B2C2');draw.text((x+335,y+20),'exact new source',fill='#A1B2C2')
 sheet.save(d/'six-role-native-source-comparison.png')
 # Native source magnification of complete furniture owners: three distinct
 # exact objects per room role, at original coordinate, no imagined mockups.
 zoom=Image.new('RGB',(1224,1056),(18,25,37));dz=ImageDraw.Draw(zoom)
 for i,role in enumerate(('domestic','water','civic','craft','hospitality','garden')):
  picks={}
  for _,_,name in examples[role]:
   for x,y,base in counts[name]['exact_cells']:
    if base in FURN and base not in picks:picks[base]=(name,x,y)
  for j,(base,(name,x,y)) in enumerate(list(picks.items())[:3]):
   a,b=actual[name];left=max(0,min(a.width-32,x*16-8));top=max(0,min(a.height-32,y*16-8))
   box=(left,top,left+32,top+32);sx=j*408;sy=i*176
   dz.text((sx+5,sy+4),f'{role}: {base}',fill='white')
   dz.text((sx+5,sy+16),name,fill='#A1B2C2')
   zoom.paste(a.crop(box).resize((128,128),Image.Resampling.NEAREST),(sx+5,sy+32))
   zoom.paste(b.crop(box).resize((128,128),Image.Resampling.NEAREST),(sx+141,sy+32))
   dz.text((sx+5,sy+160),'native before',fill='#A1B2C2');dz.text((sx+141,sy+160),'exact source after',fill='#A1B2C2')
 zoom.save(d/'six-role-native-furniture-detail.png')

if __name__=='__main__':main()
