"""Original Minnesota Ordovician orthocone fossils Siphlet and Obelurk; native sculpt surfaces."""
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
 mats={'siphlet':(9/31,11/31,16/31,1),'obelurk':(9/31,6/31,14/31,1)}
 mat=bpy.data.materials.new(label);mat.diffuse_color=mats[species];mat.use_nodes=True;nodes=mat.node_tree.nodes;links=mat.node_tree.links;attr=nodes.new('ShaderNodeVertexColor');attr.layer_name='NativePigmentWeights';sep=nodes.new('ShaderNodeSeparateColor');links.new(attr.outputs['Color'],sep.inputs[0]);pals={'siphlet':((25/31,22/31,17/31),(9/31,11/31,16/31)),'obelurk':((23/31,25/31,27/31),(9/31,6/31,14/31))};light,dark=pals[species];sums=[];parts_c=[];
 for j,c in enumerate(((1,1,1),light,dark)):
  c=tuple((v/12.92 if v<=.04045 else ((v+.055)/1.055)**2.4) for v in c)
  scale=nodes.new('ShaderNodeVectorMath');scale.operation='SCALE';scale.inputs[0].default_value=c;links.new(sep.outputs[j],scale.inputs['Scale']);parts_c.append(scale.outputs['Vector'])
 for a,b in ((parts_c[0],parts_c[1]),):
  add=nodes.new('ShaderNodeVectorMath');add.operation='ADD';links.new(a,add.inputs[0]);links.new(b,add.inputs[1]);sums.append(add.outputs['Vector'])
 add=nodes.new('ShaderNodeVectorMath');add.operation='ADD';links.new(sums[0],add.inputs[0]);links.new(parts_c[2],add.inputs[1]);links.new(add.outputs['Vector'],nodes.get('Principled BSDF').inputs['Base Color']);nodes.get('Principled BSDF').inputs['Roughness'].default_value=.52;me.materials.append(mat)



from mathutils import Vector
def clamp(x):return max(0,min(1,x))
def wave(t):return max(0,math.sin(PI*t))
def curve(species,name,joint,rows,sides,center,width,depth,colour):
 frames=[];prev=None
 for j in range(rows+1):
  t=j/rows;p=Vector(center(t));d=(Vector(center(min(1,t+.001)))-Vector(center(max(0,t-.001)))).normalized()
  if prev is None:
   lateral=d.cross(Vector((0,0,1))).normalized()
   if lateral.length<.5:lateral=d.cross(Vector((1,0,0))).normalized()
  else:
   lateral=prev.rotation_difference(d)@lateral;lateral=(lateral-d*lateral.dot(d)).normalized()
  normal=lateral.cross(d).normalized()
  frames.append((p,lateral.copy(),normal));prev=d
 def sample(t,a):
  u=math.cos(a);f=math.sin(a);p,lateral,normal=frames[round(t*rows)]
  r=wave(t)**.48
  return tuple(p+r*(width(t)*u*lateral+depth(t)*f*normal)),colour(t,u,f)
 mesh_part(species,name,joint,rows,sides,sample,0)

def oval(species,name,joint,center,radii,colour,rows=18,sides=22):
 def p(t,a):
  r=wave(t);u=math.cos(a);v=math.sin(a)
  return(center[0]+r*radii[0]*u,center[1]-radii[1]*math.cos(PI*t),center[2]+r*radii[2]*v),colour(t,u,v)
 mesh_part(species,name,joint,rows,sides,p,0)



