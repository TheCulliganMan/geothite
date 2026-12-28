from PIL import Image, ImageDraw, ImageEnhance
from pathlib import Path
from collections import deque, Counter
import json, math, sys, hashlib

ROOT=Path(r'D:\Geothite-20261211\1228-ice-battle-v3')
ART=Path(r'C:\Users\rrcul\northstar-art-review-20261228')
OUT=ROOT/'target/ice-slip-v4-review'
OUT.mkdir(parents=True,exist_ok=True)
S=Image.open(ART/'team-ice-concept.png').convert('RGB')
assert S.size==(1536,1024), S.size
roles=[
 ('mn_portrait_ice_agent','planning/minnesota/npcs/northstar-v03/portraits/mn_portrait_ice_agent.json',0,0,49,50),
 ('mn_portrait_ice_operative','planning/minnesota/npcs/northstar-v03/portraits/mn_portrait_ice_operative.json',1,0,53,50),
 ('mn_portrait_ice_enforcer','planning/minnesota/npcs/northstar-v03/portraits/mn_portrait_ice_enforcer.json',2,0,53,50),
 ('mn_ice_dax','crates/crystal-assets/src/ice_broadcast/crew/redesign/dax.json',0,1,53,52),
 ('mn_ice_tova','crates/crystal-assets/src/ice_broadcast/crew/redesign/tova.json',1,1,52,50),
 ('mn_ice_bell','crates/crystal-assets/src/ice_broadcast/crew/redesign/bell.json',2,1,53,52),
]
ALPH='0123456789abcdefghijklmnopqrstuvwxyz'
def decode(data):
    pal=[tuple(bytes.fromhex(p[1:]))+(255,) for p in data['palette']]
    return Image.frombytes('RGBA',(56,56),bytes(c for row in data['battle_rows'] for i in row for c in ((0,0,0,0) if i=='.' else pal[int(i,36)])))

def cutout(img):
    # Background matte keyed only from connected cream border. Internal white orb,
    # eye highlights and blond hair remain intact because they are inside ink outlines.
    w,h=img.size; pix=img.load(); mask=Image.new('L',(w,h),255); m=mask.load();
    def background(x,y):
        r,g,b=pix[x,y]; return r>221 and g>210 and b>189 and max(r,g,b)-min(r,g,b)<53
    q=deque()
    for x in range(w):
        for y in (0,h-1):
            if background(x,y) and m[x,y]:m[x,y]=0;q.append((x,y))
    for y in range(h):
        for x in (0,w-1):
            if background(x,y) and m[x,y]:m[x,y]=0;q.append((x,y))
    while q:
        x,y=q.popleft()
        for a,b in ((x+1,y),(x-1,y),(x,y+1),(x,y-1)):
            if 0<=a<w and 0<=b<h and m[a,b] and background(a,b):m[a,b]=0;q.append((a,b))
    rgba=img.convert('RGBA');rgba.putalpha(mask)
    return rgba.crop(mask.getbbox())

