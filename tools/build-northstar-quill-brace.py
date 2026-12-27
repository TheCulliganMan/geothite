"""Original northern quill-brace family; exact native pigments and brace-tail joints."""
import bpy,bmesh,json,math,sys
from pathlib import Path
PI=math.pi
out=Path(sys.argv[sys.argv.index('--')+1]);out.mkdir(parents=True,exist_ok=True)
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
scene=bpy.context.scene;coll=bpy.data.collections.new('Northstar · original quill-brace family');scene.collection.children.link(coll)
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
 # Studio-only materials use exact selected native RGB555 pigments.
 words={'bristub':(9784,6410),'latchquill':(25332,6443)}
 def rgb(w):return tuple(((w>>i)&31)/31 for i in (0,5,10))
 light,dark=map(rgb,words[species]);mat=bpy.data.materials.new(label);mat.diffuse_color=(*light,1);mat.use_nodes=True
 nodes=mat.node_tree.nodes;links=mat.node_tree.links;attr=nodes.new('ShaderNodeVertexColor');attr.layer_name='NativePigmentWeights';sep=nodes.new('ShaderNodeSeparateColor');links.new(attr.outputs['Color'],sep.inputs[0])
 channels=[]
 for j,c in enumerate(((1,1,1),light,dark)):
  scale=nodes.new('ShaderNodeVectorMath');scale.operation='SCALE';scale.inputs[0].default_value=c;links.new(sep.outputs[j],scale.inputs['Scale']);channels.append(scale.outputs['Vector'])
 add=nodes.new('ShaderNodeVectorMath');add.operation='ADD';links.new(channels[0],add.inputs[0]);links.new(channels[1],add.inputs[1])
 add2=nodes.new('ShaderNodeVectorMath');add2.operation='ADD';links.new(add.outputs['Vector'],add2.inputs[0]);links.new(channels[2],add2.inputs[1]);links.new(add2.outputs['Vector'],nodes.get('Principled BSDF').inputs['Base Color']);nodes.get('Principled BSDF').inputs['Roughness'].default_value=.65;me.materials.append(mat)

from mathutils import Vector
def clamp(v):return max(0.,min(1.,v))
def wave(t):return max(0.,math.sin(PI*t))
def smoothstep(v):v=clamp(v);return v*v*(3-2*v)
def curve(species,name,joint,rows,sides,control,width,depth,colour):
 # Piecewise smooth Catmull-Rom path and parallel transported transverse frame.
 control=[Vector(p) for p in control]
 def center(t):
  x=clamp(t)*(len(control)-1);i=min(len(control)-2,int(x));u=x-i
  a,b,c,d=control[max(i-1,0)],control[i],control[i+1],control[min(i+2,len(control)-1)]
  return .5*((2*b)+(-a+c)*u+(2*a-5*b+4*c-d)*u*u+(-a+3*b-3*c+d)*u*u*u)
 frames=[];prev=None
 for j in range(rows+1):
  t=j/rows;p=center(t);tangent=(center(min(1,t+.002))-center(max(0,t-.002))).normalized()
  if prev is None:
   lateral=tangent.cross(Vector((0,0,1))).normalized()
   if lateral.length<.5:lateral=tangent.cross(Vector((1,0,0))).normalized()
  else:
   lateral=prev.rotation_difference(tangent)@lateral
   lateral=(lateral-tangent*lateral.dot(tangent)).normalized()
  normal=lateral.cross(tangent).normalized();frames.append((p,lateral.copy(),normal));prev=tangent
 def sample(t,a):
  p,lateral,normal=frames[round(t*rows)];u=math.cos(a);f=math.sin(a);r=wave(t)**.48
  r*=1+.055*(.5+.5*math.cos(8*a+1.5*t))**4
  return tuple(p+r*(width(t)*u*lateral+depth(t)*f*normal)),colour(t,u,f)
 mesh_part(species,name,joint,rows,sides,sample,0)


