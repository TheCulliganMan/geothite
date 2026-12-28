from PIL import Image,ImageDraw,ImageOps
import sys
from pathlib import Path
import re,json
root=Path(sys.argv[1]);native=Path(sys.argv[2]);inv=json.loads((root/'city-bank-inventory.json').read_text());s=Path('crates/crystal-bevy/src/bevy_shell/minnesota_field_ink/urban_benches.rs').read_text(encoding='utf-8-sig');raw=re.findall(r'"([0-3]{32})"',s.split('const RAW:')[1].split('];')[0]);assert len(raw)==32
# Strict reference matching per 8px; same palette index0 and source
# pixel function copied exactly from current Rust match ranges.
# A raw fully opaque 8px patch cannot expose ink0 on the rendered proof;
# use the adjacent bench tile ground when needed. Native preserves its own
# per-cell palette0 directly. This is a source preview, not a new native frame.
def pixel(style,x,y):
 if style=='city':
  if 3<=x<=28 and y in (1,7) or x in (2,29) and 2<=y<=6:return 3
  if 3<=x<=28 and y in (2,5):return 1
  if 3<=x<=28 and y in (3,6):return 2
  if x in (1,30) and 7<=y<=12 or x in (2,29) and 8<=y<=11:return 3
  if 3<=x<=28 and y==9:return 1
  if 3<=x<=28 and y in (10,11):return 2
  if 2<=x<=29 and y==12 or x in (4,27) and y in (4,8) or x in (3,28) and 13<=y<=14 or (2<=x<=4 or 27<=x<=29) and y==15:return 3
 else:
  if 2<=x<=29 and y in (1,8) or x in (2,29) and 2<=y<=7:return 3
  if 3<=x<=28 and y in (2,5):return 1
  if 3<=x<=28 and y in (3,6):return 2
  if x in (3,28) and y in (4,7) or 1<=x<=30 and y==9:return 3
  if 2<=x<=29 and y==10:return 1
  if 2<=x<=29 and y in (11,12):return 2
  if 1<=x<=30 and y==13 or (4<=x<=6 or 25<=x<=27) and 14<=y<=15:return 3
 return 0
proof=[]
for slug,bank,bid,sty in [('minneapolis','mn_minneapolis_city','8e','city'),('fairgrounds','mn_state_fair_native','86','fair')]:
 for suf in ['day','snow-day','night']:
  im=Image.open(next(native.glob(slug+'-'+suf+'-*.png'))).convert('RGB');after=im.copy();sites=inv[bank][bid]['sites'];pal=([(226,235,228),(130,110,88),(40,52,62)] if suf=='snow-day' else [(196,166,119),(126,103,77),(39,51,54)]) if sty=='city' else ([(234,239,229),(163,121,85),(66,53,59)] if suf=='snow-day' else [(240,181,108),(168,101,62),(72,49,48)]);pal=[(r*9//20+6,g*9//20+10,(b*12+r*3)//20+29)for r,g,b in pal] if suf=='night' else pal; passed=[]
  for _,bx,by in sites:
   x=bx*32;y=by*32;vals=[]
   for i in range(8):
    v={};valid=True
    for k in range(64):
     dx=i%4*8+k%8;dy=i//4*8+k//8;z=int(raw[dy][dx]);rgb=im.getpixel((x+dx,y+dy))
     if z in v and v[z]!=rgb:valid=False;break
     v[z]=rgb
    vals.append(v if valid else None)
   if not all(v is not None for v in vals):continue
   passed.append((x,y))
   for dy in range(16):
    for dx in range(32):
     z=pixel(sty,dx,dy);after.putpixel((x+dx,y+dy),vals[dy//8*4+dx//8].get(0, next(v[0] for v in vals if 0 in v)) if z==0 else pal[z-1])
  print(slug,suf,len(passed),'/',len(sites))
  if passed:
   x,y=passed[0];box=(max(x-35,0),max(y-36,0),min(im.width,x+98),min(im.height,y+65));proof.append((slug,suf,im.crop(box),after.crop(box)))
sheet=Image.new('RGB',(900,((len(proof)+1)//2)*166),'#142432');d=ImageDraw.Draw(sheet)
for i,(slug,suf,a,b) in enumerate(proof):
 x=i%2*450;y=i//2*166;d.text((x+8,y+4),slug+' '+suf+' | native before / source after',fill='white');sheet.paste(ImageOps.contain(a,(212,142),Image.Resampling.NEAREST),(x+8,y+21));sheet.paste(ImageOps.contain(b,(212,142),Image.Resampling.NEAREST),(x+226,y+21))
sheet.save(root/'benches-native-before-source-after.png')
