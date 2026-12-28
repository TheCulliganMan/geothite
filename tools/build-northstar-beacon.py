"""Original Northstar Wickit and Splitbeam editable lighthouse spirits."""
import bpy,bmesh,json,sys,math
from pathlib import Path
from mathutils import Vector
args=sys.argv[sys.argv.index('--')+1:];out=Path(args[0]);out.mkdir(parents=True,exist_ok=True)
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
scene=bpy.context.scene;parts=[];groups={}
WORDS={'wickit':[32767,6879,3250,0],'splitbeam':[32767,11167,21832,0]}
PAL={s:[tuple(round(((w>>(5*k))&31)*255/31)for k in range(3))for w in ws]for s,ws in WORDS.items()}
for s in PAL:groups[s]=bpy.data.collections.new('Northstar / '+s);scene.collection.children.link(groups[s])
def xyz(p):x,y,z=p;return(x/100,-z/100,y/100)
def native(p):return[round(p.x*100,5),round(p.z*100,5),round(-p.y*100,5)]
def mix(w,l,d):
 w,l,d=[max(0,x)for x in (w,l,d)];n=max(1,w+l+d);return(w/n,l/n,d/n,1)
def pigment(s,c):return tuple(sum((c[j] if j<3 else max(0,1-sum(c[:3])))*PAL[s][j][k]/255 for j in range(4))for k in range(3))
def mat(s):
 m=bpy.data.materials.get(s)
 if m:return m
 m=bpy.data.materials.new(s);m.use_nodes=True;n=m.node_tree.nodes.new('ShaderNodeVertexColor');n.layer_name='ApprovedPalette';b=m.node_tree.nodes.get('Principled BSDF');b.inputs['Roughness'].default_value=.67;m.node_tree.links.new(n.outputs['Color'],b.inputs['Base Color']);return m

def surface(s,name,joint,rows,cols,sample):
 v=[];c=[];f=[]
 for j in range(rows+1):
  N=1 if j in (0,rows) else cols
  for k in range(N):p,w=sample(j/rows,k*math.tau/cols);v.append(xyz(p));c.append(w)
 def ring(j,k):return 1+(j-1)*cols+k%cols
 for k in range(cols):
  f.append((0,ring(1,k),ring(1,k+1)))
  for j in range(1,rows-1):f.append((ring(j,k),ring(j+1,k),ring(j+1,k+1),ring(j,k+1)))
  f.append((ring(rows-1,k),len(v)-1,ring(rows-1,k+1)))
 me=bpy.data.meshes.new(name);me.from_pydata(v,[],f);me.update();bm=bmesh.new();bm.from_mesh(me);bmesh.ops.recalc_face_normals(bm,faces=list(bm.faces));bm.to_mesh(me);bm.free()
 a=me.color_attributes.new(name='NativePigmentWeights',type='FLOAT_COLOR',domain='POINT');p=me.color_attributes.new(name='ApprovedPalette',type='FLOAT_COLOR',domain='POINT')
 for i,w in enumerate(c):
  a.data[i].color=w;rgb=pigment(s,w);p.data[i].color=tuple(x/12.92 if x<=.04045 else ((x+.055)/1.055)**2.4 for x in rgb)+(1,)
 ob=bpy.data.objects.new(name,me);groups[s].objects.link(ob);me.materials.append(mat(s));ob['native_joint']=joint;ob['native_species']=s;ob['native_part']=name;ob['source']='Original packed 2603 Wickit/Splitbeam front/rear'
 for poly in me.polygons:poly.use_smooth=True
 bpy.context.view_layer.update();g=bpy.context.evaluated_depsgraph_get();ev=ob.evaluated_get(g);m=ev.to_mesh(preserve_all_data_layers=True,depsgraph=g);m.calc_loop_triangles();a=m.color_attributes['NativePigmentWeights']
 parts.append(dict(species=s,name=name,joint=joint,positions=[native(v.co)for v in m.vertices],normals=[[round(v.normal.x,6),round(v.normal.z,6),round(-v.normal.y,6)]for v in m.vertices],pigments=[[round(max(0,min(1,a.data[i].color[k])),6)for k in range(3)]for i in range(len(m.vertices))],indices=[i for t in m.loop_triangles for i in t.vertices]));ev.to_mesh_clear()

