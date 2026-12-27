"""Original Minnesota Pendulop rocky pendulum mouse, authentic swept tail and weighted faceted stone."""
import bpy,bmesh,json,math,sys
from pathlib import Path
PI=math.pi
out=Path(sys.argv[sys.argv.index('--')+1]);out.mkdir(parents=True,exist_ok=True)
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
scene=bpy.context.scene;coll=bpy.data.collections.new('Northstar · original rocky pendulum mouse');scene.collection.children.link(coll)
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
 words={'pendulop':(3935,24870)}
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
  r*=1+.025*(.5+.5*math.cos(8*a+13*t))**3
  return tuple(p+r*(width(t)*u*lateral+depth(t)*f*normal)),colour(t,u,f)
 mesh_part(species,name,joint,rows,sides,sample,0)


species='pendulop'
# Original low blue rocky mouse torso with gold undercoat and several
# broad natural stone strata crossing the raised back.
def torso(t,a):
    u,f=math.cos(a),math.sin(a);r=wave(t)**.48
    facets=(.5+.5*math.cos(7*a+12*t))**8
    rib=(.5+.5*math.cos((t+.09*abs(u))*5.5*PI))**9
    x=r*(25+1.9*facets)*u
    yy=32+r*(22+2*facets)*f+1.8*r*rib*smoothstep((f-.1)*3)
    z=-42+78*t
    under=smoothstep((-.1-f)*3)
    gold=max(.89*under,.90*rib*smoothstep((f+.07)*2.8))
    return (x,yy,z),pigment(.04*facets,.96*gold,.94*(1-gold))
mesh_part(species,'faceted blue mouse torso and gold strata','body',38,34,torso,0)
# Tapered angular rocky mouse skull with broad golden muzzle front.
def skull(t,a):
    u,f=math.cos(a),math.sin(a);r=wave(t)**.47
    facets=(.5+.5*math.cos(7*a+8*t))**8
    x=r*(22-9*t+1.1*facets)*u
    yy=42-7*t+r*(19-8*t)*f
    z=7+50*t
    muzzle=smoothstep((t-.42)*4)*smoothstep((.4-f)*2.8)
    eye_back=smoothstep((abs(u)-.50)*3)*smoothstep((t-.35)*4)
    gold=max(.91*muzzle,.21*facets)
    return (x,yy,z),pigment(.05*facets,.95*gold,.96*max(1-gold,eye_back*.25))
mesh_part(species,'angular pendulum mouse skull and golden muzzle','head',34,34,skull,0)
for side in (-1,1):
    # The characteristic rounded auricles keep the blue rim and gold
    # inner fold integral to the same skin rather than sphere props.
    def ear(t,a):
        u,f=math.cos(a),math.sin(a);r=wave(t)**.48
        x=side*(17+4*t)+11*r*u
        yy=45+24*t
        z=16+4*t+6*r*f
        inner=smoothstep((f-.12)*3.4)*smoothstep((.74-abs(u))*3.0)
        return (x,yy,z),pigment(.07*inner,.96*inner,.95*(1-inner))
    mesh_part(species,'rounded gold-cupped blue ear','head',26,27,ear,0)
    owner='foot_left' if side<0 else 'foot_right'
    # Long spring-like mouse feet are original animated joint; broad
    # rear thigh and long thin foot physically connect.
    col=lambda t,u,f:pigment(.03,.83*smoothstep(f),.93*smoothstep((-f+.16)*3))
    curve(species,'spring coiled mouse hind haunch',owner,28,24,[(side*13,38,-14),(side*21,25,-19),(side*22,11,-3),(side*22,7,3)],lambda t:14-5*t,lambda t:12-4*t,col)
    def pad(t,a):
        u,f=math.cos(a),math.sin(a);r=wave(t)**.46
        x=side*22+10.5*r*u+side*4*t
        yy=7+r*6*f-2*t
        z=-19+51*t
        seam=(.5+.5*math.cos(3*PI*u))**9*smoothstep((t-.5)*4)
        return (x,yy,z),pigment(.05,.92*(1-.25*seam),.91*.25*seam)
    mesh_part(species,'long flattened leaping foot','foot_left' if side<0 else 'foot_right',30,26,pad,0)
    curve(species,'small gold tucked mouse forepaw','body',25,20,[(side*10,25,17),(side*12,16,25),(side*10,9,31)],lambda t:6-2*t,lambda t:5-1.4*t,col)
    # Low dark orbital foundation for native front eye root, preserving
    # actual occupied geometry just behind the moving pupil.
    def orbital(t,a):
        u,f=math.cos(a),math.sin(a);r=wave(t)**.5
        return (side*11+7*r*u,34+15*t,40+4.3*r*f),pigment(.035,.12,.94)
    mesh_part(species,'integrated blue orbital cheek root','head',22,22,orbital,0)
# Original giant pendulum return curve follows prior source formula
# exactly, then extends into the actual weight; same native RIGHT joint
# for both thin tail and end weight, preserving swing as one object.
ctrl=[]
for i in range(29):
    t=i/28;angle=t*4.39-1.17
    ctrl.append((36*(1-(1-t)**3),62+36*math.sin(angle),-9-51*math.cos(angle)))
# Slight near-constant radius around the major curve; its closed tapered
# ends overlap the body and the weight stem.
curve(species,'long original golden pendulum return curve','right',60,20,ctrl,lambda t:3.05,lambda t:2.65,lambda t,u,f:pigment(.08*smoothstep(f),.92,.05))
def bob(t,a):
    u,f=math.cos(a),math.sin(a);r=wave(t)**.36
    facet=1+.15*math.cos(6*a+2*t)
    x=38+(t-.5)*4+r*7.9*facet*u
    yy=54+23*t
    z=43+r*7.6*facet*f
    glint=math.exp(-((a-.66)/.31)**2-((t-.69)/.17)**2)
    edge=(.5+.5*math.cos(6*a+2*t))**9
    return (x,yy,z),pigment(.56*glint,.14*edge,.94*(1-.55*glint))
mesh_part(species,'solid faceted blue pendulum weight','right',28,24,bob,0)

scene['source']='Original Minnesota MN_347 rocky pendulum mouse: gold strata, cupped ears, powerful elongated jumping feet and original high golden return tail arc with solid blue gemstone bob, on original single tail owner.'
(out/'pendulop.json').write_text(json.dumps(dict(schema=1,parts=parts),separators=(',',':'))+'\n',encoding='utf8')
bpy.ops.wm.save_as_mainfile(filepath=str((out/'pendulop.blend').resolve()),compress=True)
print('parts',len(parts),'vertices',sum(len(p['positions'])for p in parts),'triangles',sum(len(p['indices'])//3 for p in parts))
