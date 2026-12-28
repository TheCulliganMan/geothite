"""Build exact archive and library preimages from the verified hosted pack."""
import json, pathlib, importlib.util, argparse, collections
H=pathlib.Path(__file__).parent; ROOT=H.parents[3]
ap=argparse.ArgumentParser();ap.add_argument('pack',type=pathlib.Path);args=ap.parse_args()
s=importlib.util.spec_from_file_location('reader',ROOT/'tools/check-park-scenery-source.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m);pack=m.load(args.pack)
rooms=('MnStPaulArchiveAnnex','MnStPaulCapitolArchive','MnStPaulCapitolLibrary')
colors=[('E5BD8A','AC8458','637D77','324F52'),('DBB17B','986349','AB624E','61303E'),('E9D4A6','C19967','65829A','394F6A')]
def rgb(h):return tuple(round(int(h[i:i+2],16)*31/255) for i in (0,2,4))
plans=[];relief=[];tiles={};palettes={}
for n,name in enumerate(rooms):
 r=pack['data']['maps'][name];a=r['attributes'];bank=a['tileset_name'];w=a['width'];h=a['height']; assert(w,h)==(8,6)
 c=pack['data']['tilesets'][bank]['collision']; rows=[];draw=[];counts=collections.Counter();pal='capitolwalk'+str(n);palettes[pal]=[list(sum((rgb(v) for v in colors[n]),()))]*8
 occupied={(o['x'],o['y']) for o in r['objects']}; protected={(o['x'],o['y']) for o in r['events']['bg_events']}|{(o['x'],o['y']) for o in r['events']['warps']}
 for z in range(h*2):
  row=''
  for x in range(w*2):
   b=r['blocks'][z//2*w+x//2];v=c[f'{b:02x}'][(z%2)*2+x%2]
   role='.'
   if v=='WALL':
    if (n==2 and b==4) or (n<2 and z>0 and z%2==0 and z<12 and c[f'{b:02x}'][2+x%2]=='BOOKSHELF'):role='S'
    elif n==2 and b in (0x4a,0x4b,0x4c,0x4d,0x4e):role='D'
    else:role='W'
   elif v=='BOOKSHELF':role='S'
   elif v=='WINDOW':role='V'
   elif v=='RADIO':role='R'
   row+=f'{b:02x}'+role;counts[role]+=1
   # New small patterned intake/registry/lending aisle only through
   # ordinary dry source walking cells. Leave all authored desks, rugs,
   # shelves, radio, event positions and exits alone. Actor positions untouched;\n   # a pure FLOOR cell below an actor may still retain the same walkway.
   area=(n==0 and 2<=x<=3 and 6<=z<=9) or (n==1 and 2<=x<=3 and 4<=z<=9) or (n==2 and 6<=x<=7 and 4<=z<=9)
   if not (area and v=='FLOOR' and (x,z) not in protected and ((n!=2 and b not in (0x4f,0x56)) or b==0x49)):
    draw.append(None);continue
   pix=[]
   for yy in range(16):
    ln=''
    for xx in range(16):
     u=x%2*16+xx; v2=z*16+yy
     if u in (1,30):ink='3'
     elif u in (2,29):ink='0'
     elif u in (3,28):ink='2'
     elif n==0:ink='2' if ((u//5+v2//5)%2==0 and u in range(5,27)) else '1'
     elif n==1:ink='2' if (abs(u-16)+abs(v2%32-16))%12 in (0,1) else '1'
     else:ink='2' if (u in (6,25) or v2%16==1) else '1'
     ln+=ink
    pix.append(ln)
   key=f'capitolwalk{n}_{x}_{z}';tiles[key]={'inks':'0000','rows':pix};draw.append(key+'|'+pal)
  rows.append(row)
 plans.append({'map':name,'bank':bank,'width':w,'height':h,'blocks':r['blocks'],'draw':draw});relief.append({'map':name,'bank':bank,'width':w*2,'height':h*2,'style':'capitol-records','rows':rows});print(name,dict(counts),sum(x is not None for x in draw), 'protected',protected)
(H/'art.json').write_text(json.dumps({'palettes':palettes,'tiles':tiles,'rooms':{}},separators=(',',':'))+'\n');(H/'plans.json').write_text(json.dumps(plans,separators=(',',':'))+'\n');(H/'relief.json').write_text(json.dumps(relief,separators=(',',':'))+'\n')

