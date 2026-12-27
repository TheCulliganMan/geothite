"""Measure actual evaluated groom clearance relative to native skull rings.
Run with Blender -b --python tools/check-northstar-cast-scalp.py -- <json>.
The sample traverses both temples, the rear skull, and crown independently
of camera/culling. The native game turntable remains the final visual gate.
"""
import json,math,sys
from pathlib import Path
from mathutils import Vector
from mathutils.bvhtree import BVHTree
asset=json.loads(Path(sys.argv[sys.argv.index('--')+1]).read_text())
# Conservative outer bound across named native face rows, including Reed
# temple width increase and Voss's deeper skull; interpolated at each ray.
rows=[(3.060,.548,.530,.008),(3.173,.576,.513,.001),(3.314,.539,.485,-.006),(3.478,.492,.446,-.011),(3.601,.354,.339,-.015),(3.669,.139,.159,-.015)]
def at(y):
 for a,b in zip(rows,rows[1:]):
  if y<=b[0]:
   t=(y-a[0])/(b[0]-a[0]);return [(1-t)*a[i]+t*b[i] for i in (1,2,3)]
 raise ValueError(y)
def sp(x):return math.copysign(abs(x)**.9,x)
for part in (p for p in asset['parts'] if p['name'] in ('continuous sculpted scalp','continuous styled scalp')):
 group=part['group']
 vs=[Vector(v) for v in part['positions']];ix=part['indices'];fs=[tuple(ix[i:i+3]) for i in range(0,len(ix),3)]
 tree=BVHTree.FromPolygons(vs,fs,all_triangles=True)
 minimum=99.;count=0
 for y in (3.10,3.17,3.25,3.32,3.40,3.47,3.55,3.61,3.66):
  w,d,c=at(y)
  for deg in range(0,360,5):
   # Lower front forehead and exposed ears intentionally uncovered.
   if y<(3.66 if group=='scientist-gray' else 3.48) and math.cos(math.radians(deg))>.05:continue
   if y<3.20 and math.cos(math.radians(deg))>-.30:continue
   a=math.radians(deg);base=Vector((w*sp(math.sin(a)),y,c+d*sp(math.cos(a))))
   radial=Vector((base.x,0.,base.z-c)).normalized()
   hit,_,_,_=tree.ray_cast(base+radial*1.,-radial,2.)
   assert hit is not None,(group,y,deg,'missing scalp')
   clearance=(hit-base).dot(radial)
   assert clearance>.006,(group,y,deg,clearance)
   minimum=min(minimum,clearance);count+=1
 print(group,count,'actual scalp rays outside native skull; min clearance',round(minimum,4))
