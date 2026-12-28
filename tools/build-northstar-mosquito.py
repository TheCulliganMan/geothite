"""Original Northstar F026 Midgebit/Skeeterex sculpture; native 4-ink joint skin.
Blender --background --threads 3 --python build-northstar-mosquito.py -- OUTPUT
Native model units x across, y up, +z face. Pose parts retain original pivots.
"""
import bpy,bmesh,json,math,sys
from pathlib import Path
from mathutils import Vector
from collections import Counter
out=Path(sys.argv[sys.argv.index('--')+1]);out.mkdir(parents=True,exist_ok=True)
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
scene=bpy.context.scene
scene.render.threads_mode='FIXED';scene.render.threads=3
PI=math.pi
specs={'midgebit':((197,148,131),(98,74,106)), 'skeeterex':((222,74,98),(74,49,115))}
parts=[]
def xyz(p):x,y,z=p;return (x/100,-z/100,y/100)
def native(p):return [round(p.x*100,5),round(p.z*100,5),round(-p.y*100,5)]
def pigment(w=0,l=0,d=0):
 a=[max(0,min(1,x)) for x in (w,l,d)];s=max(1,sum(a));return (*[x/s for x in a],1)
def clamp(x):return max(0,min(1,x))
def materials(species):
 mat=bpy.data.materials.new(species+' native pigment studio');mat.use_nodes=True
 nodes=mat.node_tree.nodes;links=mat.node_tree.links
 a=nodes.new('ShaderNodeVertexColor');a.layer_name='NativePigmentWeights'
 sep=nodes.new('ShaderNodeSeparateColor');links.new(a.outputs['Color'],sep.inputs[0])
 pal=[(1,1,1),*[tuple(v/255 for v in rgb) for rgb in specs[species]]]
 # RGB555 colors are sRGB source. Studio shader converts them to linear.
 linear=lambda v:v/12.92 if v<=.04045 else ((v+.055)/1.055)**2.4
 cs=[]
 for j,color in enumerate(pal):
  n=nodes.new('ShaderNodeVectorMath');n.operation='SCALE';n.inputs[0].default_value=tuple(linear(x) for x in color)
  links.new(sep.outputs[j],n.inputs['Scale']);cs.append(n.outputs['Vector'])
 ad=nodes.new('ShaderNodeVectorMath');ad.operation='ADD';links.new(cs[0],ad.inputs[0]);links.new(cs[1],ad.inputs[1])
 add=nodes.new('ShaderNodeVectorMath');add.operation='ADD';links.new(ad.outputs[0],add.inputs[0]);links.new(cs[2],add.inputs[1])
 p=nodes.get('Principled BSDF');links.new(add.outputs[0],p.inputs['Base Color']);p.inputs['Roughness'].default_value=.45;p.inputs['Specular IOR Level'].default_value=.29
 return mat
