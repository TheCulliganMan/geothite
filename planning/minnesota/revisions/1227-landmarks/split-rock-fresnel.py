"""Original Split Rock optical assembly, authored into the existing 4x4
blocked lens footprint. No new floor, warp, object or palette address.
Deterministic 2bpp and native 8px-quadrant inks; standard library only.
"""
from pathlib import Path
import json,math,struct,zlib,argparse
HERE=Path(__file__).resolve().parent
PLAN=HERE/'rooms.json'; ART=HERE/'room-art.json'; ROOM='MnR11SplitRockLighthouseLantern'; PAL='lmSplitRockKeepersDesign'
class Optic:
    def __init__(self):
        self.p=[[1]*64 for _ in range(64)];self.ink=[[5]*8 for _ in range(8)]
        for y in range(64):
            for x in range(64):
                if y%8==0:self.p[y][x]=2
                elif (x+(y//8)%2*8)%16==0:self.p[y][x]=2
    def palette(self,x,y,w,h,v):
        for yy in range(y//8,(y+h)//8):
            for xx in range(x//8,(x+w)//8):self.ink[yy][xx]=v
    def px(self,x,y,v):
        if 0<=x<64 and 0<=y<64:self.p[y][x]=v
    def rect(self,x,y,w,h,v):
        for yy in range(y,y+h):
            for xx in range(x,x+w):self.px(xx,yy,v)
    def line(self,x,y,xx,yy,v):
        dx=abs(xx-x);sx=1 if x<xx else -1;dy=-abs(yy-y);sy=1 if y<yy else -1;err=dx+dy
        while True:
            self.px(x,y,v)
            if (x,y)==(xx,yy):break
            i=2*err
            if i>=dy:err+=dy;x+=sx
            if i<=dx:err+=dx;y+=sy
    def ellipse(self,cx,cy,rx,ry,v):
        for y in range(cy-ry,cy+ry+1):
            for x in range(cx-rx,cx+rx+1):
                if ((x-cx)/rx)**2+((y-cy)/ry)**2<=1:self.px(x,y,v)
    def ring(self,cx,cy,rx,ry,v,t=1):
        for y in range(cy-ry,cy+ry+1):
            for x in range(cx-rx,cx+rx+1):
                d=((x-cx)/rx)**2+((y-cy)/ry)**2
                if d<=1 and ((x-cx)/max(1,rx-t))**2+((y-cy)/max(1,ry-t))**2>=1:self.px(x,y,v)
    def tile(self,x,y):
        return {'inks':''.join(str(self.ink[y//8+i][x//8+j])for i in range(2)for j in range(2)),
            'rows':[''.join(map(str,row[x:x+16])) for row in self.p[y:y+16]]}

def draw():
    c=Optic()
    # Floor-shadow / huge cast pedestal exactly inside the installed obstacle.
    c.ellipse(32,53,29,10,3)
    c.palette(8,40,48,24,4);c.ellipse(32,52,27,9,3);c.ellipse(32,49,26,8,2);c.ring(32,49,26,8,0,2)
    c.rect(14,47,36,8,2);c.ellipse(32,54,20,7,3);c.ellipse(32,53,18,6,2)
    # Retaining bolts, driving-ring teeth and the off-axis hand-crank housing.
    for x,y in [(8,49),(14,56),(25,59),(39,59),(51,56),(56,49)]:c.ellipse(x,y,2,1,0)
    c.rect(25,47,14,10,3);c.rect(27,48,10,8,1);c.ring(32,52,4,4,0,1)
    for i in range(8):
        a=i*math.pi/4;x=round(32+4*math.cos(a));y=round(52+4*math.sin(a));c.rect(x,y,2,2,0)
    c.rect(48,47,7,6,3);c.rect(49,49,6,2,0);c.rect(54,44,2,7,3);c.rect(55,44,4,2,1)
    # Cylindrical bronze frame, lens basket top and lower collars.
    c.palette(8,0,48,48,4);c.ellipse(32,11,24,9,3);c.ellipse(32,10,22,7,2);c.ring(32,10,22,7,0,2)
    c.rect(9,11,46,31,3);c.rect(11,13,42,28,2);c.ellipse(32,42,24,7,3);c.ellipse(32,40,22,6,1)
    c.ring(32,42,23,6,0,2)
    # Multi-sided prismatic optical chamber, broad side lenses both visible.
    c.palette(8,16,48,24,7);c.palette(16,8,32,8,7)
    c.ellipse(32,13,18,5,3);c.ellipse(32,13,16,4,1);c.ring(32,13,16,4,0,1)
    c.rect(12,16,40,23,2);c.rect(13,17,38,20,1)
    c.rect(13,18,10,19,2);c.rect(41,18,10,19,2)
    # Horizontal curved annular prism steps, bright glints and dark edges.
    for y in (18,22,26,30,34,38):
        for x in range(12,52):
            z=round(2*(1-((x-32)/20)**2));c.px(x,y+z,0);c.px(x,y+z+1,3)
    # Wide central bull's-eye lens catches a real warm lamp behind it.
    c.ellipse(32,27,13,13,3);c.ellipse(32,27,12,12,1);c.ring(32,27,11,11,0,2)
    c.ring(32,27,8,9,2,1);c.ellipse(32,27,6,7,0);c.ellipse(32,26,3,4,1)
    c.line(28,21,34,21,0);c.line(26,23,26,30,0);c.px(35,30,3)
    # Vertical bronze mullions and glints define visible facet boundaries.
    c.palette(8,16,8,24,6);c.palette(48,16,8,24,6)
    for x in (12,22,41,51):
        c.line(x,15,x,40,3);c.line(x+1,16,x+1,39,0 if x in (12,51) else 2)
    c.palette(8,40,48,8,4);c.ellipse(32,43,23,5,3);c.ring(32,42,23,5,0,1);c.line(13,43,50,43,1)
    # Top crown and central vent; clear steel ribs and fastener cap.
    c.palette(16,0,32,8,4);c.ellipse(32,6,12,5,3);c.ellipse(32,5,10,4,1);c.ring(32,5,10,4,0,1)
    c.rect(29,1,6,4,3);c.rect(30,1,4,1,0);c.rect(31,0,2,2,2)
    return c

def layer(a,m):
    c=draw();w=m['width']*2
    for y in range(4):
        for x in range(4):
            key=f'lmSplitRockFresnelOptic{y}_{x}';a['tiles'][key]=c.tile(x*16,y*16);m['draw'][(4+y)*w+6+x]=f'{key}|{PAL}'
    return c

def png(path,c,pal):
    def chunk(k,d):return struct.pack('>I',len(d))+k+d+struct.pack('>I',zlib.crc32(k+d)&0xffffffff)
    scale=4;raw=bytearray()
    for y in range(64*scale):
        raw.append(0)
        for x in range(64*scale):
            xx,yy=x//scale,y//scale;v=c.p[yy][xx];p=pal[c.ink[yy//8][xx//8]][v*3:v*3+3];raw.extend((n<<3)|(n>>2) for n in p)
    path.write_bytes(b'\x89PNG\r\n\x1a\n'+chunk(b'IHDR',struct.pack('>IIBBBBB',64*scale,64*scale,8,2,0,0,0))+chunk(b'IDAT',zlib.compress(raw,9))+chunk(b'IEND',b''))

if __name__=='__main__':
    p=argparse.ArgumentParser();p.add_argument('--preview',type=Path);args=p.parse_args()
    a=json.loads(ART.read_text(encoding='utf-8'));m=json.loads(PLAN.read_text(encoding='utf-8'));room=next(x for x in m if x['id']==ROOM);c=layer(a,room)
    ART.write_text(json.dumps(a,indent=1)+'\n',encoding='utf-8');PLAN.write_text(json.dumps(m,indent=1)+'\n',encoding='utf-8')
    if args.preview:png(args.preview,c,a['palettes'][PAL])
