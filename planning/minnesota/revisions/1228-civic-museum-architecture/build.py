"""Exact expanded civic museum geometry from authoritative district plan and bank."""
import pathlib,json,importlib.util,argparse,collections
H=pathlib.Path(__file__).parent;ROOT=H.parents[3];ap=argparse.ArgumentParser();ap.add_argument('pack',type=pathlib.Path);args=ap.parse_args()
s=importlib.util.spec_from_file_location('reader',ROOT/'tools/check-park-scenery-source.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m);pack=m.load(args.pack)
name='MnStPaulCivicMuseum';p=next(q for q in json.load(open(ROOT/'planning/minnesota/towns/landmark-districts.json')) if q['map']==name);r=pack['data']['maps'][name];assert r['blocks']==p['old_blocks'];bank=p['bank'];w=p['width']*2;h=p['height']*2;assert(w,h)==(26,12);c=pack['data']['tilesets'][bank]['collision'];count=collections.Counter();rows=[]
cases=[(10,2,2,2),(4,6,2,2),(8,6,2,2),(12,6,2,2),(14,6,2,2),(18,2,6,4),(18,8,4,2)]
blocked={(x,z) for a,b,ww,hh in cases for x in range(a,a+ww) for z in range(b,b+hh)}
actors={(o['x'],o['y']) for o in r['objects']};warps={(o['x'],o['y']) for o in r['events']['warps']}
for z in range(h):
 row=''
 for x in range(w):
  b=p['blocks'][z//2*p['width']+x//2];v=c[f'{b:02x}'][(z%2)*2+x%2];role='.'
  if (x,z) in blocked:assert v=='WALL';role='D'
  elif v=='WALL':role='W'
  elif v=='BOOKSHELF':role='S'
  elif v=='WINDOW':role='V'
  elif v=='RADIO':role='R'
  if role!='.':assert (x,z) not in actors|warps
  row+=f'{b:02x}'+role;count[role]+=1
 rows.append(row)
for sign in p['signs']:assert tuple(sign['at']) in blocked
print(name,dict(count),'actors',actors,'warps',warps,'blocked exhibit signs',[s['at'] for s in p['signs']])
(H/'relief.json').write_text(json.dumps({'map':name,'bank':bank,'width':w,'height':h,'style':'civic-museum','rows':rows},separators=(',',':'))+'\n')