def interp(rows,t):
 u=t*(len(rows)-1);j=min(len(rows)-2,int(u));f=u-j;return[x+(v-x)*f for x,v in zip(rows[j],rows[j+1])]
def bezier(ps,t):p,q,r,s=ps;u=1-t;return u*u*u*p+3*u*u*t*q+3*u*t*t*r+t*t*t*s



def pw(x,e):return math.copysign(abs(x)**e,x)
def shell(s,name,joint,rows,coat,rows_n=30,cols=32,power=.73):
 def sample(t,a):
  x,y,z,wx,wz=interp(rows,t);u,f=pw(math.cos(a),power),pw(math.sin(a),power)
  return (x+wx*u,y,z+wz*f),coat(t,u,f)
 surface(s,name,joint,rows_n,cols,sample)
def tube(s,name,joint,path,radius,paint,normal=(0,0,1),rows=24,cols=24,flat=1):
 ps=list(map(Vector,path));guide=Vector(normal).normalized()
 def sample(t,a):
  p=bezier(ps,t);tangent=(bezier(ps,min(1,t+.006))-bezier(ps,max(0,t-.006))).normalized();v=tangent.cross(guide).normalized();n=v.cross(tangent).normalized();r=(min(1,t*13)*min(1,(1-t)*13))**.45*radius(t);u,f=math.cos(a),math.sin(a);p+=v*r*u+n*r*f*flat
  return tuple(p),paint(t,u,f)
 surface(s,name,joint,rows,cols,sample)
def wax(t,u,f):
 drip=max(0,min(1,(.24-abs(u+.16*math.sin(t*7)))*4))*max(0,min(1,(t-.22)*4));return mix(.65*drip,.96-.66*drip,.04)
def red(t,u,f):return mix(0,.12,.88)
def gold(t,u,f):return mix(.10*max(0,f),.86,.04)
s='wickit'
# Soft circular lower skirt and distinct candle body, with pooled wax rim.
shell(s,'molten wax base with broad scalloped skirt','body',[(0,4,0,0,0),(0,7,0,17,17),(0,15,0,25,24),(0,25,0,23,22),(0,34,0,17,17),(0,42,0,0,0)],wax,30,32,.72)
def candle(t,a):
 x,z=math.cos(a),math.sin(a);r=math.sin(math.pi*t)**.37
 y=24+37*t;w=(19+2.7*math.sin(a*5+t*7)*t)*r
 # Asymmetric molten white rim drips into golden candle face.
 cream=max(0,min(1,(t-.63+.13*math.cos(a*3)+.1*math.sin(a*7))*4.5))
 return(w*x,y+w*.045*math.sin(a*6),w*z),mix(cream,.97*(1-cream),.03*(1-cream))
surface(s,'continuous warm wax head with melted rim','head',40,36,candle)
for i,(x,y,z) in enumerate([(-12,55,10),(12,57,11),(-8,56,-15),(6,58,-15),(15,55,-9)]):
 tube(s,'long flowing white wax drip '+str(i),'head',[(x*.65,y,z*.8),(x,y-8,z),(x*1.07,y-15,z),(x*1.12,y-24,z)],lambda t:5.3-2.2*t,lambda t,u,f:mix(.88,.10,.02),normal=(0,0,1),rows=22,cols=22,flat=.72)
# Carbon wick and swept original orange flame, white hot core inside.
tube(s,'curved dark wick','crest',[(0,57,0),(-1,61,0),(-3,66,0),(-4,71,0)],lambda t:3-1*t,red,normal=(1,0,0),rows=18,cols=20)
def flame(t,a):
 u,f=math.cos(a),math.sin(a);r=math.sin(math.pi*t)**.62*(17-14*t);x=-4-7*math.sin(t*7);y=65+38*t;z=-6*t*t
 hot=max(0,min(1,(.61-t-.3*abs(u))*9));ember=max(0,min(1,(t-.72)*4))
 return(x+r*u,y,z+r*f),mix(hot,.96*(1-hot)*(1-ember),.96*(1-hot)*ember)
surface(s,'living curved candle flame with white hot core','crest',36,36,flame)
# Inner luminous tongue is genuine sculpted shape, not billboard.
def core(t,a):
 r=math.sin(math.pi*t)**.6*(5.5-3*t);return(-3-4*math.sin(t*5)+r*math.cos(a),68+20*t,-1+r*math.sin(a)),mix(.92,.08,0)
