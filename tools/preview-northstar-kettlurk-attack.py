"""CPU source preview of the exact Kettlurk Swirl attack body/arm skin.

Uses the authored geometry, normalized source pivots, regional_strikes.rs
Swirl/Step formulas, cubic control weighting at phase 16/32, and continuous
bearing weights from regional_species.rs. Native expression tracks and battle
camera/shader are intentionally not simulated: this is source-motion proof,
not a native battle capture.
"""
import bpy,math,sys,json
from pathlib import Path
from mathutils import Vector,Quaternion
args=sys.argv[sys.argv.index('--')+1:]
base=Path(args[0]).resolve();out=Path(args[1]).resolve();out.mkdir(parents=True,exist_ok=True)
bpy.ops.wm.open_mainfile(filepath=str(base/'kettlurk-guardian.blend'))
parts=json.loads((base/'kettlurk-guardian.json').read_text())['parts']
scene=bpy.context.scene
objs=list(next(c for c in bpy.data.collections if c.name.startswith('kettlurk /')).objects)
assert len(objs)==len(parts)
allp=[Vector(v) for p in parts for v in p['positions']]
lo=Vector(tuple(min(p[i] for p in allp) for i in range(3)));hi=Vector(tuple(max(p[i] for p in allp) for i in range(3)))
center=(lo+hi)/2;center.y=lo.y;height=hi.y-lo.y
def norm(v):return (Vector(v)-center)/height
def raw(v):
 p=v*height+center
 return Vector((p.x/100,-p.z/100,p.y/100))
hp=[norm(v) for p in parts if p['joint'] in ('head','focus_0','lid_0','edge_0') for v in p['positions']]
hl=Vector(tuple(min(p[i] for p in hp) for i in range(3)));hh=Vector(tuple(max(p[i] for p in hp) for i in range(3)));head=hl+.4*(hh-hl);head.x=(hl.x+hh.x)/2
piv={'root':Vector((0,0,0)),'body':Vector((0,.27,0)),'head':head}
for side,tag in [(-1,'left'),(1,'right')]:
 piv[tag]=norm((side*16,71,0));piv['tip_'+tag]=norm((side*37,43,10));piv['foot_'+tag]=norm((side*12,18,0));piv['crest' if side<0 else 'crest_right']=norm((side*8,97,4))
def smooth(x):
 u=max(0,min(1,x));return u*u*(3-2*u)
def arc(t,start,peak,end):return smooth((t-start)/(peak-start))-smooth((t-peak)/(end-peak))
def rot(axis,value):return Quaternion(axis,value)
X,Y,Z=(1,0,0),(0,1,0),(0,0,1)
def key(t):
 brace=arc(t,.02,.17,.37);drive=arc(t,.17,.49,.92);chest=arc(t,.125,.435,.865);follow=arc(t,.34,.62,.97);settle=arc(t,.74,.905,.99)
 surge=chest-.56*brace-.20*settle;reach=drive-.51*brace-.15*settle;twist=chest-.73*brace-.61*follow
 rise=.085*drive;yaw=.51*twist;roll=-.19*surge;pitch=.16*reach;dip=rise-.037*brace-.020*settle
 turn=rot(Y,yaw)@rot(X,.13*surge)@rot(Z,roll);shift=Vector((.15*yaw,dip,.098*surge))
 result={k:(Vector((0,0,0)),Quaternion()) for k in piv}
 result['body']=(shift,turn)
 result['head']=(Vector((.19*yaw,dip+.018*(follow-brace),.178*reach)),rot(Y,-.28*yaw)@rot(X,pitch)@rot(Z,-.43*roll))
 for side,arm in [(-1,'left'),(1,'right')]:
  tip='tip_'+arm;crest='crest' if side<0 else 'crest_right'
  bloom=arc(t-side*.042,.19,.50,.86)
  ar=turn@rot(Z,side*(.39*bloom-.21*brace))@rot(Y,-side*.18*follow)
  pivot=piv[arm]-piv['body'];av=shift+turn@pivot-pivot
  result[arm]=(av,ar)
  pv=piv[tip]-piv[arm];result[tip]=(av+ar@pv-pv,ar@rot(Z,side*.29*(follow-bloom)))
  hd,hr=result['head'];pv=piv[crest]-piv['head']
  result[crest]=(Vector((0,0,.021*drive))+hd+hr@pv-pv,hr@rot(X,.29*(follow-drive)-.10*settle)@rot(Z,-.13*twist))
 return result
