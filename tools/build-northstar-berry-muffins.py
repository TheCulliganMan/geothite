"""Original Minnesota berry muffin family: frosted berry calyx, fluted paper and cracked baked crust."""
import bpy,bmesh,json,math,sys
from pathlib import Path
PI=math.pi
out=Path(sys.argv[sys.argv.index('--')+1]);out.mkdir(parents=True,exist_ok=True)
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
scene=bpy.context.scene;coll=bpy.data.collections.new('Northstar Â· original Minnesota berry muffin family');scene.collection.children.link(coll)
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
 words={'berryboo':(29229,15621),'muffiend':(12955,17607)}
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
  q=p+r*(width(t)*u*lateral+depth(t)*f*normal)
  if species=='muffiend' and name=='ivory jagged tooth':
   # Fangs actually grow out of the baked upper crust. Before,
   # every tooth mesh had zero real vertices inside the cake.
   # Keep the existing forward tips and exact native head bounds.
   seat=clamp(1-t/.42)**1.2
   q.z-=8.2*seat
   q.y+=2.0*seat
   q.y-=2.5*clamp((t-.40)*1.67)*(1 if round(p.x/8)%2==0 else .25)
  return tuple(q),colour(t,u,f)
 mesh_part(species,name,joint,rows,sides,sample,0)



