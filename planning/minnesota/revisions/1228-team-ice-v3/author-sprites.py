from PIL import Image, ImageDraw, ImageEnhance
from pathlib import Path
from collections import deque, Counter
import json, math, sys, hashlib

ROOT=Path(__file__).resolve().parents[4]
ART=Path(__file__).resolve().parent
OUT=ROOT/'target/ice-battle-v3-review'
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
    # Five native pixel rows at the edge of the tiny capture orb are hand
    # clustered so adaptive quantization cannot erase its red/white identity.
    d=ImageDraw.Draw(im)
    def p(x,y,color): d.point((x,y),fill=color)
    def points(coords,color):
        for x,y in coords:p(x,y,color)
    def ball(cx,cy):
        for dy,row in enumerate(('..iii..','.irrri.','irllrri','iiibiii','iwwbwwi','.iwwwi.','..iii..')):
            for dx,ch in enumerate(row):
                if ch in 'irwlb':p(cx+dx-3,cy+dy-3,{'i':INK,'r':RED,'l':REDL,'w':WHITE,'b':EYE}[ch])
    if id=='mn_portrait_ice_agent':
        ball(22,21)
        points([(31,12),(34,12)],BROW);points([(31,13),(34,13)],EYE); points([(32,13),(35,13)],INK)
        points([(30,14),(33,14),(36,14)],SKIN)
        points([(29,8),(30,8),(31,8)],DARK)
        points([(29,22),(30,21),(30,23),(31,22)],GOLD)
    elif id=='mn_portrait_ice_operative':
        points([(30,5),(31,4),(32,4)],LIGHT)
        points([(30,6),(31,5)],BROW);p(31,6,EYE);p(32,6,INK);p(30,7,SKIN)
        points([(28,13),(29,12),(29,14),(30,13)],GOLD)
    elif id=='mn_portrait_ice_enforcer':
        points([(29,3),(30,3)],LIGHT);points([(30,4),(31,4)],BROW)
        p(30,5,EYE);p(31,5,INK);p(31,6,SKIN);points([(29,7),(30,7)],BROW)
        points([(28,16),(29,15),(29,17),(30,16)],GOLD)
    elif id=='mn_ice_dax':
        ball(22,7)
        points([(30,4),(33,4)],BROW);points([(30,5),(33,5)],EYE);points([(31,5),(34,5)],INK)
        points([(29,6),(32,6),(35,6)],SKIN)
        points([(30,15),(31,14),(31,16),(32,15)],GOLD)
    elif id=='mn_ice_tova':
        # Hand-drafted anime face asymmetry and a continuous radio antenna.
        points([(26,6),(29,6)],BROW);points([(26,7),(29,7)],EYE);points([(27,7),(30,7)],INK)
        p(27,9,SKIN);p(29,10,BROW);points([(25,8),(28,9)],LIGHT)
        for y in range(5,11):p(18 if y<8 else 19,y,INK)
        p(19,11,DARK);p(20,11,GOLD);p(20,12,DARK)
        points([(29,16),(30,15),(30,17),(31,16)],GOLD)
    elif id=='mn_ice_bell':
        points([(25,5),(26,5),(27,5)],BROW);p(26,6,EYE);p(27,6,INK);p(27,7,SKIN);p(26,8,BROW)
        points([(26,13),(27,12),(27,14),(28,13)],GOLD)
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
    draft=retouch(id,reduced(cutout(S.crop(box)),height,width))
    after.append(draft)
    output=encode(id,draft)
    (OUT/(id+'.json')).write_text(json.dumps(output,indent=2)+'\n')
    draft.save(OUT/(id+'.png'))
    stats.append({'id':id,'bbox':draft.getbbox(),'opaque':sum(1 for p in draft.getdata() if p[3]),'palette':len(output['palette'])-1,'sha256':hashlib.sha256(draft.tobytes()).hexdigest()})
write_sheet(before,after,OUT/'team-ice-before-after-1x.png',1)
write_sheet(before,after,OUT/'team-ice-before-after-5x.png',5)
(OUT/'sprite-receipt.json').write_text(json.dumps(stats,indent=2)+'\n')
print(json.dumps(stats,indent=2))