for species,adult in [('siphlet',False),('obelurk',True)]:
    # A single tapered fleshy cephalopod mantle: broad at the bottom, hooded
    # at the front and visibly organic beneath the hard straight fossil shell.
    def mantle(t,a):
      u=math.cos(a);v=math.sin(a);r=wave(t)**.58
      x=(32 if adult else 26)*u*r*(1.12-.30*t)
      y=6+(53 if adult else 47)*t
      z=-2+(27 if adult else 24)*r*v
      stripe=clamp(1-7*abs(.50-t+.11*u))*clamp((v+.2)*1.5)
      return(x,y,z),pigment(.11*stripe,.61*stripe,.97*(1-stripe))
    mesh_part(species,'continuous triangular cephalopod mantle','body',32,40,mantle,0)
    # Straight chambered orthocone extends along a physically tilted axis.
    # Narrow mineral bedding grooves separate the two juvenile/four adult
    # true chambers; growth ribs are surface relief not floating ring props.
    base=Vector((0,50,-8));end=Vector((41,131,-37) if adult else (15,92,-14))
    axis=(end-base).normalized();side=axis.cross(Vector((0,0,1))).normalized();up=side.cross(axis).normalized()
    def shell(t,a):
      u=math.cos(a);v=math.sin(a)
      cap=math.sin(min(t/.10,1)*PI*.50)
      radius=(33 if adult else 30)*cap*(1-t)**.80
      seams=(.21,.43,.65,.82) if adult else (.34,.63)
      g=max(math.exp(-((t-b-.008*u)/.025)**2)for b in seams)
      shoulder=max(math.exp(-((t-b-.034-.008*u)/.026)**2)for b in seams)
      flute=clamp(.5+.5*math.cos(a*10+1.3*t))
      radial=radius*(1-.065*g+.075*shoulder+.017*flute)
      p=base.lerp(end,t)+radial*(u*side+v*up)
      dark=clamp(.96*g+.70*clamp(1-t/.11))
      nacre=clamp((v+.5)*.56)*clamp((t-.15)*1.2)*(.80 if adult else .55)+.12*flute
      return tuple(p),pigment(.94*nacre*(1-dark),.97*(1-dark)*(1-nacre),.99*dark)
    mesh_part(species,'continuous articulated chambered orthocone shell','head',52 if adult else 44,52,shell,0)
    # Rounded physically thick basal fossil rim around the living mantle.
    def rim(t,a):
      u=math.cos(a);v=math.sin(a);r=wave(t)**.31
      p=base+axis*(-7+16*t)+r*(35 if adult else 31)*(side*u+up*v)
      lip=clamp(1-8*abs(t-.51))
      return tuple(p),pigment(.29*lip,.92*clamp((1-t)*.65+.47*lip),.97*clamp(t*.62+.22*(1-lip)))
    mesh_part(species,'thick organic shell opening lip','head',24,44,rim,0)
    # Visor under the chamber lip, retaining a deep actual face recess.
    def head(t,a):
      u=math.cos(a);v=math.sin(a);r=wave(t)**.57
      x=(27 if adult else 23)*u*r;y=21+33*t+1.8*r*v;z=12+20*r*v
      shade=clamp(.68+.22*u*u-.35*v)
      return(x,y,z),pigment(.06*clamp(v),.18*clamp(v),.94*shade)
    mesh_part(species,'deep hooded dark facial mantle','head',30,36,head,0)
    for s in [-1,1]:
      # Flared organic visor ends are larger in the mature fossil; connected
      # to shell base rather than free-floating spikes.
      def visor(t,s=s):
        return(s*(14+(27 if adult else 17)*t),41+6*wave(t)-2*t,6+14*t)
      curve(species,'swept hood edge around recessed face','head',24,26,visor,lambda t:(12 if adult else 8)*(1-.43*t),lambda t:(9 if adult else 6)*(1-.30*t),lambda t,u,v:pigment(.19*clamp(v),.84*clamp(v+.3),.95*clamp(-v+.10)))
    # Small beak and independently closing lower jaw.
    def beak(t,a):
      u=math.cos(a);v=math.sin(a);r=wave(t)**.54
      return(r*(5.5 if adult else 5)*u,31-4*t+r*2.4*v,29+9*t),pigment(.19*clamp(v+.4),.82*clamp(.65-v),.55*clamp(-v+.1))
    mesh_part(species,'small keratin upper beak','head',18,22,beak,0)
    def lower(t,a):
      u=math.cos(a);v=math.sin(a);r=wave(t)**.57
      return((2*t-1)*11,27-(1.4 if adult else 2.6)*wave(t)+r*2.8*u,31+4.6*wave(t)+r*3.1*v),pigment(.16*clamp(-u),.89*clamp(-u+.28),.77*clamp(u+.1))
    mesh_part(species,'independent curved lower beak lip','jaw',20,24,lower,0)
    if adult:
      # Single solid dark mantle veil stretches rearward behind the face.
      # It is organic tissue, not floating particle effects or a prosthetic cloak.
      def veil(t,a):
        u=math.cos(a);v=math.sin(a);r=wave(t)**.58
        x=r*(33+7*t)*u
        y=34-21*t+r*7*v
        z=-11-38*t+4*wave(t)*u
        dark=clamp(.55+.27*v)
        return(x,y,z),pigment(0,.07*clamp(-v),.83*dark)
      mesh_part(species,'single solid rear ink mantle veil','body',28,36,veil,0)
    for s,arm,fore,hind in [(-1,'left','foot_left','hind_left'),(1,'right','foot_right','hind_right')]:
      # Grasping fin is one thick leaf with strong pale dorsal face,
      # much broader and longer in adult. Folded leading root attaches to mantle.
      def grasp(t,s=s):
        return(s*(15+(38 if adult else 27)*t),27+(20 if adult else 8)*wave(t)+(13 if adult and s<0 else -9 if adult else -14)*t,2+(34 if adult else 30)*t)
      def finpaint(t,u,v):
        bright=clamp((v+.24)*1.8)
        stripe=clamp(1-8*abs(math.sin(5*PI*t+.60*u)))*clamp((t-.28)*2.3)
        return pigment(.55*bright*stripe,.96*bright*(1-.55*stripe),.96*(1-bright))
      curve(species,'broad grasping cephalopod fin',arm,32,32,grasp,lambda t:(17 if adult else 10)*(.65+.55*t),lambda t:(12 if adult else 12)*(.66+.46*wave(t)),finpaint)
      # Four articulated thick rooted tendrils, two forward and two swept
      # posteriorly; their native locomotion is independent of the broad fins.
      for forward,joint in [(True,fore),(False,hind)]:
        def tendril(t,s=s,forward=forward):
          xx=s*(11+(24 if adult else 17)*t)
          yy=30-27*t+4*wave(t)
          zz=(10 if forward else -12)+(30 if forward else -21)*t
          return(xx,yy,zz)
        def pigment_tendril(t,u,v):
          pale=clamp((-v+.15)*2.5)
          fold=clamp(1-9*abs(math.sin(5*PI*t+.3*u)))
          return pigment(.28*pale,.96*pale,.94*clamp((1-pale)*.89+.18*fold))
        curve(species,'curved weight-bearing muscular tendril',joint,26,26,tendril,lambda t:(12 if adult else 10)*(1-.30*t),lambda t:(11 if adult else 9)*(1-.24*t),pigment_tendril)
        if forward:
          for k in range(3):
            t=.48+.17*k;cx,cy,cz=tendril(t)
            # Flattened integral suction pad has a recessed pigment center,
            # preserving a closed genus-zero physical part instead of a hole.
            def suction(p,a,cx=cx,cy=cy,cz=cz):
              u=math.cos(a);v=math.sin(a);r=wave(p)**.56
              return(cx+r*5.7*u,cy-5.8+3*p+r*.7*v,cz+r*5.6*v),pigment(.31*clamp(1-2*abs(p-.37)),.94*clamp(1-5*abs(p-.4)),.96*clamp(1-4*abs(p-.83)))
            mesh_part(species,'small shaped suction pad on forward tendril',joint,14,20,suction,0)
