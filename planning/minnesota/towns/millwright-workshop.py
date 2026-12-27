"""Original 16px Northstar Millwright Hall drawings; standard-library only.

Keep the installed 12x10 collision mask, door, resident and old model event.
New signs append to the existing BGEVENT_READ list. Art is four colors per
8px quadrant in the existing northWorkshop palette (actual runtime format).
"""
from pathlib import Path
import json, math, struct, zlib, argparse

HERE=Path(__file__).resolve().parent
ART=HERE.parent/'revisions/rooms-v01/northern-districts.json'
PLAN=HERE/'northern-districts.json'

class Canvas:
    def __init__(self,w,h,ink=1,base=2):
        self.w,self.h=w,h; self.p=[[base]*w for _ in range(h)]
        self.ink=[[ink]*(w//8) for _ in range(h//8)]
    def palette(self,x,y,w,h,n):
        for yy in range(y//8,(y+h)//8):
            for xx in range(x//8,(x+w)//8): self.ink[yy][xx]=n
    def px(self,x,y,v):
        if 0<=x<self.w and 0<=y<self.h:self.p[y][x]=v
    def rect(self,x,y,w,h,v):
        for yy in range(y,y+h):
            for xx in range(x,x+w):self.px(xx,yy,v)
    def line(self,x0,y0,x1,y1,v):
        dx=abs(x1-x0);sx=1 if x0<x1 else -1;dy=-abs(y1-y0);sy=1 if y0<y1 else -1;err=dx+dy
        while True:
            self.px(x0,y0,v)
            if (x0,y0)==(x1,y1):break
            k=2*err
            if k>=dy:err+=dy;x0+=sx
            if k<=dx:err+=dx;y0+=sy
    def ring(self,cx,cy,r,v,th=1):
        for y in range(cy-r,cy+r+1):
            for x in range(cx-r,cx+r+1):
                d=(x-cx)**2+(y-cy)**2
                if (r-th)**2<=d<=r*r:self.px(x,y,v)
    def disc(self,cx,cy,r,v):
        for y in range(cy-r,cy+r+1):
            for x in range(cx-r,cx+r+1):
                if (x-cx)**2+(y-cy)**2<=r*r:self.px(x,y,v)
    def tile(self,x,y):
        return {'inks':''.join(str(self.ink[y//8+i][x//8+j]) for i in range(2) for j in range(2)),
                'rows':[''.join(map(str,row[x:x+16])) for row in self.p[y:y+16]]}

FONT={'H':['101','101','111','101','101'],'A':['010','101','111','101','101'],'C':['011','100','100','100','011'],'E':['111','100','110','100','111'],'G':['011','100','101','101','011'],'I':['111','010','010','010','111'],'K':['101','101','110','101','101'],'L':['100','100','100','100','111'],'M':['101','111','111','101','101'],'O':['010','101','101','101','010'],'R':['110','101','110','101','101'],'S':['011','100','010','001','110'],'T':['111','010','010','010','010'],'W':['101','101','111','111','101'],'B':['110','101','110','101','110'],'N':['101','111','111','111','101'],'D':['110','101','101','101','110'],'U':['101','101','101','101','111'],'P':['110','101','110','100','100'],'F':['111','100','110','100','100'],' ':['000']*5}
def letters(c,x,y,text,v=0,scale=1):
    for i,ch in enumerate(text):
        for yy,row in enumerate(FONT[ch]):
            for xx,bit in enumerate(row):
                if bit=='1':c.rect(x+i*4*scale+xx*scale,y+yy*scale,scale,scale,v)

def cabinet(w=32,h=32):
    c=Canvas(w,h,1,2)
    c.rect(0,0,w,3,3);c.rect(1,3,w-2,1,0);c.rect(1,4,w-2,18,1)
    c.rect(0,21,w,4,3);c.rect(2,22,w-4,1,0);c.rect(2,25,w-4,4,2)
    c.rect(1,25,2,6,3);c.rect(w-3,25,2,6,3);c.rect(0,31,w,1,3)
    return c

def wheel():
    c=cabinet(64);c.palette(0,0,32,24,1);c.palette(32,0,32,24,6);c.palette(0,24,64,8,4)
    # Elevated channel entrance, wood spokes and brass axle. Dark open center
    # shows mechanical silhouette, not a painted circle on a signboard.
    c.rect(3,5,27,19,3);c.rect(4,6,25,17,2)
    c.disc(16,14,11,3);c.disc(16,14,9,1);c.disc(16,14,6,3);c.ring(16,14,10,0,2)
    for i in range(8):
        a=i*math.pi/4; ex=round(16+10*math.cos(a));ey=round(14+10*math.sin(a))
        c.line(16,14,ex,ey,1);c.line(17,14,ex+1,ey,2)
        c.rect(ex-1,ey-1,3,3,2);c.px(ex-1,ey-1,0)
    c.disc(16,14,4,3);c.disc(16,14,3,0);c.rect(15,13,3,3,2)
    # Shaft, bearing collar and grease port physically continuous into gate.
    c.rect(21,12,24,4,3);c.rect(22,12,22,1,0);c.rect(22,13,22,2,1)
    c.rect(29,10,4,8,3);c.rect(30,11,2,6,0);c.rect(31,8,1,3,0)
    # Model sluice: two guide rails, hand screw, raised board, clear outlet.
    c.rect(39,8,21,15,3);c.rect(40,9,19,13,2)
    c.rect(42,5,3,18,3);c.rect(43,5,1,18,0);c.rect(53,5,3,18,3);c.rect(54,5,1,18,0)
    c.rect(47,3,3,12,3);c.rect(48,4,1,11,0);c.rect(44,3,9,2,0)
    c.rect(45,10,8,7,3);c.rect(46,11,6,5,1);c.line(46,11,51,11,0)
    c.rect(45,19,8,3,0);c.rect(46,20,6,2,1)
    # The water trough is an obvious continuous channel with downstream arrows.
    c.rect(2,24,60,7,3);c.rect(3,25,58,5,2);c.rect(4,25,56,1,1)
    for x in (5,22,39,52):
        c.line(x,27,x+5,27,0);c.line(x+3,26,x+5,27,0);c.line(x+3,28,x+5,27,0)
    return c

def precision():
    c=cabinet();c.palette(0,0,16,16,6);c.palette(16,0,16,16,4)
    # Dial and its red/neutral pressure arc, copper line to test manifold.
    c.disc(8,10,6,3);c.disc(8,10,5,0);c.ring(8,10,4,2)
    c.line(8,10,11,7,3);c.px(8,10,2);c.rect(6,16,4,4,3)
    c.rect(3,19,17,2,3);c.rect(18,10,3,10,2);c.rect(22,7,7,12,3)
    c.rect(23,8,5,6,0);c.line(24,11,27,10,2);c.rect(24,16,3,2,1)
    c.rect(3,25,12,4,3);c.rect(17,25,12,4,3);c.rect(6,26,5,1,0);c.rect(20,26,5,1,0)
    return c

def repair():
    c=cabinet();c.palette(0,0,16,16,6);c.palette(16,0,16,16,1)
    # Vice, file and precision calipers on actual benchtop; fastener tray.
    c.rect(4,7,11,7,3);c.rect(5,8,9,3,0);c.rect(5,11,7,2,2)
    c.rect(8,13,3,5,3);c.rect(5,17,8,2,3);c.rect(11,10,5,2,1)
    c.line(15,5,15,15,0);c.line(15,5,19,5,0);c.line(15,15,19,15,0);c.line(18,5,18,11,3)
    c.rect(23,6,5,12,3);c.rect(24,7,3,9,0)
    for y in (8,10,12,14):c.px(25,y,2)
    c.rect(17,17,11,3,3);c.line(18,18,27,18,0)
    c.rect(3,25,26,5,2);c.line(4,25,28,25,0);c.rect(12,27,8,1,3)
    return c

def spares():
    c=cabinet();c.palette(0,0,16,16,6);c.palette(16,0,16,16,5)
    for cx,cy in [(8,10),(16,12)]:
        c.disc(cx,cy,5,3);c.ring(cx,cy,4,0,2);c.disc(cx,cy,2,3)
        for ex,ey in [(cx-5,cy),(cx+5,cy),(cx,cy-5),(cx,cy+5)]:c.rect(ex-1,ey-1,3,3,2)
    c.rect(23,5,6,14,3);c.rect(24,6,4,3,0);c.rect(24,10,4,8,1);c.line(24,12,27,12,3)
    c.rect(3,25,12,4,3);c.rect(17,25,12,4,3);c.rect(7,26,3,1,0);c.rect(21,26,3,1,0)
    return c

def wall():
    c=Canvas(192,32,0,1)
    c.rect(0,0,192,4,3);c.rect(0,4,192,2,0);c.rect(0,27,192,3,3);c.rect(0,30,192,1,0);c.rect(0,31,192,1,3)
    for y in (7,17):
        c.line(0,y,191,y,2)
        for x in range((y//10)*8,192,16):c.line(x,y,x,y+9,2)
    c.palette(16,8,40,16,6);c.rect(17,8,38,17,3);c.rect(18,9,36,14,2)
    for y in (11,15,19):
        for x in range(20,53,4):c.px(x,y,3)
    # Hanging wrench, double-ended caliper, saw and handle.
    c.line(23,11,23,21,0);c.line(20,12,26,12,0);c.line(20,11,20,13,1);c.line(26,11,26,13,1)
    c.line(31,11,36,20,0);c.line(34,11,31,20,0);c.rect(32,10,2,2,1)
    c.line(40,12,49,16,0);c.line(40,12,40,19,0);c.line(40,19,49,16,0)
    for x in range(41,48,2):c.px(x,19-(x-41)//2,3)
    c.palette(64,0,64,24,1);c.rect(62,8,68,16,3);c.rect(64,9,64,14,0);c.rect(65,10,62,12,2)
    letters(c,78,14,'MILLWORKS',0,1)
    c.palette(144,8,32,16,5);c.rect(145,8,30,17,3);c.rect(146,9,28,15,0)
    letters(c,149,11,'SHOP',3);c.line(149,18,171,18,2);letters(c,149,19,'TOOLS',3)
    return c

def mat(width):
    c=Canvas(width,16,6,2)
    # Flat rubber anti-slip floor; no raised border or object silhouette.
    c.rect(0,0,width,16,1);c.rect(1,1,width-2,14,2)
    c.line(1,1,width-2,1,3);c.line(1,14,width-2,14,3)
    for y in (4,7,10,12):
        for x in range(3+(y%2)*2,width-3,4):c.px(x,y,1)
    return c


def install(art, plan):
    m=next(x for x in plan if x['name']=='MnGrandRapidsMillwrightHall'); old=[r.split() for r in m['rows']]
    out=[r.copy() for r in old]
    def place(c,x,y,stem,old_names=None):
        for yy in range(c.h//16):
            for xx in range(c.w//16):
                name=old_names[yy][xx] if old_names else f'{stem}{yy}_{xx}'
                art['tiles'][name]=c.tile(xx*16,yy*16);out[y+yy][x+xx]=name
    place(wheel(),2,2,'districtMillModel', [['northMillA','northMillB','districtMillSluiceA','districtMillSluiceB'],['northMillC','northMillD','districtMillSluiceC','districtMillSluiceD']])
    place(precision(),8,2,'districtMillPressure')
    place(repair(),2,6,'districtMillRepair',[['districtBenchA','districtBenchB'],['districtBenchC','districtBenchD']])
    place(spares(),8,6,'districtMillSpare')
    place(wall(),0,0,'districtMillBack')
    for x,y,w,stem in [(2,4,64,'districtMillMatModel'),(8,4,32,'districtMillMatGauge'),(2,5,32,'districtMillMatBench'),(8,5,32,'districtMillMatSpare')]:
        place(mat(w),x,y,stem)
        for xx in range(w//16):out[y][x+xx]='.'+out[y][x+xx]
    assert all(a.startswith('.')==b.startswith('.') for rr,ss in zip(old,out) for a,b in zip(rr,ss)), 'original collision must be unchanged'
    m['rows']=[' '.join(r) for r in out]
    m['signs']=[
        {'at':[2,3],'pages':[['WATERWHEEL MODEL'],['The axle is dry.','Grease it first.'],['Then open the','sluice downstream.']]},
        {'at':[4,3],'pages':[['SLUICE MODEL'],['Raise the gate.','Let water flow.'],['Blocking the','outlet is wrong.']]},
        {'at':[2,6],'pages':[['SERVICE BENCH'],['When the wheel','turns, we can tune'],['a lost move for','500. Ask inside.']]},
    ]


def png(path,rgb,w,h):
    def chunk(k,data):return struct.pack('>I',len(data))+k+data+struct.pack('>I',zlib.crc32(k+data)&0xffffffff)
    raw=b''.join(b'\x00'+bytes(rgb[y*w*3:(y+1)*w*3]) for y in range(h))
    path.write_bytes(b'\x89PNG\r\n\x1a\n'+chunk(b'IHDR',struct.pack('>IIBBBBB',w,h,8,2,0,0,0))+chunk(b'IDAT',zlib.compress(raw,9))+chunk(b'IEND',b''))

def preview(path,m,local):
    tiles={};palettes={}
    for f in sorted(ART.parent.glob('*.json')):
        a=json.loads(f.read_text(encoding='utf-8'));tiles.update(a.get('tiles',{}));palettes.update(a.get('palettes',{}))
    tiles.update(local['tiles']);palettes.update(local['palettes']);p=palettes[m['palette']]
    w,h=192,160;buf=[0]*(w*h*3)
    for y,row in enumerate(m['rows']):
        for x,name in enumerate(row.split()):
            name=m['floor'][(x+y)%2] if name=='.' else name.lstrip('.')
            t=tiles[name]
            for yy,rr in enumerate(t['rows']):
                for xx,v in enumerate(rr):
                    ink=int(t['inks'][(yy//8)*2+xx//8]);rgb=p[ink][int(v)*3:int(v)*3+3];i=((y*16+yy)*w+x*16+xx)*3;buf[i:i+3]=[(n<<3)|(n>>2) for n in rgb]
    png(path,buf,w,h)

if __name__=='__main__':
    ap=argparse.ArgumentParser();ap.add_argument('--preview',type=Path);a=ap.parse_args()
    art=json.loads(ART.read_text(encoding='utf-8'));plan=json.loads(PLAN.read_text(encoding='utf-8'));install(art,plan)
    ART.write_text(json.dumps(art,indent=2)+'\n',encoding='utf-8');PLAN.write_text(json.dumps(plan,indent=2)+'\n',encoding='utf-8')
    if a.preview: preview(a.preview,next(x for x in plan if x['name']=='MnGrandRapidsMillwrightHall'),art)