surface(s,'sculpted luminous inner flame tongue','crest',24,24,core)
for side in (-1,1):
 arm='arm_left' if side<0 else 'arm_right';foot='foot_left' if side<0 else 'foot_right'
 tube(s,'soft wax droop arm '+str(side),arm,[(side*12,33,0),(side*22,24,4),(side*29,13,7),(side*36,8,9)],lambda t:10-3*t,gold,rows=28,cols=24,flat=.72)
 shell(s,'red wax petal step '+str(side),foot,[(side*14,0,12,0,0),(side*14,2,12,11,13),(side*14,7,12,14,16),(side*12,15,9,11,12),(side*9,25,2,8,7),(side*7,28,0,0,0)],lambda t,u,f:mix(.09*max(0,f),max(0,min(1,(t-.4)*4)),max(0,min(1,(.7-t)*4))),26,26,.65)
s='splitbeam'
def blue(t,u,f):return mix(.03*max(0,f),.10,.87)
def yellow(t,u,f):return mix(.06*max(0,f),.90,.04)
# The original broad lens-bodied elemental, not a literal tower.
shell(s,'tapered dark cobalt lantern torso','body',[(0,10,0,0,0),(0,17,0,20,15),(0,30,0,26,22),(0,44,0,27,24),(0,60,-2,21,17),(0,70,0,0,0)],lambda t,u,f:mix(.04*max(0,f),max(0,min(1,(.11-abs(t-.45))*11)),.87),34,34,.61)
# Principal four-point concave star: machined angular folded facets with
# actual golden inset edges and blue alternating planes.
def star(t,a):
 # The actual packed rear sprite is the original four-point cobalt
 # and gold lantern star, not a rounded literal lighthouse cap. Loft
 # real planar facets from a shallow ridge to the four concave tips.
 u,f=math.cos(a),math.sin(a);r=37/(abs(u)**.72+abs(f)**.72)**(1/.72)
 depth=2*t-1;rim=1-abs(depth)
 x=1.18*u*r*rim;y=79+f*r*rim
 # Angular central crease rather than the former balloon-like depth.
 # The outer edge converges to the thin existing gold star lip.
 z=4+depth*16
 axis=min(abs(u),abs(f));gold=max(0,min(1,(.14-axis)*8))
 quarter=.92 if u*f<0 else .05
 white=max(0,min(1,(.085-axis)*13))*.80
 return(x,y,z),mix(white,(1-white)*max(gold,quarter),(1-white)*(1-max(gold,quarter)))
surface(s,'four-point concave faceted lantern star crown','head',34,64,star)
# Matching front and rear bronze-gold star ridge with narrower diameter.
def ridge(t,a):
 u,f=math.cos(a),math.sin(a);r=37.2/(abs(u)**.72+abs(f)**.72)**(1/.72);rim=1-abs(2*t-1)
 return(1.18*u*r*rim,79+f*r*rim,4+(2*t-1)*1.2),mix(.2,.76,.04)
surface(s,'thin gold perimeter star ridge','head',18,60,ridge)
# Source's twin circular side lanterns attach to either point.
for side in (-1,1):
 tube(s,'star tip luminous collar '+str(side),'head',[(side*16,79,0),(side*26,79,0),(side*35,79,0),(side*44,79,1)],lambda t:5.5-1.5*t,blue,normal=(0,1,0),rows=24,cols=22)
 def lighttip(t,a):
  # Actual round pupils in cobalt signal housings: both native front
  # and rear have a golden aperture and dark central slit, not rods.
  r=math.sin(math.pi*t)**.48;u,v=math.cos(a),math.sin(a)
  x=side*44+9.5*r*u;y=79+9.5*r*v;z=1+14*(t-.5)
  face=max(0,min(1,(abs(2*t-1)-.20)*3.5))
  slit=max(0,min(1,(.30-abs(r*u))*7))*max(0,min(1,(.78-abs(r*v))*6))
  hot=face*(1-slit)
  return(x,y,z),mix(.15*hot*max(0,v),.92*hot,.92*(1-face))
 surface(s,'small star tip signal jewel '+str(side),'head',20,24,lighttip)
