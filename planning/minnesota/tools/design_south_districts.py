#!/usr/bin/env python3
"""Editable native 16px furniture for five public southern districts.
Each solid exhibit is a 32px-aligned block group; every visitor lane is native floor.
No new quest flag, trainer, or scripted warp. Re-running reproduces both plans.
"""
import json, math, textwrap
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1]
OUT=ROOT/'revisions'/'world-city-south'
TILES={}
class Canvas:
    def __init__(self,w,h=32,base=1):self.w=w;self.h=h;self.p=[[base]*w for _ in range(h)]
    def rect(self,x,y,w,h,c):
        for j in range(max(0,y),min(self.h,y+h)):
            for i in range(max(0,x),min(self.w,x+w)):self.p[j][i]=c
    def box(self,x,y,w,h,fill=1):
        self.rect(x,y,w,h,3);self.rect(x+1,y+1,w-2,h-2,fill);self.rect(x+2,y+2,w-4,1,0);self.rect(x+2,y+h-3,w-4,1,2)
    def line(self,x,y,u,v,c):
        n=max(abs(x-u),abs(y-v),1)
        for i in range(n+1):self.rect(round(x+(u-x)*i/n),round(y+(v-y)*i/n),1,1,c)
    def circle(self,x,y,r,c):
        for j in range(-r,r+1):
            for i in range(-r,r+1):
                if i*i+j*j<=r*r:self.rect(x+i,y+j,1,1,c)
    def bench(self):
        self.box(1,3,self.w-2,26,1);self.rect(2,22,self.w-4,1,3);self.rect(4,24,self.w-8,3,2)
        for x in range(7,self.w-7,16):self.rect(x,25,4,1,0)
    def panel(self,x,y,w,h):self.box(x,y,w,h,2);self.rect(x+3,y+3,w-6,h-6,3)
    def signal(self,x,y,w):
        for dx in range(1,w-1):
            dy=0 if dx%15 not in (4,5,6,7) else (3,-4,3,0)[dx%15-4]
            self.line(x+dx-1,y,x+dx,y+dy,0)
    def tiles(self,key,banks):
        row=[]
        for y in range(0,self.h,16):
            r=[]
            for x in range(0,self.w,16):
                k=f'South{key}_{x//16}_{y//16}'
                ink=banks((x//16),(y//16)) if callable(banks) else banks
                TILES[k]={'inks':str(ink)*4,'rows':[''.join(map(str,v[x:x+16])) for v in self.p[y:y+16]]};r.append(k)
            row.append(r)
        return row

def exhibit(key,kind,w=64):
    c=Canvas(w);c.bench()
    if kind=='gait':
        c.box(4,6,w-8,15,2);c.rect(7,10,w-14,7,1)
        for x in range(9,w-12,10):c.rect(x,10,1,7,2)
        for x in [6,w-9]:c.rect(x,5,3,19,3);c.rect(x+1,5,1,16,0)
        c.box(w-24,4,16,10,2);c.signal(w-21,9,10)
        banks=4
    elif kind=='therapy':
        c.box(4,5,w-8,17,0)
        for x in range(8,w-9,13):c.box(x,8,10,10,1);c.circle(x+5,13,2,3);c.rect(x+2,17,6,1,2)
        banks=6
    elif kind=='sprout':
        for x in range(5,w-10,14):
            c.rect(x,15,12,6,3);c.rect(x+1,16,10,4,2);c.rect(x+3,11,6,5,1);c.line(x+6,5,x+6,14,3);c.circle(x+3,7,3,2);c.circle(x+8,5,3,0);c.circle(x+9,10,2,1)
        banks=2
    elif kind=='soil':
        for x in range(5,w-9,13):
            c.rect(x+2,7,7,2,3);c.rect(x+1,9,9,11,3);c.rect(x+2,10,7,9,0);c.rect(x+2,13,7,6,(x//13)%3+1);c.rect(x+3,11,1,5,0);
        c.box(w-16,4,12,9,0)
        banks=lambda x,y: 1 if x%2 else 3
    elif kind=='water':
        c.box(5,5,w-10,16,2)
        for x in range(9,w-15,15):
            c.circle(x+4,12,5,3);c.circle(x+4,12,4,0);c.line(x+4,12,x+6,8,3);c.rect(x+3,17,3,4,3)
        c.line(8,19,w-8,19,0);banks=4
    elif kind=='slabs':
        for x in range(5,w-9,14):
            c.rect(x,7,12,14,3);c.rect(x+1,8,10,11,0);c.rect(x+1,17,10,3,2);c.line(x+2,9,x+10,9,1);c.line(x+10,9,x+10,17,1)
            for i in range(1,12):c.rect(x+2+(i*7)%8,8+(i*3)%10,1,1,(i%3))
        banks=lambda x,y: 1 if x%2 else 3
    elif kind=='saw':
        c.box(5,7,w-10,15,2);c.circle(w//2,11,9,3);c.circle(w//2,11,7,0);c.circle(w//2,11,3,2);c.circle(w//2,11,1,3)
        for i in range(12):
            a=i*math.pi/6; x=round(w//2+9*math.cos(a));y=round(11+9*math.sin(a));c.rect(x,y,2,2,2)
        c.rect(9,17,w-18,4,1);c.rect(10,17,w-20,1,0);banks=6
    elif kind=='flow':
        c.box(4,4,w-8,18,2)
        for x in [10,w//2,w-12]:c.circle(x,13,6,3);c.circle(x,13,4,1);c.circle(x,13,2,0)
        for y in [6,20]:c.line(10,y,w-12,y,3);c.line(10,y+1,w-12,y+1,0)
        c.line(10,6,10,20,0);c.line(w-12,6,w-12,20,0);banks=4
    elif kind=='calibrate':
        for x in range(4,w-12,20):
            c.panel(x,5,18,13);c.signal(x+3,11,12);c.rect(x+4,20,10,2,0)
        banks=lambda x,y: 4 if x%2==0 else 6
    elif kind=='archive':
        c.box(4,4,w-8,18,1)
        for x in range(9,w-10,8):c.rect(x,7,5,12,3);c.rect(x+1,8,3,10,(x//8)%3);c.rect(x+1,11,3,1,0);c.rect(x+1,17,3,1,1)
        banks=1
    elif kind=='map':
        c.box(4,4,w-8,18,0)
        for x in range(10,w-10,7):c.line(x,7,x,19,1)
        for y in [10,15]:c.line(9,y,w-10,y,1)
        for x in range(8,w-8):
            y=13+round(4*math.sin(x/9));c.rect(x,y,2,3,2)
        for x in [w//3,w*2//3]:c.rect(x,8,2,11,3);c.rect(x,12,2,2,0)
        banks=2
    elif kind=='bridge':
        c.box(4,4,w-8,18,2);c.rect(8,15,w-16,3,3);c.rect(8,18,w-16,2,0)
        for x in [12,w-15]:c.rect(x,6,3,16,1);c.rect(x+1,6,1,14,0)
        for x in range(13,w-16,8):c.line(x,14,x+4,6,0);c.line(x+4,6,x+8,14,0)
        c.line(13,6,w//2,14,0);c.line(w//2,14,w-14,6,0);banks=6
    else: raise ValueError(kind)
    return c.tiles(key,banks)

def person(sprite,at,*lines):return {'sprite':sprite,'at':list(at),'facing':'DOWN','pages':pages(*lines)}
def pages(*lines):
    lines=[part for line in lines for part in textwrap.wrap(line, width=18)]
    assert all(0<len(x)<=18 for x in lines),lines
    return [list(lines[i:i+2]) for i in range(0,len(lines),2)]
def sign(at,*lines):return {'at':list(at),'pages':pages(*lines)}
def room(name,const,town,door,size,palette,walls,floor,objects,existing,visitors,signs,window):
    w,h=size;L,R,B,F=walls;g=[['.']*w for _ in range(h)];
    g[0]=[B]*w;g[1]=[B]*w
    for y in range(2,h-2):g[y][0]=L;g[y][-1]=R
    g[-2]=[F]*w;g[-1]=[F]*w;x=(w//2)&~1;g[-2][x:x+2]=['.','.'];g[-1][x:x+2]=['.lakeEntryA','.lakeEntryB']
    for x in range(2,w-4,6):g[0][x:x+4]=window[0];g[1][x:x+4]=window[1]
    def put(x,y,m):
        for j,r in enumerate(m):
            for i,k in enumerate(r):assert g[y+j][x+i]=='.',(name,x+i,y+j);g[y+j][x+i]=k
    for x,y,key,kind,wide in objects:put(x,y,exhibit(key,kind,wide))
    for x,y,m in existing:put(x,y,m)
    # Distinct marked floor zones with straight circulation through the center;
    # room art is visible but no lane is blocked by a furniture illustration.
    zone_specs = {
        'MnRochesterMobilityLab': ('Mobility',4,[(x,y) for y in (4,5,8,9,10,11) for x in (2,3,4,5,12,13,14,15)]),
        'MnMankatoSeedHouse': ('Seed',1,[(x,y) for y in (4,5,8,9) for x in (2,3,4,5,8,9,10,11,12,13)]),
        'MnStCloudGraniteWorks': ('Granite',1,[(x,y) for y in (4,5,8,9) for x in (2,3,4,5,10,11,12,13,14,15)]),
        'MnMinneapolisFlowExchange': ('Flow',4,[(x,y) for y in range(4,12) for x in (6,7,8,9,10,11)]),
        'MnStPaulRiverArchive': ('River',1,[(x,y) for y in (4,5,8,9) for x in range(3,13)]),
    }
    theme,bank,zone=zone_specs[name]
    for tx,ty in zone:
        if g[ty][tx] != '.':continue
        key=f'South{theme}Walk{tx%2}{ty%2}'
        field=Canvas(16,16,1)
        field.rect(0,0,16,1,2);field.rect(0,15,16,1,0)
        if tx%2==0:field.rect(0,0,1,16,3);field.rect(1,1,1,14,0)
        else:field.rect(15,0,1,16,3);field.rect(14,1,1,14,0)
        if ty%2==0:field.rect(3,2,10,1,0)
        else:field.rect(3,13,10,1,0)
        TILES[key]={'inks':str(bank)*4,'rows':[''.join(map(str,r)) for r in field.p]}
        g[ty][tx]='.'+key
    for a in visitors:assert g[a['at'][1]][a['at'][0]].startswith('.')
    for a in signs:assert not g[a['at'][1]][a['at'][0]].startswith('.')
    blocked={tuple(a['at']) for a in visitors}
    entry=(w//2)&~1;reachable={(entry,h-2)};todo=list(reachable)
    while todo:
        xx,yy=todo.pop()
        for dx,dy in ((1,0),(-1,0),(0,1),(0,-1)):
            a=(xx+dx,yy+dy)
            if 0<=a[0]<w and 0<=a[1]<h and a not in blocked and a not in reachable and g[a[1]][a[0]].startswith('.'):
                reachable.add(a);todo.append(a)
    for a in visitors+signs:
        ax,ay=a['at'];assert any((ax+dx,ay+dy) in reachable for dx,dy in ((1,0),(-1,0),(0,1),(0,-1))),(name,a)
    masks={0,1,2,3,4,5,8,10,11,15}
    for y in range(0,h,2):
        for x in range(0,w,2):assert sum((not g[y+j//2][x+j%2].startswith('.'))<<j for j in range(4)) in masks,(name,x,y)
    return {'name':name,'constant':const,'town':town,'door':door,'frontage':6,'depth':4,'offset':3,'palette':palette,'floor':floor,'rows':[' '.join(x) for x in g],'residents':visitors,'signs':signs,'quest':None,'shop':None}
MED_WINDOWS=[['medRearGlassA','medRearGlassB','medRearGlassC','medRearGlassD'],['medRearGlassE','medRearGlassF','medRearGlassG','medRearGlassH']]
WOOD_WINDOWS=[['lakeDrapeWest','lakePaneA','lakePaneB','lakeDrapeEast'],['lakeSill']*4]
rooms=[
 room('MnRochesterMobilityLab','MN_ROCHESTER_MOBILITY_LAB','MnRochester',[35,5],(18,14),'medPulse',('medPulseL','medPulseR','medPulseB','medPulseF'),['medPulseFloor0','medPulseFloor1'],[(2,6,'Gait','gait',64),(12,6,'Therapy','therapy',64)],[(2,10,[['medScopeA','medScopeB'],['medScopeC','medScopeD']]),(14,10,[['medSupplyKitA','medSupplyKitB'],['medSupplyKitC','medSupplyKitD']]),(2,2,[['medCotA','medCotB','medCotC','medCotD','medCotE','medCotF'],['medCotG','medCotH','medCotI','medCotJ','medCotK','medCotL']]),(10,2,[['medEcgA','medEcgB','medEcgC','medEcgD'],['medEcgE','medEcgF','medEcgG','medEcgH']])],[person('SPRITE_NURSE',(8,5),'We test how well','a partner walks.','No rushing here.','Rest when needed.'),person('SPRITE_SCIENTIST',(11,9),'The mat measures','each little step.','Center nurses use','the walking chart.')],[sign((3,3),'LOW EXAM TABLE.','For small partners.'),sign((11,3),'HEART TEST.','Watch the waveform.'),sign((3,7),'GAIT TRAINER.','Practice a stride.'),sign((13,7),'THERAPY WEIGHTS.','Start with one.')],MED_WINDOWS),
 room('MnMankatoSeedHouse','MN_MANKATO_SEED_HOUSE','MnMankato',[39,5],(16,12),'northWorkshop',('districtWorkshopL','districtWorkshopR','districtWorkshopB','districtWorkshopF'),['farmPlank0','farmPlank1'],[(2,2,'Sprouts','sprout',64),(8,2,'Soil','soil',64),(2,6,'Irrigation','water',64),(10,6,'SeedCase','sprout',64)],[],[person('SPRITE_TEACHER',(7,4),'Each seed gets a','small clay pot.','We hand the best','plants to growers.'),person('SPRITE_SCIENTIST',(9,8),'Wet soil can still','starve a seed.','The trays compare','how roots breathe.')],[sign((3,3),'GERMINATION TRAYS.','Dry, damp and wet.'),sign((9,3),'SOIL SAMPLES.','Sand, silt, loam.'),sign((3,7),'DRIP TEST BENCH.','Slowly saves water.'),sign((11,7),'SEED LIBRARY.','Each tray is dated.')],WOOD_WINDOWS),
 room('MnStCloudGraniteWorks','MN_ST_CLOUD_GRANITE_WORKS','MnStCloud',[33,5],(18,12),'cloudGranite',('districtWorkshopL','districtWorkshopR','districtWorkshopB','districtWorkshopF'),['cloudPaving','cloudPaving'],[(2,2,'GraniteSlabs','slabs',64),(10,2,'DiamondSaw','saw',64),(12,6,'PolishedSamples','slabs',64)],[(2,6,[['cloudGraySlab','cloudGrayCut'],['cloudRoseSlab','cloudRoseCut']]),(4,6,[['cloudViseNW','cloudViseNE'],['cloudViseSW','cloudViseSE']])],[person('SPRITE_MN_VAR_QUARRY_WORKER',(9,4),'The gray granite','is hard to split.','We mark the grain','before any cut.'),person('SPRITE_MN_VAR_MINER',(9,8),'The pink slab has','bits of feldspar.','I polish it for','the river walks.')],[sign((3,3),'ROUGH GRANITE.','Rose, gray, black.'),sign((11,3),'WATER-COOLED SAW.','Keeps the dust low.'),sign((4,7),'HAND VISE.','Holds a cut sample.'),sign((13,7),'POLISHED STONE.','Feel the surface.')],WOOD_WINDOWS),
 room('MnMinneapolisFlowExchange','MN_MINNEAPOLIS_FLOW_EXCHANGE','MnMinneapolisPulseLab',[0,5],(18,14),'medFab',('medFabL','medFabR','medFabB','medFabF'),['medFabFloor0','medFabFloor1'],[(2,2,'FlowLoop','flow',96),(10,2,'FlowCal','calibrate',96),(2,6,'PressureBench','water',64),(12,6,'CalibrationBay','calibrate',64)],[(14,10,[['medPackA','medPackB'],['medPackE','medPackF']]),(4,10,[['medCoilsA','medCoilsB'],['medCoilsC','medCoilsD']])],[person('SPRITE_SCIENTIST',(9,4),'We test the flow','in model tubing.','Pulse Lab checks','rhythm; we do flow.'),person('SPRITE_LASS',(10,9),'Device Works makes','the cases for us.','I inspect each seal','before it ships.')],[sign((3,3),'TRANSPARENT LOOP.','Track a test pulse.'),sign((11,3),'CALIBRATION BENCH.','A known test load.'),sign((3,7),'PRESSURE MANIFOLD.','Never skip the test.'),sign((13,7),'FLOW COMPARISON.','The two lines match.')],MED_WINDOWS),
 room('MnStPaulRiverArchive','MN_ST_PAUL_RIVER_ARCHIVE','MnStPaul',[71,39],(16,14),'northGallery',('districtGalleryL','districtGalleryR','districtGalleryB','districtGalleryF'),['districtGalleryFloor0','districtGalleryFloor1'],[(2,2,'RiverFiles','archive',64),(10,2,'BridgeFiles','archive',64),(4,6,'FloodMap','map',96),(2,10,'BridgeModel','bridge',64),(10,10,'PortLedger','archive',64)],[],[person('SPRITE_GENTLEMAN',(8,4),'Each high-water','line has a date.','The river redraws','the city in spring.'),person('SPRITE_TEACHER',(11,8),'The bridge model','shows the spans.','Look for the old','stone pier below.')],[sign((3,3),'FLOOD RECORDS.','Spring, year by year.'),sign((11,3),'BRIDGE DRAWINGS.','A century of plans.'),sign((5,7),'RIVER MAP TABLE.','Two banks, one river.'),sign((3,10),'SCALE BRIDGE.','A truss bears a load.'),sign((11,10),'PORT LEDGERS.','Boats once unloaded.')],WOOD_WINDOWS),
]
# Visible test-wing doorway on the former west wall of the Pulse Lab. The
# installed house bank has a native left-facing carpet at the lower cell.
for key,lower in [('SouthPulseAnnexUpper',False),('SouthPulseAnnexLower',True)]:
    c=Canvas(16,16,1);c.rect(0,0,16,16,2)
    c.rect(0,1,16,2,3);c.rect(1,3,14,11,1);c.rect(1,3,14,1,0)
    c.rect(0,13,16,2,3);c.rect(0,14,16,1,0)
    if lower:
        c.rect(2,4,12,8,0);c.rect(4,5,9,6,1)
        c.line(4,8,9,5,3);c.line(4,8,9,11,3);c.line(4,8,13,8,3)
    TILES[key]={'inks':'4444','rows':[''.join(map(str,row)) for row in c.p]}
OUT.mkdir(parents=True,exist_ok=True)
(OUT/'rooms.json').write_text(json.dumps(rooms,indent=2)+'\n')
(OUT/'art.json').write_text(json.dumps({'palettes':{},'tiles':TILES,'rooms':{}},indent=2)+'\n')
print(len(rooms),'rooms;',len(TILES),'original 16px furniture tiles')