mats={s:materials(s) for s in specs}
colls={s:bpy.data.collections.new(s+' | original F026') for s in specs}
for c in colls.values():scene.collection.children.link(c)
def part(species,name,joint,rows,sides,sampler,level=0,export=True):
 # Adult-only native budget optimisation; leave juvenile source geometry
 # exactly unchanged. Maintain original continuous sampled sculpt functions.
 if export and species=='skeeterex':
  count=(rows-1)*sides+2
  scale=.90 if count>600 else .95 if count>400 else 1.
  rows=max(10,round(rows*scale));sides=max(9,round(sides*scale))
 verts=[];colors=[];faces=[]
 for j in range(rows+1):
  for i in range(1 if j in (0,rows) else sides):
   p,c=sampler(j/rows,2*PI*i/sides);verts.append(xyz(p));colors.append(c)
 def ring(j,i):return 1+(j-1)*sides+i%sides
 for i in range(sides):
  faces.append((0,ring(1,i+1),ring(1,i)))
  for j in range(1,rows-1):faces.append((ring(j,i),ring(j,i+1),ring(j+1,i+1),ring(j+1,i)))
  faces.append((ring(rows-1,i),ring(rows-1,i+1),len(verts)-1))
 label=f'{species} / {name} / {joint}'
 me=bpy.data.meshes.new(label);me.from_pydata(verts,[],faces);me.update()
 bm=bmesh.new();bm.from_mesh(me);bmesh.ops.recalc_face_normals(bm,faces=list(bm.faces));bm.to_mesh(me);bm.free()
 attrs=me.color_attributes.new(name='NativePigmentWeights',type='FLOAT_COLOR',domain='POINT')
 for i,c in enumerate(colors):attrs.data[i].color=c
 for f in me.polygons:f.use_smooth=True
 ob=bpy.data.objects.new(label,me);colls[species].objects.link(ob);ob['native_joint']=joint;ob['native_part']=name;ob['native_species']=species;ob['preview_only']=not export
 me.materials.append(mats[species])
 if level:
  m=ob.modifiers.new('Smooth sculpt','SUBSURF');m.levels=level;m.render_levels=level
 if not export:return
 bpy.context.view_layer.update();g=bpy.context.evaluated_depsgraph_get();ev=ob.evaluated_get(g);mesh=ev.to_mesh(preserve_all_data_layers=True,depsgraph=g);mesh.calc_loop_triangles();attr=mesh.color_attributes['NativePigmentWeights']
 parts.append(dict(species=species,name=name,joint=joint,positions=[native(v.co)for v in mesh.vertices],normals=[[round(v.normal.x,6),round(v.normal.z,6),round(-v.normal.y,6)]for v in mesh.vertices],pigments=[[round(max(0,min(1,attr.data[i].color[k])),6)for k in range(3)]for i in range(len(mesh.vertices))],indices=[i for tri in mesh.loop_triangles for i in tri.vertices]))
 ev.to_mesh_clear()
def ell(s,n,j,center,radii,paint,level=0,export=True):
 def sample(t,a):
  R=math.sin(PI*t);x=math.cos(a);z=math.sin(a)
  return (center[0]+radii[0]*R*x,center[1]+radii[1]*math.cos(PI*t),center[2]+radii[2]*R*z),paint(t,a)
 part(s,n,j,18,24,sample,level,export)
def tube(s,n,j,points,radii,paint,rows=22,sides=14,level=0,export=True):
 points=[Vector(v) for v in points]
 def sample(t,a):
  u=t*(len(points)-1);i=min(len(points)-2,int(u));b=u-i;C=points[i].lerp(points[i+1],b)
  tangent=(points[i+1]-points[i]).normalized();v=tangent.cross(Vector((0,1,0)))
  if v.length<.1:v=tangent.cross(Vector((0,0,1)))
  v.normalize();w=tangent.cross(v).normalized()
  R=(radii[i]*(1-b)+radii[i+1]*b)*min(1,math.sin(PI*t)*12)
  q=C+R*(math.cos(a)*v+math.sin(a)*w)
  return q,paint(t,a)
 part(s,n,j,rows,sides,sample,level,export)