def reduced(img,height,width,colors=21):
    scale=min(height/img.height,width/img.width)
    w,h=round(img.width*scale),round(img.height*scale)
    # Native pixel grid; antialias used only during resolution conversion. Final
    # alpha is one bit, opaque colors are integer indexed, no dithering or halos.
    im=img.resize((w,h),Image.Resampling.LANCZOS)
    rgba=list(im.getdata()); opaque=[(r,g,b) for r,g,b,a in rgba if a>=135]
    # Deliberate lifted contrast in coat crease and face without adding artificial hue.
    def grade(c):
        r,g,b=c; y=.299*r+.587*g+.114*b
        f=1.10 if y<145 else 1.04
        z=110+(y-110)*f
        return tuple(max(0,min(255,round(z+(v-y)*1.07))) for v in (r,g,b))
    graded=[grade(c) for c in opaque]
    sample=Image.new('RGB',(len(graded),1));sample.putdata(graded)
    indexed=sample.quantize(colors=colors,method=Image.Quantize.MEDIANCUT,dither=Image.Dither.NONE).convert('RGB')
    it=iter(indexed.getdata()); result=Image.new('RGBA',(w,h));result.putdata([next(it)+(255,) if a>=135 else (0,0,0,0) for r,g,b,a in rgba])
    canvas=Image.new('RGBA',(56,56));canvas.alpha_composite(result,((56-w)//2,54-h))
    return canvas

INK='#201d24'; BROW='#392a29'; SKIN='#c69571'; LIGHT='#f5d8ad'
EYE='#fff0d2'; RED='#c83e30'; REDL='#f88b66'; WHITE='#e5e4d6'; DARK='#35343c'; GOLD='#d0ac63'
def retouch(id,im):
    # Explicit cartoon expressions, not generic cool or threatening eyes.
    d=ImageDraw.Draw(im)
    def p(x,y,c): d.point((x,y),fill=c)
    def eye(x,y):
        for dy,row in enumerate(('www','www','www')):
            for dx,ch in enumerate(row): p(x+dx-1,y+dy-1,INK if ch=='i' else EYE)
        p(x+1,y,INK)
    def mouth(x,y):
        for dy,row in enumerate(('iiii','irri','iwwi','iiii')):
            for dx,ch in enumerate(row): p(x+dx-1,y+dy-1,{'i':INK,'r':'#a84b42','w':'#e18a70'}[ch])
    def ball(cx,cy):
        for dy,row in enumerate(('..iii..','.irrri.','irllrri','iiibiii','iwwbwwi','.iwwwi.','..iii..')):
            for dx,ch in enumerate(row):
                if ch in 'irwlb':p(cx+dx-3,cy+dy-3,{'i':INK,'r':RED,'l':REDL,'w':WHITE,'b':EYE}[ch])
    specs={
      'mn_portrait_ice_agent':((17,19),(20,18),None),
      'mn_portrait_ice_operative':((15,28),(19,28),(17,31)),
      'mn_portrait_ice_enforcer':((15,23),(19,22),(17,27)),
      'mn_ice_dax':((15,11),(18,10),(16,14)),
      'mn_ice_tova':((17,12),(20,12),(19,15)),
      'mn_ice_bell':((14,26),(19,25),(18,29))}
    e1,e2,m=specs[id];eye(*e1);eye(*e2)
    if m:mouth(*m)
    if id=='mn_ice_dax':ball(8,39)
    # Existing comic surprise/droplet accents are intentional detached ink.
    # Make them legible at 1x without creating new floating flecks. Components
    # above the head which are not the radio/ball get an icy light/dark finish.
    pts={(x,y) for y in range(56) for x in range(56) if im.getpixel((x,y))[3]}
    comps=[]
    while pts:
        q=[pts.pop()];comp=set(q)
        while q:
            x,y=q.pop(); near={(x+dx,y+dy) for dx in [-1,0,1] for dy in [-1,0,1]}&pts
            pts-=near;q.extend(near);comp|=near
        comps.append(comp)
    comps.sort(key=len,reverse=True)
    x1,y1=min(x for x,y in comps[0]),min(y for x,y in comps[0])
    for comp in comps[1:]:
        # Tiny clusters are deliberate panic markers, not the dropped props.
        if len(comp)<=12:
            # dark border plus pale center depending on position, readable at 1x.
            for x,y in comp:p(x,y,'#9bc9d8' if (x+y)%3 else INK)
    return im

def encode(id,img):
    colors=[(255,255,255,0)]; rows=[]
    for y in range(56):
        rw=[]
        for x in range(56):
            q=img.getpixel((x,y))
            if not q[3]:rw.append('.');continue
            if q not in colors:colors.append(q)
            assert len(colors)<=36
            rw.append(ALPH[colors.index(q)])
        rows.append(''.join(rw))
    return {'id':id,'palette':['#%02x%02x%02x'%c[:3] for c in colors],'battle_rows':rows}

def write_sheet(before,after,path,scale):
    w,h=56*6,56*2; canvas=Image.new('RGBA',(w,h),(18,28,42,255))
    for i,(a,b) in enumerate(zip(before,after)):
        canvas.alpha_composite(a,(i*56,0));canvas.alpha_composite(b,(i*56,56))
    canvas.resize((w*scale,h*scale),Image.Resampling.NEAREST).convert('RGB').save(path)

before=[];after=[]; stats=[]
for id,rel,col,row,height,width in roles:
    original=json.loads((ROOT/rel).read_text()); assert original['id']==id,(id,original['id'])
    before.append(decode(original))
    box=(col*512,row*512,(col+1)*512,(row+1)*512)
    draft=retouch(id,reduced(cutout(S.crop(box)),52,52,colors=21))
    after.append(draft)
    output=encode(id,draft)
    (OUT/(id+'.json')).write_text(json.dumps(output,indent=2)+'\n')
    draft.save(OUT/(id+'.png'))
    stats.append({'id':id,'bbox':draft.getbbox(),'opaque':sum(1 for p in draft.getdata() if p[3]),'palette':len(output['palette'])-1,'sha256':hashlib.sha256(draft.tobytes()).hexdigest()})
write_sheet(before,after,OUT/'team-ice-before-after-1x.png',1)
write_sheet(before,after,OUT/'team-ice-before-after-5x.png',5)
(OUT/'sprite-receipt.json').write_text(json.dumps(stats,indent=2)+'\n')
print(json.dumps(stats,indent=2))
