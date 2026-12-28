"""Original Minnesota runestone guardian: cracked obsidian peat slabs and swept flame tongues."""
import bpy,bmesh,json,math,sys
from pathlib import Path
PI=math.pi
out=Path(sys.argv[sys.argv.index('--')+1]);out.mkdir(parents=True,exist_ok=True)
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
scene=bpy.context.scene;coll=bpy.data.collections.new('Northstar Ã‚Â· original Minnesota runestone guardian');scene.collection.children.link(coll)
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
 words={'kensigard':(17080,13641)}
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





species='kensigard'
# Geometry engraved into the original fictional native rune plane.
def distance(px,py,x0,y0,x1,y1):
    vx,vy=x1-x0,y1-y0
    t=clamp(((px-x0)*vx+(py-y0)*vy)/(vx*vx+vy*vy))
    return math.hypot(px-x0-t*vx,py-y0-t*vy)
def stele_shape(t,a):
    u,f=math.cos(a),math.sin(a)
    # Preserve the broad lower profile while sharpening the upper angular
    # cap into the sloping stone tablet seen in the original, not a pillow.
    crown=smoothstep((t-.68)/.28)
    bevel=wave(t)**(.085-.050*crown)
    k=(abs(u)**10+abs(f)**10)**-.1
    chip=(.5+.5*math.cos(17*t+3*a))**9*(.5+.5*math.sin(11*a-5*t))**4
    x=max(-26.02497,min(26.02496,27*k*bevel*u*(1-.08*t-.10*chip)))
    y=16+78*t+bevel*x*.30*smoothstep((t-.70)*5)
    z=11+17*k*bevel*f
    return x,y,z,u,f,bevel,chip
# Keep the original physical top bound through the sharper native cap.
cap_max=max(stele_shape(j/67,2*PI*i/64)[1]for j in range(68)for i in range(1 if j in (0,67)else 64))
def stele(t,a):
    x,y,z,u,f,bevel,chip=stele_shape(t,a)
    if y>76:y=76+(y-76)*(96.08814-76)/(cap_max-76)
    glyph=0.;socket=0.;bed=0.
    if f>.22:
        # Four distinct, fictional native tablet marks: the top chevron,
        # central diamond+stem, and two detached flanking angular runes.
        # Unlike the old single joined star these read separately.
        lines=[(0,20,0,34),(0,34,-7,42),(-7,42,0,50),(0,50,7,42),(7,42,0,34),
               (-7,57,0,62),(0,62,7,57)]
        for side in (-1,1):lines.extend([(side*21,32,side*14,41),(side*14,41,side*21,49)])
        d=min(distance(x,y,*seg)for seg in lines)
        glyph=smoothstep((2.25-d)/1.35)*smoothstep((f-.22)*4)
        # Separate the carved eye notches with the original broad sandstone
        # nose. Relief is real cut into a natural raised stone ocular bed.
        eye_dist=distance(abs(x),y,6,70,18,75)
        bed=smoothstep((10.0-eye_dist)/4.2)*smoothstep((f-.22)*4)
        socket=smoothstep((5.4-eye_dist)/2.0)*smoothstep((f-.22)*4)
        z+=3.25*bed-2.2*socket-3.5*glyph
    grain=(.5+.5*math.cos(13*a+55*t))**20*(.5+.5*math.sin(39*a-70*t))**10
    cut=clamp(chip*.6+grain*.35)
    ink=max(glyph,.95*socket)
    slate=smoothstep((abs(u)-.80)*6)
    return(x,y,z),pigment(.035*(1-ink),.93*(1-ink)*(1-.24*cut)*(1-.86*slate),.08+.78*slate*(1-ink)+.23*cut*(1-ink))
mesh_part(species,'deeply incised fictional rune on chipped sandstone stele','head',67,64,stele,0)
def backing(t,a):
    u,f=math.cos(a),math.sin(a)
    upper=smoothstep((t-.72)/.28)
    r=wave(t)**(.125-.065*upper)
    k=(abs(u)**8+abs(f)**8)**-.125
    x=27*k*r*u
    y=8+84*t+x*.21*upper*r
    z=-5+23*k*r*f
    fracture=0.
    if f<-.15:
        # Long discontinuous diagonal fissures in the actual clay-colored
        # rear plane, rather than a single blurry stylized black crack.
        segs=[(18,84,7,76),(7,76,-6,68),(-6,68,-14,61),
              (14,54,3,46),(3,46,-12,34)]
        d=min(distance(x,y,*seg)for seg in segs)
        fracture=smoothstep((2.15-d)/1.35)
        z+=2.7*fracture
    speck=(.5+.5*math.sin(33*t+13*a))**12
    slate=smoothstep((abs(u)-.77)*6)
    pale=.95*(1-fracture)*(1-.90*slate)*(1-.12*speck)
    dark=.87*slate*(1-fracture)+.11*(1-fracture)+.15*fracture
    return(x,y,z),pigment(.012,pale,dark)
mesh_part(species,'weathered broad rear slab and incised branching fracture','body',54,52,backing,0)
for side in (-1,1):
    foot='foot_left' if side==-1 else 'foot_right';arm='left' if side==-1 else 'right'
    def toe(t,a,side=side):
        u,f=math.cos(a),math.sin(a);r=wave(t)**.16
        k=(abs(u)**6+abs(f)**6)**(-1/6)
        return(side*(22+3*(1-t))+15*k*r*u,1+19*t,4+18*k*r*f),pigment(.03,.75-.28*(1-t),.18+.21*(1-t))
    mesh_part(species,'broad beveled sandstone foot',foot,25,28,toe,0)
    def shoulder(t,a,side=side):
        u,f=math.cos(a),math.sin(a);r=wave(t)**.22
        k=(abs(u)**8+abs(f)**8)**(-1/8)
        fault=(.5+.5*math.cos(6*a+2*t))**8
        x=max(-48.93374,min(48.93374,side*(38-7*t)+14*k*r*u))
        front=smoothstep((f+.11)*2.1)
        return(x,23+40*t,2+16*k*r*f),pigment(.018,.92*front*(1-.32*fault),.92*(1-front)+.14*fault*front)
    mesh_part(species,'sloping fractured articulated stone arm',arm,36,36,shoulder,0)
    curve(species,'worn sandstone front arm face',arm,26,25,[(side*37,31,14),(side*37,44,15),(side*34,56,13)],lambda t:9-2*t,lambda t:2.1-.45*t,lambda t,u,f:pigment(.10*smoothstep(f),.83-.10*smoothstep(f),.04))
    curve(species,'raised brow ridge around native eyes','head',23,22,[(side*1,78,26),(side*11,81,28.5),(side*23,84,26)],lambda t:3.6,lambda t:2.0,lambda t,u,f:pigment(.14*smoothstep(f),.78,.05))
scene['source']='Original Kensigard sandstone guardian: carved native fictional rune, fractured rear stele, bevelled sandstone feet, articulated arms and native visor.'
(out/'kensigard.json').write_text(json.dumps(dict(schema=1,parts=parts),separators=(',',':'))+'\n',encoding='utf8')
bpy.ops.wm.save_as_mainfile(filepath=str((out/'kensigard.blend').resolve()),compress=True)
print('parts',len(parts),'vertices',sum(len(p['positions'])for p in parts),'triangles',sum(len(p['indices'])//3 for p in parts))