# Unique silhouette: juvenile's large wheat-tan eyes and pointed translucent
# ovoid membrane wings; adult's crimson expandable pleated abdomen, violet
# high collar and split vampire cloak vanes. Face points +Z.
for s,adult in [('midgebit',False),('skeeterex',True)]:
 dark=lambda t,a:pigment(.015,.04,.88)
 # Swept tapered abdominal organ, integrated sclerite and elastic striped bellows.
 def abdomen(t,a):
  side=math.cos(a);top=math.sin(a);R=math.sin(PI*t)**.56
  pleat=.5+.5*math.cos((t*5.1+0.13*top)*2*PI)
  broad=(21 if adult else 13)*R*(.79+.27*t)
  if adult:broad*=.94+.09*pleat
  x=side*broad
  # The mature vampire is no longer a horizontal generic arachnid:
  # the heavy abdomen slopes down behind the high narrow collar.
  y=(48-32*t if adult else 47-25*t) + top*broad*(.98 if adult else .90)
  z=9-72*t
  belly=clamp((-top+.23)*2.8);edge=clamp((pleat-.37)*2.6);glint=clamp(1-5*abs(side+.55))*clamp(top*2.8)*clamp(1-6*abs(t-.44))
  if adult:
   # Bright uninterrupted scarlet chambers separated by narrow, deep
   # sclerite lines; both dorsal and flank views show the blood reservoir.
   band=clamp((pleat-.72)*3.9)
   return (x,y,z),pigment(glint*.32,.94*(1-.84*band)*(1-.20*belly),.94*band+.08*belly)
  return (x,y,z),pigment(glint*.38,.69*(1-.75*edge)*(1-.45*belly),.79*edge+.15*belly)
 part(s,'expandable ribbed abdomen' if adult else 'slender segmented larval abdomen','body',40,32,abdomen,0)
 def thorax(t,a):
  q=math.sin(PI*t)**.8;x=math.cos(a);z=math.sin(a)
  # armored thorax tapers at neck and sweeps near wing roots
  return (q*(20 if adult else 17)*x,28+43*t,5+q*(22 if adult else 20)*z),pigment(.10*clamp(z*.8)*q, (.18 if adult else .77)*clamp(z+.18), .88-.48*clamp(z+.18))
 part(s,'sculpted thorax','body',28,28,thorax,0)
 def crown(t,a):
  R=math.sin(PI*t)**.82;u=math.cos(a);v=math.sin(a)
  # end caps at exact native head center and jaw-facing lip
  x=R*(18 if adult else 17)*u; y=47+32*t
  z=23+R*(16.5 if adult else 16)*v+1.3*math.sin(PI*t)
  light=clamp((v+.2)*1.2)
  if adult:
   # Sculpt the visible pointed face forward of the neck without moving
   # the original head joint. The actual eye geometry is fitted in Rust.
   y+=4.0*R;z+=5.4*R*clamp((v+.4)*1.1)
   plate=clamp(1-abs(u)*1.5)*clamp((v-.08)*1.8)*clamp((t-.24)*3)
   return (x,y,z),pigment(.08*plate,.61*plate+.13*light,.91-.61*plate)
  return (x,y,z),pigment(.035*light,.83*light,.89-.46*light)
 part(s,'facial exoskeleton','head',24,28,crown,0)
 # Antennae sweep like the actual source, branching combs for mature male.
 for sign,n in [(-1,'crest'),(1,'crest_right')]:
  antenna=[(5*sign,71,21),(10*sign,82,25),(16*sign,91,29),(17*sign,94,30)]
  if adult:
   antenna=[(5*sign,71,21),(9*sign,85,24),(18*sign,90.8,31),(25*sign,93.78,37)]
  tube(s,'tapered bent antenna',n,antenna,[2.9,2.1,1.8,.5],dark)
  for j in range(3):
   if adult:
    # Fine dark sensory serrations hug the swept antenna; the sprite's
    # slender curved antennae never read as bulky pink branches.
    start=(sign*(8+3*j),79+4*j,24+2*j)
    branch=[start,(start[0]+sign*3,start[1]+2,start[2]-1),(start[0]+sign*4,start[1]+2,start[2]-1)]
    tube(s,'antenna barb '+str(j),n,branch,[1.05,.72,.1],dark)
   else:
    tube(s,'antenna barb '+str(j),n,[(sign*(8+3*j),77+5*j,23+2*j),(sign*(14+3*j),81+5*j,18+2*j),(sign*(15+3*j),80+5*j,18+2*j)],[1.7,1.4,.2],lambda t,a:pigment(.05,.4,.51))
  # Thin cheek-side stylized palps and native pale vampire fang forms
  tube(s,'needle palp','jaw',[(sign*4,55,34),(sign*6,51,42),(sign*7,47,48)],[2.5,1.7,.25],dark)
  if adult:
   tube(s,'pale fang','head',[(sign*7,53,35),(sign*7,49,38),(sign*6,45,41)],[2.8,1.8,.1],lambda t,a:pigment(.91,.04,.01))
   def collar(t,a):
    R=math.sin(PI*t)**.66;u=math.cos(a);v=math.sin(a)
    # broad cupped blade rising behind cheeks to pointed Dracula collar
    # Dramatic triangular inner-red, dark-backed vampire collar rises
    # behind each cheek. Both faces have real physical red surface.
    x=sign*(5+34*t+R*9*u)
    y=48+35*t+R*(11*u+3)
    z=16-8*t+v*R*8
    rim=clamp((abs(u)-.68)*4.4)*clamp((t-.11)*5)
    inner=clamp(1-rim)*clamp(.32+abs(v)*1.12)
    return (x,y,z),pigment(.02*inner,.92*inner,.96*(1-inner))
   part(s,'high pointed cloak collar','head',24,24,collar,0)
 # Functional mouth is separate native JAW owner, same pivot (0,57,32).
 ell(s,'needle hinge cuff','jaw',(0,55,36),(7,5.5,6),dark)
 needle=[(0,57,31),(0,54,40),(0,48,54),(0,39,66),(0,32,75)]
 if adult:needle=[(0,57,31),(0,57,40),(0,52,54),(0,44,66),(0,38,75)]
 tube(s,'long sculpted piercing proboscis','jaw',needle,[5,4.5,2.4 if adult else 2.7,1.3 if adult else 1.6,.18],lambda t,a:pigment(.11*clamp(math.cos(a)),.54*clamp(math.cos(a))*clamp(1-t),.83-.42*clamp(math.cos(a))*clamp(1-t)),rows=32)
 # Featherless pair of venated membrane wings; adult separated shaped cape
 # lobes remain attached to original left/right and tip joints.
 for sign,arm,tip in [(-1,'left','tip_left'),(1,'right','tip_right')]:
  if not adult:
   for k,end in enumerate([(sign*54,94,-34),(sign*54,57,-43)]):
    root=(sign*(4 if k==0 else 7),43 if k==0 else 44,0 if k==0 else -4)
    def wing(t,a,k=k,root=root,end=end):
     u=math.cos(a);v=math.sin(a);R=math.sin(PI*t)**.58
     # Width swept in the front-back axis; longitudinal vein follows membrane.
     dx=end[0]-root[0];dy=end[1]-root[1];length=math.hypot(dx,dy)
     width=(15 if k==0 else 10)
     x=root[0]+dx*t-R*width*u*dy/length
     y=root[1]+dy*t+5*R+R*width*u*dx/length
     z=root[2]+(end[2]-root[2])*t+R*3*u+R*(1.6 if k==0 else 1.3)*v+1.3*R*max(0,1-abs(u)*5)
     rim=clamp((abs(u)-.70)*5);mid=clamp(1-abs(u)*10);branch=clamp(1-16*abs(t-(.29+.22*abs(u))))+clamp(1-16*abs(t-(.57+.17*abs(u))))
     vein=clamp(max(rim,mid*.63,branch*.8));white=.91*(1-vein)
     return (x,y,z),pigment(white,.42*(1-white),.78*vein)
    part(s,'upper translucent membrane' if k==0 else 'lower translucent membrane',arm if k==0 else tip,34,32,wing,0)
  else:
   # A thin chitin leading edge is a wing spar, not an extra spider leg.
   tube(s,'armored cape spar',arm,[(sign*9,50,4),(sign*36,70,-5),(sign*56,48,-14)],[5.8,4.5,2.8],dark)
   for k,root,end,width in [(0,(sign*15,55,2),(sign*76,25,-34),21),(1,(sign*13,53,3),(sign*41,12,-10),13),(2,(sign*29,53,3),(sign*61,18,-10),13)]:
    def cape(t,a,k=k,root=root,end=end,width=width):
     u=math.cos(a);v=math.sin(a);R=math.sin(PI*t)**.66
     # hooked sickle silhouette, layered pigment edge, raised parallel veins
     x=root[0]+(end[0]-root[0])*t+sign*8*R
     # Three broad physical cape bays with a curled leading silhouette;
     # edge/rib ink is grown in the actual two-sided membrane.
     y=root[1]+(end[1]-root[1])*t+(20 if k==0 else 5)*R+R*width*.89*u
     z=root[2]+(end[2]-root[2])*t+R*width*.46*u+R*2.2*v
     hem=clamp((abs(u)-.70)*5+.38*clamp((t-.83)*6))
     vein=clamp(1-14*abs(u+.11*math.sin(PI*t)))*.92
     shade=max(hem,vein,.14+.20*clamp(-u))
     return (x,y,z),pigment(.025*clamp(v)*(1-shade),.96*(1-shade),.96*shade+.10*(1-shade))
    part(s,'upper hooked cloak' if k==0 else ('inner split cloak lobe '+str(k)),tip,36,32,cape,0)
 # Six thin native tripod gait legs, delicate hook toes, adult angular armor.
 for sign,fore,mid,rear in [(-1,'foot_left','foot_right','hind_left'),(1,'foot_right','foot_left','hind_right')]:
  for k,j in [(-1,rear),(0,mid),(1,fore)]:
   knee=(sign*21,37,k*21);toe=(sign*29,4,k*28)
   tube(s,'articulated insect leg',j,[(sign*7,34,k*12),knee,(sign*25,22,k*25),toe],[4.4,3.7,2.8,1.8],lambda t,a:pigment(.025,.55*clamp(math.cos(a))*.5,.84),rows=24)
   tube(s,'fine hooked toe',j,[(sign*28,7,k*28-1),toe,(sign*29,3,k*28+5),(sign*31,1,k*28+9)],[2.3,2,1.4,.25],dark,rows=12)
 # The native renderer attaches real articulated eye meshes; studio-only
 # matching stand-ins are not exported and must not replace native gaze.
 for sign in (-1,1):
  eye_x,eye_y,eye_z=(11,67,43) if adult else (10,63,34)
  ell(s,'preview native eye sclera','head',(sign*eye_x,eye_y,eye_z),(8.2 if adult else 7,7.8 if adult else 9,4.6 if adult else 5),lambda t,a:pigment(.95,.03,0),export=False)
  ell(s,'preview native pupil','head',(sign*eye_x,eye_y,eye_z+4.3),(3.2 if adult else 4.1,5.7 if adult else 6.2,1.8),lambda t,a:pigment(0,.02,.18),export=False)
  ell(s,'preview eye glint','head',(sign*eye_x-1.1,eye_y+3,eye_z+5.8),(1.4,1.4,.6),lambda t,a:pigment(.97,.01,0),export=False)
  if adult:tube(s,'preview native scowling brow','head',[(sign*4,70,46),(sign*8,73,44),(sign*15,76,40)],[2.3,3,2],dark,rows=14,export=False)