for adult,species in enumerate(('bristub','latchquill')):
    def coat(t,u,f):
        # Directional fur shading using original four pigments only.
        tufts=(.5+.5*math.cos(23*t+4*u))**6
        dorsal=smoothstep((f+.15)*2.4)
        return pigment(.035*tufts,.87*(1-dorsal)*(1-adult*.88),.91*max(dorsal,.64*adult))
    def body(t,a):
        u,f=math.cos(a),math.sin(a);r=wave(t)**.51
        x=r*(34+3*adult)*u
        y=37+(29+3*adult)*r*f
        z=36-83*t
        # layered flank guard hairs, geometric rather than painted freckles
        fur=(.5+.5*math.cos(7*a+40*t))**9
        y+=fur*r*(1.5+.6*adult)*max(0,-f);x*=1+.025*fur
        return (x,y,z),coat(t,u,f)
    mesh_part(species,'tapered mottled porcupine torso','body',38,36,body,0)
    # Narrow tapered snout with full cheeks and a high orbital/forehead mass.
    # Native jaw, nose, expressive eyes and whiskers remain moving geometry.
    def skull(t,a):
        u,f=math.cos(a),math.sin(a);r=wave(t)**.53
        x=u*r*(27-11*t)
        y=43-7*t+f*r*(24-12*t)
        z=14+54*t
        mask=smoothstep((t-.42)*3)*smoothstep((.54-f)*2)
        cheek=smoothstep((f+.4)*2)*smoothstep((t-.15)*4)
        tufts=(.5+.5*math.cos(9*a+14*t))**7
        base=.8 if adult else .15
        return (x,y,z),pigment(.68*cheek*mask,.91*(1-base)*(1-mask*.45),.91*max(base,mask*.63)*(1-.65*cheek*mask)+.04*tufts)
    mesh_part(species,'tapered cheek skull and muzzle','head',36,34,skull,0)
    for side in (-1,1):
        def ear(t,a):
            u,f=math.cos(a),math.sin(a);r=wave(t)**.5
            x=side*(16+5*t)+8*r*u
            y=49+22*t
            z=32+3*t+6*r*f
            inner=smoothstep((f-.08)*3)*smoothstep((t-.25)*4)
            return (x,y,z),pigment(.03,.88*(1-inner)*(1-adult*.7),.95*max(inner,adult*.7))
        mesh_part(species,'rounded cupped ear','head',24,24,ear,0)
        # Four actual short independent tree-climbing feet.
        for front in (True,False):
            owner=('foot_' if front else 'hind_')+('left' if side<0 else 'right')
            z=26 if front else -23
            ctrl=[(side*21,41,z),(side*(24+2*adult),28,z-3),(side*25,15,z),(side*25,7,z+4)]
            curve(species,'grounded climbing limb',owner,20,18,ctrl,lambda t:11-5*t,lambda t:9-3*t,coat)
            def paw(t,a):
                u,f=math.cos(a),math.sin(a);r=wave(t)**.48
                x=side*25+11*r*u
                y=7+r*6*f
                zz=z-3+22*t
                crease=(.5+.5*math.cos(3*PI*u))**8*smoothstep((t-.4)*4)
                return (x,y,zz),pigment(.04,.86*(1-crease*.66)*(1-adult*.85),.91*max(crease*.72,.85*adult))
            mesh_part(species,'broad gripping pad with toe creases',owner,18,18,paw,0)
            for j in (-1,0,1):
                x=side*25+j*6
                curve(species,'curved climbing claw',owner,10,10,[(x,8,z+13),(x,6,z+19),(x,3,z+23)],lambda t:3.2-2.1*t,lambda t:2.6-1.5*t,lambda t,u,f:pigment(.90 if not adult else .15,.82*adult,.05))
    # Real thick brace tail with a broad flattened underside and overlapping
    # quills that continue into the original animate brush joint.
    curve(species,'thick swept bark brace tail','brush',34,30,[(0,36,-25),(2,19,-45),(22,29,-71),(26,43,-82)],lambda t:16-4*t,lambda t:11-2*t,coat)
    def keratin(t,u,f):
        # Bright keratin stripe on each ridge with a darker root, fine
        # longitudinal channels, and a pale rounded tip. Adult latch bars
        # turn green from their actual native palette, not fabricated metal.
        tip=smoothstep((t-.19)*2.3);long=(.5+.5*math.cos(6*PI*u))**10
        shade=.16*long+.17*smoothstep((-f-.2)*3)
        if adult:
            spine=smoothstep((.25-abs(u))*6)*smoothstep((t-.25)*5)
            edge=smoothstep((abs(u)-.64)*4)*tip
            return pigment(.09*edge,.95*tip*(1-shade*.75)*(1-.58*spine),.92*(1-tip)+shade*.63+.57*spine*tip)
        return pigment(.93*tip*(1-shade),.93*(1-tip)*.72,.88*(1-tip)*.43+.32*shade)
    for j in (-1,0,1):
        curve(species,'tail brace locking quill','brush',22,18,[(6+j*6,33,-41),(13+j*9,48,-52),(20+j*12,52,-70),(24+j*13,34 if adult else 49,-83+j*j*7)],lambda t:7-2*t,lambda t:4.4-1*t,keratin)
    # Overlapping broad curved hooked quill bars. Juvenile blunt ivory
    # caps are short and rounded. Adult bars are arched like spring latches,
    # longer and bent inward with three separate visible successive rows.
    for row,z in enumerate((14,-8,-27)):
        for x,y in [(-27,47),(-14,62),(0,68),(14,62),(27,47)]:
            side=1 if x>=0 else -1;flank=x*1.46
            rise=(34 if adult else 21)-abs(x)*.13+adult*(row-1)*2
            turn=(32 if adult else 19)+adult*row*2
            ctrl=[(x,y-9,z+7),(flank,y+rise*.80,z+3),(flank+side*1.8,y+rise,z-turn*.50),(flank*.82 if adult else flank*.97,y+(-4 if adult else 12),z-turn)]
            # Heavy broad straps taper toward closed rounded hooks, not thin
            # cones. Different profiles create obvious negative space.
            curve(species,'adult hooked quill bar' if adult else 'blunt ivory brace quill','body',22,18,ctrl,
                  lambda t:(9+1.5*adult)*(1-.18*t),lambda t:(5.4-.9*adult)*(1-.30*t),keratin)
    for side in (-1,1):
        curve(species,'swept frontal quill','head',22,18,
              [(side*3,57,37),(side*7,67,35),(side*8,81 if adult else 77,28),(side*9,92 if adult else 84,14)],
              lambda t:6.5-1.5*t,lambda t:4.5-1.2*t,keratin)

scene['source']='Original MN_298-299 quill brace evolution. Exact original native pigments and canonical native limb/brush/head joints. Rounded ivory juvenile quill straps and broad green adult recurved latches. Animated face assembled in Rust.'
(out/'quill-brace-family.json').write_text(json.dumps(dict(schema=1,parts=parts),separators=(',',':'))+'\n',encoding='utf8')
bpy.ops.wm.save_as_mainfile(filepath=str((out/'quill-brace-family.blend').resolve()),compress=True)
print('parts',len(parts),'vertices',sum(len(p['positions'])for p in parts),'triangles',sum(len(p['indices'])//3 for p in parts))
