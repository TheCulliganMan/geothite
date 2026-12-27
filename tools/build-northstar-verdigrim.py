"""Original native F145 Verdigrim, one living float-copper mass sculpt."""
import bpy,bmesh,json,math,sys
from pathlib import Path
PI=math.pi
out=Path(sys.argv[sys.argv.index('--')+1]);out.mkdir(parents=True,exist_ok=True)
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
scene=bpy.context.scene;coll=bpy.data.collections.new('Northstar · original evolved first partners');scene.collection.children.link(coll)
parts=[]
def xyz(p): x,y,z=p;return(x/100,-z/100,y/100)
def native(p):return[round(p.x*100,5),round(p.z*100,5),round(-p.y*100,5)]
def pigment(w,l,d):
 w=max(0,w);l=max(0,l);d=max(0,d);s=max(1,w+l+d);return(w/s,l/s,d/s,1)
def mesh_part(species,name,joint,rows,sides,sampler,level=1):
 verts=[];colors=[];faces=[]
 for j in range(rows+1):
  for i in range(1 if j in (0,rows) else sides):
   p,c=sampler(j/rows,2*PI*i/sides);verts.append(xyz(p));colors.append(c)
 def ring(j,i):return 1+(j-1)*sides+i%sides
 for i in range(sides):
  faces.append((0,ring(1,i),ring(1,i+1)))
  for j in range(1,rows-1):faces.append((ring(j,i),ring(j+1,i),ring(j+1,i+1),ring(j,i+1)))
  faces.append((ring(rows-1,i),len(verts)-1,ring(rows-1,i+1)))
 label=f'{species} / {name} / {joint}'
 me=bpy.data.meshes.new(label);me.from_pydata(verts,[],faces);me.update()
 bm=bmesh.new();bm.from_mesh(me);bmesh.ops.recalc_face_normals(bm,faces=list(bm.faces));bm.to_mesh(me);bm.free()
 attr=me.color_attributes.new(name='NativePigmentWeights',type='FLOAT_COLOR',domain='POINT')
 for i,c in enumerate(colors):attr.data[i].color=c
 for poly in me.polygons:poly.use_smooth=True
 ob=bpy.data.objects.new(label,me);coll.objects.link(ob);ob['native_joint']=joint;ob['native_part']=name;ob['native_species']=species
 mod=ob.modifiers.new('Sculpt surface','SUBSURF');mod.levels=level;mod.render_levels=level
 bpy.context.view_layer.update();graph=bpy.context.evaluated_depsgraph_get()
 ev=ob.evaluated_get(graph);m=ev.to_mesh(preserve_all_data_layers=True,depsgraph=graph);m.calc_loop_triangles();attr=m.color_attributes['NativePigmentWeights']
 parts.append(dict(species=species,name=name,joint=joint,positions=[native(v.co)for v in m.vertices],
   normals=[[round(v.normal.x,6),round(v.normal.z,6),round(-v.normal.y,6)]for v in m.vertices],
   pigments=[[round(max(0,min(1,attr.data[i].color[k])),6)for k in range(3)]for i in range(len(m.vertices))],
   indices=[i for tri in m.loop_triangles for i in tri.vertices]))
 ev.to_mesh_clear()
 # Conserve coverage separately from actual palette; studio material color
 # is for editing only, runtime recolors all vertex pigments.
 mats={'verdigrim':(.161,.420,.290,1)}
 mat=bpy.data.materials.new(label);mat.diffuse_color=mats[species];mat.use_nodes=True;nodes=mat.node_tree.nodes;links=mat.node_tree.links;attr=nodes.new('ShaderNodeVertexColor');attr.layer_name='NativePigmentWeights';sep=nodes.new('ShaderNodeSeparateColor');links.new(attr.outputs['Color'],sep.inputs[0]);pals={'verdigrim':((.808,.451,.224),(.161,.420,.290))};light,dark=pals[species];sums=[];parts_c=[];
 for j,c in enumerate(((1,1,1),light,dark)):
  scale=nodes.new('ShaderNodeVectorMath');scale.operation='SCALE';scale.inputs[0].default_value=c;links.new(sep.outputs[j],scale.inputs['Scale']);parts_c.append(scale.outputs['Vector'])
 for a,b in ((parts_c[0],parts_c[1]),):
  add=nodes.new('ShaderNodeVectorMath');add.operation='ADD';links.new(a,add.inputs[0]);links.new(b,add.inputs[1]);sums.append(add.outputs['Vector'])
 add=nodes.new('ShaderNodeVectorMath');add.operation='ADD';links.new(sums[0],add.inputs[0]);links.new(parts_c[2],add.inputs[1]);links.new(add.outputs['Vector'],nodes.get('Principled BSDF').inputs['Base Color']);nodes.get('Principled BSDF').inputs['Roughness'].default_value=.52;me.materials.append(mat)



