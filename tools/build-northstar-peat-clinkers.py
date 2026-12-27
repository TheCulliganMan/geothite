"""Original Minnesota peat clinker family: cracked obsidian peat slabs and swept flame tongues."""
import bpy,bmesh,json,math,sys
from pathlib import Path
PI=math.pi
out=Path(sys.argv[sys.argv.index('--')+1]);out.mkdir(parents=True,exist_ok=True)
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
scene=bpy.context.scene;coll=bpy.data.collections.new('Northstar Ã‚Â· original Minnesota peat clinker family');scene.collection.children.link(coll)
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
 words={'emberm':(8798,7372),'smoulden':(10780,12458),'cinderfen':(9789,15595)}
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




for n,species in enumerate(('emberm','smoulden','cinderfen'),1):
    h=14+21*n
    for k in range(n):
        def clinker(t,a,k=k):
            u,f=math.cos(a),math.sin(a);r=wave(t)**.24
            # Irregular char chunks girdle the hot seam. The entire seam
            # is recessed rather than pasted on a flat solid rock ring.
            crag=.6*math.sin(5*a+2*k)+.4*math.cos(9*a-2*k)
            fracture=(.5+.5*math.cos(9*a+5*t+2*k))**15
            seam=math.exp(-((t-.77-.055*math.sin(5*a+2*k))/.06)**2)
            rad=(29+4*k)*r*(.77+.33*t+.09*crag-.10*seam-.075*fracture)
            socket=max(0.,f)**2*.39*t if k==n-1 else 0
            return (u*rad,24+21*k+30*(t-.5)+r*(crag*2-u*6),f*rad*(.88-socket)),pigment(.15*seam,.78*seam,.74*(1-seam)*(1-.41*fracture)+.12*seam)
        mesh_part(species,'fractured peat clinker slab with recessed magma seam','body',36,54,clinker,0)
    def skull(t,a):
        u,f=math.cos(a),math.sin(a);r=wave(t)**.58
        chip=(.5+.5*math.cos(6*a+3*t))**8
        rad=24*r*(1-.10*chip)
        return (u*rad,h-13+27*t+r*u*2.8,5+22*r*f*(1-.12*chip)),pigment(.01,.07*chip,.81-.22*chip)
    mesh_part(species,'angular coal head beneath native visor','head',26,40,skull,0)
    for side in (-1,1):
        # Shaped fire from a cracked coal base, narrow swept tip and
        # nested hotter core gradient. Native crest recoil retained.
        curve(species,'angled heated brow ridge','head',20,20,[(side*4,h+4,21),(side*13,h+8,20),(side*23,h+12,17)],lambda t:2.7,lambda t:3.8,lambda t,u,f:pigment(.09,.83,.03))
        curve(species,'crown coal base with glowing chipped rim','crest',25,25,[(side*11,h+3,0),(side*15,h+12,0),(side*19,h+20,-2)],lambda t:11-2*t,lambda t:9.8-2*t,lambda t,u,f:pigment(.03,.78*smoothstep((t-.56)*3),.78*(1-smoothstep((t-.56)*3))))
        def ember(t,a,side=side):
            u,f=math.cos(a),math.sin(a);r=wave(t)**.62*(11-8.5*t)
            flutter=math.sin(5*t)
            glow=smoothstep((.74-t-abs(u)*.55)*4)
            return(side*(15+5*flutter+8*t)+u*r,h+14+(9+2*n)*t+r*flutter*.2,f*r-13*t*t),pigment(.69*glow,.91-.63*glow,.03)
        mesh_part(species,'swept ember flame with hot core','crest',30,30,ember,0)
        if n<3:
            foot='foot_left' if side==-1 else 'foot_right'
            curve(species,'heavy coal ankle and squat clinker toe',foot,27,29,[(side*10,27,0),(side*16,15,2),(side*21,8,6),(side*21,7,18)],lambda t:10-2*t,lambda t:8.7-2.4*t,lambda t,u,f:pigment(.015,.09*smoothstep(f),.81))
            for off in (-4,4):
                curve(species,'hot exposed clinker toe tip',foot,17,15,[(side*21+off,7,14),(side*21+off,5,18),(side*21+off,4,21)],lambda t:4.1-1.3*t,lambda t:3.8-1.2*t,lambda t,u,f:pigment(.05,.85,.06))
        if n>1:
            arm='left' if side==-1 else 'right';tip='tip_left' if side==-1 else 'tip_right'
            curve(species,'broken angular hanging coal forelimb',arm,29,27,[(side*26,h-3,1),(side*32,h-12,2),(side*37,h-24,5)],lambda t:13-2*t,lambda t:12-2*t,lambda t,u,f:pigment(.01,.07*smoothstep(f),.79))
            def fist(t,a,side=side):
                u,f=math.cos(a),math.sin(a);r=wave(t)**.55
                facet=(.5+.5*math.cos(5*a+2*t))**8
                seam=math.exp(-((t-.65-.06*math.sin(5*a))/.09)**2)
                return(side*(43-4*t)+u*r*(12-1.7*facet),h-42+30*t,8+f*r*13),pigment(.10*seam,.79*seam,.78*(1-seam)*(1-.17*facet)+.09*seam)
            mesh_part(species,'molten fissure through articulated coal fist',tip,30,36,fist,0)
    if n==3:
        def curl(t,a):
            u,f=math.cos(a),math.sin(a);r=wave(t)**.45*(5+16*t)
            seam=(.5+.5*math.cos(17*t-2*a))**24
            return(r*u+6*math.sin(8*t),29*t,r*f+5*math.cos(8*t)),pigment(.03*seam,.83*seam,.81*(1-seam)+.08*seam)
        mesh_part(species,'floating cinder spiral with hot helical fractures','body',34,32,curl,0)
        curve(species,'central taller cinder flame','crest',31,27,[(0,78,0),(-2,89,2),(-5,104,4)],lambda t:10-8*t,lambda t:7-5*t,lambda t,u,f:pigment(.22*smoothstep(f),.78,.02))
        curve(species,'central exposed flame heart','crest',21,21,[(-2,79,5),(0,90,7),(1,99,8)],lambda t:5-3*t,lambda t:4-2*t,lambda t,u,f:pigment(.82,.16,0))
scene['source']='Original Emberm/Smoulden/Cinderfen elemental peat clinker family with fractured slabs, recessed magma seams, tapered ember crests, evolving coal feet/forelimbs and cinder spiral. Exact native facial visor retained.'
(out/'peat-clinker-family.json').write_text(json.dumps(dict(schema=1,parts=parts),separators=(',',':'))+'\n',encoding='utf8')
bpy.ops.wm.save_as_mainfile(filepath=str((out/'peat-clinker-family.blend').resolve()),compress=True)
print('parts',len(parts),'vertices',sum(len(p['positions'])for p in parts),'triangles',sum(len(p['indices'])//3 for p in parts))

