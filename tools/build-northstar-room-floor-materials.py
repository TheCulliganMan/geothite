"""Build reviewed floor material map from the authoritative 2D room glyphs.
The runtime also rechecks live bank/block/subtile and map size, priority/warps.
"""
import json,re
from pathlib import Path
base=Path(__file__).resolve().parents[1]
root=base/'crates/crystal-voxel-view/src/mesh/northstar_room_relief'
plans={r['map']:r for r in json.loads((root/'plans.json').read_text())}
source=(base/'crates/crystal-assets/src/timber_interiors/manor.rs').read_text()
art=json.loads((base/'planning/minnesota/revisions/link-club-v01/artwork.json').read_text())
out={}
def set_room(name,glyphs):
 p=plans[name];rows=[['.']*p['width'] for _ in range(p['height'])]
 for x,z,k in glyphs:
  if p['rows'][z][3*x+2]=='.':rows[z][x]=chr(ord('a')+k)
 out[name]=[''.join(r) for r in rows]
for const,name,kind in [('HALL','MnDuluthManorHall',0),('GALLERY','MnDuluthManorGallery',1),('ATTIC','MnDuluthManorAttic',2)]:
 section=source.split('const '+const+': Plan = Plan {')[1].split('drawing: &[')[1].split('],')[0]
 glyphs=[]
 for z,row in enumerate(re.findall(r'"([^"]+)"',section)):
  for x,g in enumerate(row.split()):
   if g=='.':glyphs.append((x,z,kind))
   elif g.startswith('mhRun'):glyphs.append((x,z,3))
   elif g.startswith(('mhPath','mhEnd')):glyphs.append((x,z,4))
 set_room(name,glyphs)
for name,r in art['rooms'].items():
 glyphs=[]
 for x,z,b,g in r['details']:
  if 'ArchitecturalPlaza' in g:k=6
  elif 'WaitingArea' in g:k=7
  elif 'ReadingCorner' in g:k=8
  elif 'MarblePromenade' in g:k=9
  elif 'TrueDockingPlatform' in g:k={'TradeCenter':10,'Colosseum':11,'TimeCapsule':12}[name]
  elif 'ArenaInlaidCourt' in g:k=13
  elif 'TimeMosaic' in g:k=14
  elif 'Stone' in g or 'FinishFloor' in g:k=5
  else:continue
  assert int(plans[name]['rows'][z][3*x:3*x+2],16)==int(b,16)
  glyphs.append((x,z,k))
 set_room(name,glyphs)
(root/'floor_material_plans.json').write_text(json.dumps(out,indent=2)+'\n')
print({n:sum(c!='.' for r in rows for c in r) for n,rows in out.items()})