from mathutils import Vector
def clamp(x):return max(0,min(1,x))
def wave(t):return max(0,math.sin(PI*t))
def oxide(t,a,exposed,variation=.18):
 # Large irregular low-frequency oxidation patches follow the rounded
 # sculpt; no fur streaks, noisy rock texture, paint or metal armor.
 irregular=(.58*math.sin(7*t+2.3*a)+.27*math.cos(12*t-3.1*a)+.15*math.sin(15*t+4.2*a))
 copper=clamp((exposed+variation*irregular-.26)*2.3)
 white=clamp((copper-.81)*4.2)*clamp((math.sin(a)-.54)*2.7)*.78
 return pigment(white,.97*copper*(1-white),.98*(1-copper)*(1-white))
# Main contiguous nugget mass has high broad withers, deep chest,
# compact rump and only a few natural flowing lobe elevations.
def hull(t,a):
 u=math.cos(a);f=math.sin(a);r=wave(t)**.55
 hump=math.exp(-((t-.68)/.21)**2)
 haunch=math.exp(-((t-.22)/.18)**2)
 lobes=.08*math.cos(4*a+3*t)+.05*math.cos(7*a-4*t)
 x=r*(31+12*hump+5*haunch)*(1+lobes)*u
 y=44+14*hump+5*haunch+r*(26+6*hump)*(1+lobes)*f
 z=-61+121*t+2.5*r*math.cos(3*a+7*t)
 exposed=.42*clamp((f+.1)*2.2)+.22*clamp((abs(u)-.54)*2.2)*hump
 return(x,y,z),oxide(t,a,exposed,.32)
mesh_part('verdigrim','continuous floated-copper body','body',36,36,hull,0)
# Two huge irregular shoulder elevations flow directly into the hull,
# not a stack of disconnected leaves or manufactured armor plates.
for side in (-1,1):
 def shoulder(t,a):
  u=math.cos(a);f=math.sin(a);r=wave(t)**.57
  x=side*(15+18*wave(t)+3*t)+r*17*u
  y=41+45*t+r*7*f
  z=22-12*t+r*(23+4*wave(t))*f
  outer=.83*clamp((side*u+.41)*1.7)*clamp((t-.16)*2.9)
  return(x,y,z),oxide(t,a,outer,.30)
 mesh_part('verdigrim','rounded copper shoulder nugget','body',32,30,shoulder,0)
# Chest and neck are one broad merged mineral progression, with a
# lower rounded throat/chest concavity.
def chest(t,a):
 u=math.cos(a);f=math.sin(a);r=wave(t)**.55
 x=r*(26+8*wave(t))*u
 y=24+54*t
 z=31+13*t+r*(20+4*wave(t))*f
 exposed=.63*clamp((f-.18)*2.4)*clamp((.88-t)*4.5)
 return(x,y,z),oxide(t,a,exposed,.23)
mesh_part('verdigrim','deep massive chest and neck','body',32,32,chest,0)
# Broad weathered mineral wolf head. Short muzzle and tall angular ears
# are the only pointed accents; no spikes or large fur silhouette.
def skull(t,a):
 u=math.cos(a);f=math.sin(a);r=wave(t)**.62
 return(r*(29-5*t)*u,66-7*t+r*24*f,30+49*t),oxide(t,a,.82*clamp((f-.23)*2.6),.26)