ks=[key(15/32),key(16/32),key(17/32)];basis=[1/6,4/6,1/6];pose={}
for j in piv:
 tr=sum((v[j][0]*w for v,w in zip(ks,basis)),Vector())
 q=Quaternion(tuple(sum(v[j][1][i]*w for v,w in zip(ks,basis)) for i in range(4)));q.normalize();pose[j]=(tr,q)
def ring(i,n,sides):
 if i==0:return 0.
 if i==n-1:return 1.
 return (1+(i-1)//sides)/(1+(n-2)//sides)
def bearing(t,side):
 entered=smooth((t-.03)/.25);distal=smooth((t-.43)/.38)
 return [('body',1-entered),(side,entered*(1-distal)),('tip_'+side,entered*distal)]
def weights(p,i,v):
 j=p['joint'];name=p['name']
 if name=='curved web finger':
  side=j.removeprefix('tip_');parent=next(o for o in parts if o['name']=='upper current arm' and o['joint']==side)
  source=Vector(p['positions'][0]);near=min(range(len(parent['positions'])),key=lambda z:(Vector(parent['positions'][z])-source).length_squared)
  lo=ring(near,len(parent['positions']),20)
  return bearing(lo+(1-lo)*ring(i,len(p['positions']),16),side)
 if name in ('upper current arm','arm whitewater seam'):
  t=ring(i,len(p['positions']),20 if name=='upper current arm' else 8)
  return bearing(t if name=='upper current arm' else .09+.87*t,j)
 if j in ('body',):
  free=smooth(v.y/.22);return [(j,free),('root',1-free)]
 if j.startswith('foot_'):
  hip=smooth((v.y-.12)/.32);return [(j,1-hip),('body',hip)]
 if j in ('crest','crest_right'):
  par=.65*(1-smooth((v-piv[j]).length/.14));return [(j,1-par),('head',par)]
 if j not in piv:return [('head',1.)] # attack expression intentionally not simulated
 return [(j,1.)]
for ob,p in zip(objs,parts):
 assert ob['native_part']==p['name'] and ob['native_joint']==p['joint']
 assert len(ob.data.vertices)==len(p['positions'])
 for i,src in enumerate(p['positions']):
  v=norm(src);a=Vector()
  for j,w in weights(p,i,v):
   tr,q=pose[j];a+=w*(piv[j]+tr+q@(v-piv[j]))
  ob.data.vertices[i].co=raw(a)
 ob.data.update()
# CPU studio, same neutral projection and palette as authored source.
bpy.ops.mesh.primitive_plane_add(size=200,location=(0,0,-.008));m=bpy.data.materials.new('matte neutral studio ground');m.diffuse_color=(.21,.23,.25,1);bpy.context.object.data.materials.append(m)
scene.world.color=(.18,.18,.18);scene.view_settings.view_transform='Standard';scene.view_settings.exposure=-.24
for loc,power,size,col in [((-3,-4,4),380,3,(1,.98,.94)),((4,-2,3),155,4,(.86,.91,1)),((1,4,4),250,3,(.91,.96,1))]:
 bpy.ops.object.light_add(type='AREA',location=loc);o=bpy.context.object;o.data.energy=power;o.data.shape='DISK';o.data.size=size;o.data.color=col;o.rotation_euler=(Vector((0,0,.58))-o.location).to_track_quat('-Z','Y').to_euler()
bpy.ops.object.camera_add();cam=bpy.context.object;cam.data.type='ORTHO';cam.data.ortho_scale=2.02;scene.camera=cam
scene.render.engine='CYCLES';scene.cycles.device='CPU';scene.cycles.samples=8;scene.cycles.use_denoising=True;scene.render.resolution_x=420;scene.render.resolution_y=500;scene.render.resolution_percentage=100;scene.render.image_settings.file_format='PNG'
for name,loc in [('attack-three-quarter',(-3.3,-3.3,1.28)),('attack-side',(-4.6,0,1.15))]:
 cam.location=loc;cam.rotation_euler=(Vector((0,0,.64))-cam.location).to_track_quat('-Z','Y').to_euler();scene.render.filepath=str(out/('kettlurk-'+name+'.png'));bpy.ops.render.render(write_still=True)