# Actual concentric optical assembly, raised gold rings around a mobile eye.
def annulus(name,z,r,w,paint):
 def lensring(t,a):
  rr=math.sin(math.pi*t)**.45*r
  return(rr*math.cos(a),41+rr*math.sin(a),z+(2*t-1)*w),paint(t,0,0)
 surface(s,name,'head',22,44,lensring)
annulus('dark structural circular lens housing',27,22,8,blue)
annulus('raised golden circular optical bezel',33,19,3,yellow)
annulus('deep dark circular lens aperture',35,14,2,lambda t,u,f:mix(0,0,0))
# Runtime eye-joint beam is skinned exactly to first eye pupil.
def lens(t,a):
 band=math.cos(math.pi*t*6);rad=math.sin(math.pi*t)*(8.7+.55*band)
 return(rad*math.cos(a),41+rad*math.sin(a),35+12*t),mix(.63+.30*band,.36-.30*band,0)
surface(s,'moving concentric Fresnel lens core','beam',24,32,lens)
# Splitbeam's swept star shoulder plates and angular boots.
for side in (-1,1):
 arm='arm_left' if side<0 else 'arm_right';foot='foot_left' if side<0 else 'foot_right'
 def shoulder(t,a):
  u,f=math.cos(a),math.sin(a);r=18/(abs(u)**.70+abs(f)**.70)**(1/.70)*math.sin(math.pi*t)**.43
  return(side*(32+19*t+u*r*.98),51+f*r*.62,3+u*r*.48),mix(.10,.84*max(0,f),.88-.84*max(0,f))
 surface(s,'angular swept star shoulder '+str(side),arm,26,40,shoulder)
 tube(s,'tapered lantern forearm '+str(side),arm,[(side*26,51,3),(side*34,47,4),(side*40,39,4),(side*45,36,3)],lambda t:12-8*t,blue,rows=24,cols=24,flat=.83)
 shell(s,'angular cobalt and gold armored boot '+str(side),foot,[(side*21,0,8,0,0),(side*21,1,8,15,15),(side*21,6,8,18,18),(side*20,14,8,16,15),(side*16,26,2,12,10),(side*12,37,0,4,4),(side*12,39,0,0,0)],lambda t,u,f:mix(.03,max(0,min(1,(.14-abs(t-.50))*8)),.91),26,28,.42)
scene['source']='Original Wickit melting candle and Splitbeam star lantern spirit';scene['native_rebuild']='tools/build-northstar-beacon.py'
(out/'beacon-family.json').write_text(json.dumps(dict(schema=1,parts=parts),separators=(',',':'))+'\n',encoding='utf8');bpy.ops.wm.save_as_mainfile(filepath=str((out/'beacon-family.blend').resolve()),compress=True)
print('Native geometry',len(parts),sum(len(p['positions'])for p in parts),sum(len(p['indices'])//3 for p in parts))
if len(args)>1:
 preview=Path(args[1]);preview.mkdir(parents=True,exist_ok=True);scene.render.engine='CYCLES';scene.cycles.device='CPU';scene.cycles.samples=12;scene.render.threads_mode='FIXED';scene.render.threads=2;scene.render.resolution_x=640;scene.render.resolution_y=440;scene.render.resolution_percentage=100;scene.world.color=(.14,.14,.14);scene.view_settings.view_transform='Standard'
 def point_at(o,p):o.rotation_euler=(Vector(p)-o.location).to_track_quat('-Z','Y').to_euler()
 bpy.ops.object.camera_add(location=(2,-3,1.1));cam=bpy.context.object;scene.camera=cam;cam.data.type='ORTHO';cam.data.ortho_scale=2.05
 for pos,power,size in [((1.4,-2,3),165,2.5),((-1.7,-.3,1.5),95,2),((0,2.5,2.2),160,2)]:
  bpy.ops.object.light_add(type='AREA',location=pos);o=bpy.context.object;o.data.energy=power;o.data.shape='DISK';o.data.size=size;point_at(o,(0,0,.52))
 for species,col in groups.items():
  for key,c in groups.items():c.hide_render=key!=species
  for side,pos in [('front',(2.1,-3.2,1.35)),('rear',(2.1,3.2,1.35))]:
   cam.location=pos;point_at(cam,(0,0,.58));scene.render.filepath=str(preview/(species+'-'+side+'-authored.png'));bpy.ops.render.render(write_still=True)