scene['source']='Original Minnesota Siphlet and Obelurk straight fossil orthocone with connected organic mantle, separate broad grasping fins, animated four tendrils and native face.'
sys.path.insert(0,str(Path(__file__).resolve().parent))
from obelurk_graspers import apply_obelurk_graspers
apply_obelurk_graspers(parts)
# Only the two revised fin surfaces in exact editable-source geometry.
fins={p['joint']:p for p in parts if p['species']=='obelurk' and p['name']=='broad grasping cephalopod fin'}
for ob in coll.objects:
 if ob['native_species']=='obelurk' and ob['native_part']=='broad grasping cephalopod fin':
  p=fins[ob['native_joint']]
  for i,(v,w) in enumerate(zip(p['positions'],p['pigments'])):
   ob.data.vertices[i].co=xyz(v)
   ob.data.color_attributes['NativePigmentWeights'].data[i].color=(*w,1)
  ob.data.update()
(out/'orthocone-family.json').write_text(json.dumps(dict(schema=1,parts=parts),separators=(',',':'))+'\n',encoding='utf8')
bpy.ops.wm.save_as_mainfile(filepath=str((out/'orthocone-family.blend').resolve()),compress=True)
print('ORTHOCONE_PARTS',len(parts),'vertices',sum(len(p['positions'])for p in parts))
