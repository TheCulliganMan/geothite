"""Exact source-backed department store relief. Run against verified hosted
pack for private-bank collision, and installed landmark room source plans."""
import json,pathlib,importlib.util,argparse,collections
H=pathlib.Path(__file__).parent
ROOT=H.parents[3]
ap=argparse.ArgumentParser();ap.add_argument('pack',type=pathlib.Path);args=ap.parse_args()
spec=importlib.util.spec_from_file_location('reader',ROOT/'tools/check-park-scenery-source.py');reader=importlib.util.module_from_spec(spec);spec.loader.exec_module(reader);pack=reader.load(args.pack)
old=json.loads((ROOT/'crates/crystal-voxel-view/src/mesh/northstar_room_relief/plans.json').read_text())
actual=json.loads((ROOT/'planning/minnesota/revisions/1227-landmarks/rooms.json').read_text())
palettes={};tiles={};plans=[];relief=[]
tones=[('EADAC0','C2AA84','7898A5','365B6C'),('E4EBDA','A8C7C0','649D9E','326B78'),('F0D9B3','C8A16E','A292BC','635C91'),('E5E9BA','B7C38F','79A870','3B6D5A'),('D6E4E3','9ABBC4','708DA8','3D5D77')]
def rgb(h):return tuple(round(int(h[i:i+2],16)*31/255) for i in (0,2,4))
for n in range(1,6):
 name=f'MnMinneapolisDepartmentStore{n}F';prior=next(p for p in old if p['map']==name);p=next(q for q in actual if q['id']==name)
 W=p['width']*2;Hh=p['height']*2;assert (W,Hh)==(28,12)
 r=pack['data']['maps'][name];collision=pack['data']['tilesets'][p['bank']]['collision']
 rows=[];draw=[];natives=collections.Counter()
 pal=list(sum((rgb(c) for c in tones[n-1]),()));palettes['deptway'+str(n)]=[pal]*8
 for z in range(Hh):
  row=''
  for x in range(W):
   b=p['blocks'][z//2*p['width']+x//2];o=prior['rows'][z][3*x:3*x+3];assert b==int(o[:2],16)
   v=collision[f'{b:02x}'][(z%2)*2+x%2]
   role={'COUNTER':'C','MART_SHELF':'S'}.get(v,o[2])
   if role in 'WDSC':assert v in ('WALL','COUNTER','MART_SHELF')
   row+=f'{b:02x}'+role;natives[role]+=1
   # Wayfinding axial walkway in the added store wing. Never repaint
   # native steps, counter, product plaques, or existing 5F showroom runner.
   if n==5 or not (x in (16,17) and 2<=z<=7 and v=='FLOOR' and b==4):draw.append(None);continue
   a=[list('1'*16) for _ in range(16)]
   for y in range(16):
    for xx in range(16):
     local=x%2*16+xx
     if local in (1,30):a[y][xx]='3'
     elif local in (2,29):a[y][xx]='0'
     elif local in (3,28):a[y][xx]='2'
     elif y==0:a[y][xx]='2'
     elif (local+y+z)%19==0:a[y][xx]='0'
   if z==2 or z==7:
    for y in range(5,11):
     for xx in range(16):
      u=x%2*16+xx
      if abs(u-16)+abs(y-8)<6:a[y][xx]='3'
   key=f'deptway{n}_{x}_{z}';tiles[key]={'inks':'0000','rows':[''.join(v) for v in a]};draw.append(key+'|deptway'+str(n))
  rows.append(row)
 plans.append({'map':name,'bank':p['bank'],'width':p['width'],'height':p['height'],'blocks':p['blocks'],'draw':draw})
 relief.append({'map':name,'bank':p['bank'],'width':W,'height':Hh,'style':'department','rows':rows})
 print(name,dict(natives))
(H/'art.json').write_text(json.dumps({'palettes':palettes,'tiles':tiles,'rooms':{}},separators=(',',':'))+'\n')
(H/'plans.json').write_text(json.dumps(plans,separators=(',',':'))+'\n')
(H/'relief.json').write_text(json.dumps(relief,separators=(',',':'))+'\n')
