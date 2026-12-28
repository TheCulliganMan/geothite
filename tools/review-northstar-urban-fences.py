"""Strict source/native neighborhood comparison for authenticated fence quadrants."""
from PIL import Image,ImageDraw,ImageOps
from pathlib import Path
import cbor2, json,re,sys
out=Path(sys.argv[1]); native=Path(sys.argv[2]);pack=Path(sys.argv[3]);data=cbor2.loads(pack.read_bytes()[22:]);files=data['runtime_files'];inv=json.loads((out/'city-bank-inventory.json').read_text());s=Path('crates/crystal-bevy/src/bevy_shell/minnesota_field_ink/urban_fences.rs').read_text()
def rows(name):return re.findall(r'"([0-3]{8})"',s.split('const '+name+':')[1].split('];')[0])
styles={'timber':[(218,173,113),(142,93,58),(69,53,46)],'iron':[(161,187,184),(87,119,123),(37,54,62)],'fair':[(247,222,173),(160,109,76),(85,57,55)]}
season={'timber':[(227,234,231),(147,113,81),(57,56,64)],'iron':[(225,238,239),(102,129,138),(38,55,69)],'fair':[(235,240,233),(161,124,101),(66,57,62)]}
def match(im,x,y,raw):
 vals={}
 for dy in range(8):
  for dx in range(8):
   z=raw[dy*8+dx];rgb=im.getpixel((x+dx,y+dy));
   if z in vals and vals[z]!=rgb:return None
   vals[z]=rgb
 return vals
cases=[('minneapolis','mn_minneapolis_city','iron'),('duluth','mn_duluth_expanded','iron'),('detroit-lakes','mn_detroit_lakes_glacier_rail','timber'),('fairgrounds','mn_state_fair_native','fair')];proof=[]
for city,bank,style in cases:
 m=files[f'data/tilesets/{bank}_metatiles.bin'];ink=files[f'gfx/tilesets/{bank}.2bpp'];foreground=json.loads(bytes(files[f'data/tilesets/{bank}_foregrounds.json']))
 for suffix in ['day','snow-day','night']:
  f=next(iter(native.glob(city+'-'+suffix+'-*.png')),None)
  if not f:
   if city=='fairgrounds': print('Fair filename missing')
   continue
  before=Image.open(f).convert('RGB');after=before.copy();pal=season[style] if suffix=='snow-day' else styles[style];pal=[(r*9//20+6,g*9//20+10,(b*12+r*3)//20+29) for r,g,b in pal] if suffix=='night' else pal; passed=[];total=0
  for block,record in inv[bank].items():
   ids=m[int(block,16)*16:int(block,16)*16+16]
   for q,base in enumerate([0,2,8,10]):
    four=[ids[j] for j in [base,base+1,base+4,base+5]]
    if four not in [[90,90,89,89],[74,6,74,6],[6,74,6,74]] or record['collision'][q]!='WALL' or any(str(g) in foreground for g in four):continue
    for _,bx,by in record['sites']:
     x=bx*32+(q%2)*16;y=by*32+(q//2)*16;total+=1;tilevals=[]
     for i,g in enumerate(four):
      if g==6:tilevals.append(None);continue
      raw=[(ink[g*16+2*dy]>>(7-dx)&1)+2*(ink[g*16+2*dy+1]>>(7-dx)&1) for dy in range(8) for dx in range(8)]
      vals=match(before,x+i%2*8,y+i//2*8,raw);tilevals.append(vals)
     if any(v is None and g!=6 for g,v in zip(four,tilevals)):continue
     passed.append((x,y))
     for i,g in enumerate(four):
      if g==6:continue
      art=rows(style.upper()+('_SIDE' if g==74 else '')); offset=(i//2)*8 if g!=74 else 0
      for dy in range(8):
       for dx in range(8):
        z=int(art[offset+dy][dx]);after.putpixel((x+i%2*8+dx,y+i//2*8+dy),tilevals[i][0] if z==0 else pal[z-1])
  print(city,suffix,len(passed),'/',total)
  if passed:
   x,y=passed[len(passed)//2];box=(max(x-48,0),max(y-42,0),min(x+88,before.width),min(y+72,before.height));proof.append((city,suffix,before.crop(box),after.crop(box)))
canvas=Image.new('RGB',(900,((len(proof)+1)//2)*178),'#132433');d=ImageDraw.Draw(canvas)
for n,(city,suf,a,b) in enumerate(proof):
 x=n%2*450;y=n//2*178;d.text((x+4,y+5),f'{city} {suf} | native before / exact source repaint',fill='white')
 for i,img in enumerate([a,b]):canvas.paste(ImageOps.contain(img,(214,150),Image.Resampling.NEAREST),(x+4+i*220,y+21))
canvas.save(out/'fences-native-before-source-after.png')