for baked,species in enumerate(('berryboo','muffiend')):
    # Real folded fluting and slightly squashed berries retain the exact
    # approved blueberry-to-muffin silhouette, rather than stock spheres.
    if baked:
        def wrapper(t,a):
            u,f=math.cos(a),math.sin(a);r=wave(t)**.20
            pleat=math.cos(16*a)
            radius=r*(24+12*t+3.5*pleat)
            return(radius*u,14+42*t+r*2*pleat*t,radius*f),pigment(.04,.69-.22*pleat,.20+.34*pleat)
        mesh_part(species,'sixteen crimped baking-paper pleats','body',25,80,wrapper,0)
        def crust(t,a):
            u,f=math.cos(a),math.sin(a);r=wave(t)**.56
            fissure=(.5+.5*math.cos(7*a+3*t))**16
            crumb=(.5+.5*math.sin(32*a+73*t))**8*(.5+.5*math.cos(27*a-52*t))**6
            radius=r*(41-2.8*fissure+2.7*crumb)
            # Jagged sloped baked lobes split along the original
            # diagonal crown crack. Preserve the outer head envelope
            # at cardinal azimuths, carving actual interior furrows.
            side_mask=clamp((.96-max(abs(u),abs(f)))*8)
            crack=clamp((.14-abs(u-.12-.54*(t-.48)))*10)*clamp((t-.34)*3.4)*clamp((f+.12)*3.0)*r
            jag=(.5+.5*math.cos(9*a+5*t))**4
            notch=side_mask*clamp((t-.17)*3)*clamp((.9-t)*4)*r
            radius*=1-.07*jag*notch
            y=39+47*t+r*(2.8*math.sin(5*a)-4.0*fissure)-9.0*crack-2.0*jag*notch
            split=clamp(.9*crack+.56*fissure+.18*jag*notch)
            return(radius*u,y,radius*f*.84),pigment(.10+.30*crumb*(1-split),.81*(1-split),.07+.45*split)
        mesh_part(species,'deeply split uneven baked muffin crust','head',40,64,crust,0)
        for i,(x,y,z) in enumerate(((-28,74,13),(-15,82,-12),(0,85,14),(17,82,-14),(29,73,16),(5,76,-26))):
            def berry(t,a,x=x,y=y,z=z,i=i):
                u,f=math.cos(a),math.sin(a);r=wave(t)**.66
                lobe=(.5+.5*math.cos(5*a))**3
                shine=(.5+.5*math.cos(a-2.3))**7*wave(t)
                U=math.copysign(abs(u)**.70,u);F=math.copysign(abs(f)**.78,f)
                return (x+r*U*(7.9+.5*lobe),y-5+13*t+r*lobe,z+r*F*(7.5+.6*lobe)),pigment(.10*shine,.12*shine,.88-.18*shine)
            mesh_part(species,f'baked blueberry {i+1}','crest',18,24,berry,0)
        for i in range(-2,3):
            curve(species,'ivory jagged tooth','head',15,13,[(i*8,60,34),(i*8+.6,56,36),(i*8,52,35)],lambda t:3.7*(1-.75*t),lambda t:2.4*(1-.70*t),lambda t,u,f:pigment(.90,.08,0))
    else:
        def blueberry(t,a):
            u,f=math.cos(a),math.sin(a);r=wave(t)**.48
            uneven=1+.03*math.cos(5*a)+.012*math.sin(18*a+47*t)
            rad=r*33*uneven
            bloom=(.5+.5*math.cos(a-2.0))**4*(.5+.5*math.sin(PI*t))
            mott=(.5+.5*math.sin(17*a+37*t))**13
            return(rad*u,12+66*t,rad*f),pigment(.10*bloom,.18+.62*bloom+.05*mott,.79-.65*bloom-.08*mott)
        mesh_part(species,'blueberry with native wax bloom and mottling','head',42,60,blueberry,0)
        for side in (-1,1):
            curve(species,'folded rear basal leaf','body',23,24,[(0,31,-10),(side*12,24,-19),(side*23,14,-24),(side*24,12,-22)],lambda t:12*(1-.5*t),lambda t:5*(1-.4*t),lambda t,u,f:pigment(.04,.18*smoothstep(f),.82))
        for i in range(5):
            a=2*PI*i/5
            xx,zz=math.cos(a),math.sin(a)
            curve(species,'five-point folded blueberry crown sepal','crest',27,24,[(0,67,0),(xx*10,75,zz*10),(xx*19,87,zz*16),(xx*23,91,zz*19)],lambda t:9*(1-.65*t),lambda t:4.1*(1-.65*t),lambda t,u,f:pigment(.025,.23*smoothstep(f),.74))
    for side,arm,tip in [(-1,'left','tip_left'),(1,'right','tip_right')]:
        curve(species,'short curved blueberry arm',arm,24,22,[(side*20,36,4),(side*29,36,8),(side*38,36,13),(side*42,36,16)],lambda t:7.4-.6*t,lambda t:6.4-.4*t,lambda t,u,f:pigment(.02,.24*smoothstep(f),.74))
        def calyx(t,a):
            u,f=math.cos(a),math.sin(a);r=wave(t)**.54
            lobes=(.5+.5*math.cos(5*a))**2
            rad=r*(12+2.4*lobes)
            star=smoothstep((t-.68)*6)*(.32+.68*lobes)
            if baked:
                return(side*(39+5*t)+u*rad,36-f*rad,9+20*t+r*(3+2.5*lobes)),pigment(.06*star,.12+.52*(1-star)*clamp((.64-t)*3),.86-.43*(1-star)*clamp((.64-t)*3))
            return(side*(39+5*t)+u*rad,36-f*rad,9+20*t+r*(3+2.5*lobes)),pigment(.04*star,.14+.58*star,.77-.56*star)
        mesh_part(species,'five-lobed wrist berry calyx',tip,26,34,calyx,0)
scene['source']='Original Berryboo/Muffiend: waxy native blueberry bloom, five-point folded calyx, crimped baking-paper pleats and split crust, baked berries and dynamic native face preserved.'
(out/'berry-muffin-family.json').write_text(json.dumps(dict(schema=1,parts=parts),separators=(',',':'))+'\n',encoding='utf8')
bpy.ops.wm.save_as_mainfile(filepath=str((out/'berry-muffin-family.blend').resolve()),compress=True)
print('parts',len(parts),'vertices',sum(len(p['positions'])for p in parts),'triangles',sum(len(p['indices'])//3 for p in parts))
