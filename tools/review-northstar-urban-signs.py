"""Evaluate the exact source-authenticated native sign artwork on existing
native Guide pixels. Source preview only, not newly rendered runtime."""
from PIL import Image,ImageOps,ImageDraw
from pathlib import Path
import re,json,sys
out=Path(sys.argv[1]);source=Path(sys.argv[2]);inventory=json.loads((out/'city-bank-inventory.json').read_text())
rs=Path('crates/crystal-bevy/src/bevy_shell/minnesota_field_ink/urban_signs.rs').read_text()
def rows(name,raw=False):
 part=rs.split('const '+name+':')[1].split('= [',1)[1].split('];')[0]
 return re.findall(r'"([0-3]{16})"',part)
sign={'timber':rows('TIMBER'),'enamel':rows('ENAMEL'),'civic':rows('CIVIC'),'fair':rows('FAIR')}
raw={'timber':rows('RAW_JOHTO'),'enamel':rows('RAW_KANTO'),'civic':rows('RAW_JOHTO'),'fair':rows('RAW_JOHTO')}
assert all(len(v)==16 for v in [*sign.values(),*raw.values()])
def ink(style,season,time):
 if style=='timber':
  pal=[None,(229,198,132),(114,78,45),(42,38,36)] if not season else [None,(220,232,228),(121,93,70),(40,48,55)]
 elif style=='civic':
  pal=[None,(239,232,200),(62,125,135),(36,53,69)] if not season else [None,(230,241,238),(82,131,144),(33,52,70)]
 elif style=='fair':
  pal=[None,(252,218,144),(182,80,65),(66,50,53)] if not season else [None,(234,239,229),(175,87,77),(61,56,67)]
 else:
  pal=[None,(229,219,170),(67,116,120),(31,53,69)] if not season else [None,(224,238,237),(83,127,142),(30,51,75)]
 # Runtime Light::Night formula, for source demonstration.
 if time=='night':
  pal=[None]+[(r*9//20+6,g*9//20+10,(b*12+r*3)//20+29) for r,g,b in pal[1:]]
 return pal
def apply(im,x,y,style,season,time):
 # Compare the actual pre-edit native pixels to the complete canonical
 # 2bpp shape, independently palette-mapped for each source 8px tile.
 ground=[]
 for j in range(2):
  for i in range(2):
   values={}
   for dy in range(8):
    for dx in range(8):
     z=int(raw[style][j*8+dy][i*8+dx])
     rgb=im.getpixel((x+i*8+dx,y+j*8+dy))
     if z in values and values[z]!=rgb:return False
     values[z]=rgb
   ground.append(values[0])
 pal=ink(style,season,time)
 for dy,r in enumerate(sign[style]):
  for dx,n in enumerate(r):
   q=int(n)
   im.putpixel((x+dx,y+dy),ground[dy//8*2+dx//8] if q==0 else pal[q])
 return True
specs=[('winona','johto_glacier_rail','45',0,'timber'),('st-paul','kanto_glacier_rail','79',3,'enamel'),('minneapolis','mn_minneapolis_city','45',0,'civic')]
proof=[]
for city,bank,bid,q,style in specs:
 sites=inventory[bank][bid]['sites']
 for suffix,season,time in [('day',False,'day'),('snow-day',True,'day'),('night',False,'night')]:
  f=next(iter(source.glob(city+'-'+suffix+'-*.png')),None)
  if not f:continue
  before=Image.open(f).convert('RGB');after=before.copy();passed=[]
  for _,x,z in sites:
   lx=x*32+q%2*16;ly=z*32+q//2*16
   if apply(after,lx,ly,style,season,time):passed.append((lx,ly))
  print(city,suffix,len(passed),'/',len(sites))
  if passed:
   # Show the same actual player-scale native neighborhood rather than
   # an isolated fake enlarged sign. No map pixels outside sign changed.
   x,y=passed[0];box=(max(x-36,0),max(y-33,0),min(x+52,before.width),min(y+48,before.height))
   proof.append((city,suffix,before.crop(box),after.crop(box)))
   if suffix=='day':after.save(out/f'{city}-signs-source-preview.png')
n=len(proof);canvas=Image.new('RGB',(920,((n+2)//3)*256),'#152330');d=ImageDraw.Draw(canvas)
for i,(city,suf,a,b) in enumerate(proof):
 x=i%3*306;y=i//3*256;d.text((x+4,y+4),city+' '+suf+' | native before / source after',fill='white')
 for j,img in enumerate([a,b]):
  img=ImageOps.contain(img,(146,220),Image.Resampling.NEAREST);canvas.paste(img,(x+5+j*150,y+23))
canvas.save(out/'signs-native-before-source-after.png')