# Native JSON geometry remains in exact source pose/units.
(out/'mosquito-family.json').write_text(json.dumps({'schema':1,'parts':parts},separators=(',',':')))
# Studio framing and honest comparison: each original model separately rendered
# from front 3/4 and back 3/4. Editable .blend includes all models (named collections).
bpy.ops.wm.save_as_mainfile(filepath=str(out/'mosquito-family.blend'))
# Source-only builds can keep the native bank and editable Blender without
# launching the expensive studio render pass during integration.
if '--no-preview' in sys.argv:
 print('PARTS',[(s,sum(p['species']==s for p in parts)) for s in specs])
 sys.exit(0)
scene.render.engine='CYCLES';scene.cycles.samples=64
scene.cycles.use_denoising=False;scene.render.resolution_x=620;scene.render.resolution_y=620;scene.render.resolution_percentage=100
scene.world.use_nodes=True;scene.world.node_tree.nodes['Background'].inputs[0].default_value=(.14,.17,.20,1);scene.world.node_tree.nodes['Background'].inputs[1].default_value=.8
scene.view_settings.view_transform='AgX';scene.view_settings.look='AgX - Medium High Contrast'
def aim(obj,at):obj.rotation_euler=(Vector(at)-obj.location).to_track_quat('-Z','Y').to_euler()
for name,pos,power,size in [('key',(2,-3,4),430,4),('fill',(-3,-1,2),280,3),('rim',(1,3,3),550,2)]:
 data=bpy.data.lights.new(name,'AREA');data.energy=power;data.shape='DISK';data.size=size;ob=bpy.data.objects.new(name,data);scene.collection.objects.link(ob);ob.location=pos;aim(ob,(0,0,.5))
camd=bpy.data.cameras.new('Studio inspection');cam=bpy.data.objects.new('Studio inspection',camd);scene.collection.objects.link(cam);scene.camera=cam;camd.type='ORTHO';camd.ortho_scale=1.85
for species in specs:
 for s,c in colls.items():c.hide_render=s!=species
 for view,pos in [('front',(2.15,-4.3,2.0)),('back',(-2.15,4.3,2.0))]:
  cam.location=pos;aim(cam,(0,0,.48));scene.render.filepath=str(out/f'{species}-{view}.png');bpy.ops.render.render(write_still=True)
print('PARTS',[(s,sum(p['species']==s for p in parts)) for s in specs])