mesh_part('verdigrim','massive mineral wolf skull','head',34,34,skull,0)
def muzzle(t,a):
 u=math.cos(a);f=math.sin(a);r=wave(t)**.59
 return(r*(18-6*t)*u,56-2*t+r*12*f,61+26*t),oxide(t,a,.84*clamp((f+.08)*2.3),.14)
mesh_part('verdigrim','natural short blunt wolf muzzle','head',30,28,muzzle,0)
for side,front,hind,crest in [(-1,'foot_left','hind_left','crest'),(1,'foot_right','hind_right','crest_right')]:
 def ear(t,a):
  u=math.cos(a);f=math.sin(a);r=wave(t)**.60*(1.31-.54*t)
  return(side*(13+8*t)+r*11*u,75+31*t,49-7*t*t+r*8*f),oxide(t,a,.82*clamp((-f+.43)*2.4),.21)
 mesh_part('verdigrim','angular copper wolf ear',crest,28,24,ear,0)
 for joint,z0,isfront in [(front,32,True),(hind,-36,False)]:
  def leg(t,a):
   u=math.cos(a);f=math.sin(a);r=wave(t)**.44
   x=side*(23+6*t)+r*(18-5*t)*u
   y=56-44*t
   z=z0+(-4 if isfront else 5)*t+(-6 if isfront else 10)*wave(t)+r*(17-5*t)*f
   exposed=.54*clamp((f+.12)*2.1)+.21*clamp((t-.43)*3.0)
   return(x,y,z),oxide(t,a,exposed,.32)
  mesh_part('verdigrim','mineral forequarter' if isfront else 'mineral haunch',joint,30,30,leg,0)
  # Rounded fused copper nugget toes and flat sole, no detachable pads.
  def paw(t,a):
   u=math.cos(a);f=math.sin(a);r=wave(t)**.55
   x=side*29+r*16*u
   y=8+r*(8+.7*math.cos(3*PI*u))*f
   z=z0-10+31*t+2*r*math.cos(3*PI*u)
   exposed=.68*clamp((t-.36)*3.1)*clamp((f+.30)*2.0)
   return(x,y,z),oxide(t,a,exposed,.22)
  mesh_part('verdigrim','grounded nugget-knuckle paw',joint,30,30,paw,0)
 # Exactly two white thick upper canine teeth, tapered and slightly
 # recurved. Their root is anatomically embedded in the upper jaw.
 def fang(t,a):
  u=math.cos(a);f=math.sin(a);r=wave(t)**.55*(1.23-.45*t)
  return(side*(9-1.8*t)+r*3.5*u,54-14*t,zfang+2*t+r*3*f),pigment(.98,.02,0)
 zfang=83
 mesh_part('verdigrim','upper ivory fang','head',22,20,fang,0)
# Broad single connected tail with two/three fused rounded masses.
def tail(t,a):
 u=math.cos(a);f=math.sin(a);r=wave(t)**.53
 nugget=(.78+.22*math.cos(3*PI*t-.6))
 x=34*t+r*nugget*18*u
 y=49-28*t+5*wave(t)+r*nugget*16*f
 z=-40-66*t+5*r*u
 exposed=.77*clamp((f+.07)*2.5)
 return(x,y,z),oxide(t,a,exposed,.31)
mesh_part('verdigrim','single fused nugget tail','brush',36,32,tail,0)
scene['source']='Original Northstar F145 guardian Verdigrim / approved float-copper anatomy and pigment roles'
(out/'verdigrim-guardian.json').write_text(json.dumps(dict(schema=1,parts=parts),separators=(',',':'))+'\n',encoding='utf8')
bpy.ops.wm.save_as_mainfile(filepath=str((out/'verdigrim-guardian.blend').resolve()),compress=True)
print('parts',len(parts),'vertices',sum(len(p['positions'])for p in parts))