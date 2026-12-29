"""Original Minnesota greater prairie-chicken drumming family, physical feather fan and throat resonators."""
import bpy,bmesh,json,math,sys
from pathlib import Path
PI=math.pi
out=Path(sys.argv[sys.argv.index('--')+1]);out.mkdir(parents=True,exist_ok=True)
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
scene=bpy.context.scene;coll=bpy.data.collections.new('Northstar · original prairie chicken drumming family');scene.collection.children.link(coll)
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
 words={'pipboom':(13086,4366),'boomruff':(7774,4330),'prairondo':(6651,4299)}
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
  if species=='pipboom' and name=='swept prairie display ear feather':
   # The source chick has broad, flattened dark corn-husk crests,
   # not two pale tubular hair strands. Expand the middle blade but
   # retain its terminal height, planted root, and owner.
   flare=smoothstep((t-.20)*5)*smoothstep((.91-t)*5)
   old_y=q.y
   q=p+r*(width(t)*u*lateral*(1+.68*flare)+depth(t)*f*normal*(1-.42*flare))
   q.y=old_y
  return tuple(q),colour(t,u,f)
 mesh_part(species,name,joint,rows,sides,sample,0)


for stage,species in enumerate(('pipboom','boomruff','prairondo')):
    chick=stage==0;adult=stage==2
    wing_span=(21,25,30)[stage]
    fan=(2,3,5)[stage]
    height=(66,89,111)[stage]
    pouch=(11,17,22)[stage]
    def torso(t,a):
        u,f=math.cos(a),math.sin(a);r=wave(t)**(.46 if chick else .60)
        plumage=(.5+.5*math.cos(8*a+38*t))**8
        x=r*(25 if chick else 27 if not adult else 31)*u*(1+.03*plumage)
        yy=35+4*t+r*(24 if chick else 24+stage)*f
        z=-27+57*t
        front=smoothstep((t-.35)*3)*smoothstep((.36-f)*3)
        bars=(.5+.5*math.cos(8*PI*t+4*u))**8
        dark=clamp(.36*(1-front)+.24*bars+.2*plumage)
        if chick:
            # Broad chestnut back/underside blocks match the packed art;
            # keep the sunny breast instead of spraying mud everywhere.
            flank=smoothstep((abs(u)-.52)*4)
            rear=smoothstep((.61-t)*5)
            dark=max(dark,.91*max(flank*rear,.92*smoothstep((-f-.23)*3)))
        return (x,yy,z),pigment(.22*front*(1-dark),.94*(1-dark),.93*dark)
    mesh_part(species,'barred rounded prairie chicken torso','body',36,38,torso,0)
    def neck(t,a):
        u,f=math.cos(a),math.sin(a);r=wave(t)**.53
        x=r*(16 if chick else 18)*u
        yy=41+34*t
        z=9+4*t+r*14*f
        bars=(.5+.5*math.cos(13*t+4*a))**7
        pale=smoothstep((f+.2)*4)
        return (x,yy,z),pigment(.08*pale,.93*pale*(1-.37*bars),.96*(1-pale)+.30*bars)
    mesh_part(species,'curved barred drum bird neck','body',26,28,neck,0)
    def skull(t,a):
        u,f=math.cos(a),math.sin(a);r=wave(t)**.50
        x=r*(21 if chick else 22)*u
        yy=47+38*t
        z=14+r*20*f
        cheek=smoothstep((f+.15)*3)*smoothstep((.76-t)*4)
        stripe=smoothstep((t-.58)*4)*(1-smoothstep((f+.2)*3))
        felt=(.5+.5*math.cos(8*a+21*t))**7
        dark=clamp((.12 if chick else .60)*(1-cheek)+.28*stripe+.10*felt)
        if chick:
            # White-gold cheek with a bold rusty rear crown and angular
            # brow-feather boundary like the original 2D profile.
            dark=max(dark,.93*smoothstep((.30-f)*4)*smoothstep((t-.39)*5))
            cheek=max(cheek,.86*smoothstep((f-.38)*4)*smoothstep((.73-t)*7))
        return (x,yy,z),pigment(.12*cheek,.95*(1-dark),.93*dark)
    mesh_part(species,'expressive prairie chicken skull and cheek','head',32,34,skull,0)
    # Actual substantial rectrices. Tail is a genuine overlapping fan with
    # fine central shafts, contrasting dark bars and raised fine barb lines.
    # Juvenile 5, mid 7 and adult 11 progressively broaden.
    for i in range(-fan,fan+1):
        side=1 if i>=0 else -1
        edge=abs(i)
        root=Vector((i*1.4,21,-12))
        end=Vector((i*(14 if adult else 12),height-2*edge*edge,-49+3*edge))
        axis=(end-root).normalized();across=Vector((0,0,1)).cross(axis).normalized();normal=axis.cross(across).normalized()
        def feather(t,a):
            u,f=math.cos(a),math.sin(a);r=wave(t)**.28
            mid=root.lerp(end,t)+Vector((i*2.1*wave(t),4*wave(t),-6*wave(t)))
            width=(11.5 if chick else 14.5 if not adult else 16)*r*(.35+.91*t)
            shaft=math.exp(-(u/.10)**2)*smoothstep((t-.06)*5)
            bar1=math.exp(-((t-.73-.05*abs(u))/.075)**2)
            bar2=math.exp(-((t-.39-.06*abs(u))/.073)**2)*(.50 if chick else .84)
            barb=(.5+.5*math.cos((t-.09*abs(u))*58))**8
            edge_ink=smoothstep((abs(u)-.80)*5)*smoothstep((t-.22)*4)
            depth=(1.8+.8*shaft+.3*barb)*r
            p=mid+across*(u*width)+normal*(f*depth+1.4*r*u*u)
            shade=max(bar1,bar2,.89*edge_ink,.15*barb)
            white=.25*shaft*(1-shade*.9)+.04*smoothstep((t-.76)*5)
            if chick:
                shade=max(shade,.98*smoothstep((abs(u)-.48)*4),.89*bar1,.72*bar2)
                white*=.5
            return tuple(p),pigment(white,.96*(1-shade)*(1-white),(.97 if chick else .53)*shade)
        mesh_part(species,'broad barred resonating tail rectrix','body',22,20,feather,0)
    for side in (-1,1):
        # Living pair of throat resonators from tiny chick pouches to
        # inflated adult orange drum sacs, with ribbed membrane and dark rim.
        def sac(t,a):
            u,f=math.cos(a),math.sin(a);r=wave(t)**.52
            x=side*(pouch+3)+pouch*r*u
            yy=43-pouch+2*pouch*t
            z=24+(pouch-1)*r*f
            shade=smoothstep((-f-.1)*3)*.65
            bands=(.5+.5*math.cos(8*a+2*t))**7
            ring=smoothstep((abs(t-.5)-.30)*8)*.71
            shade=max(shade,ring,.13*bands)
            if chick: shade=max(shade,.91*smoothstep((f+.38)*3))
            white=(.12 if chick else .54)*math.exp(-((t-.69)/.17)**2-((a-.62)/.35)**2)
            return (x,yy,z),pigment(white,.91*(1-shade)*(1-white),.96*shade)
        mesh_part(species,'inflated living booming throat resonator','body',30,30,sac,0)
        owner='crest' if side<0 else 'crest_right'
        color=lambda t,u,f:pigment(.09*smoothstep(f),.92*smoothstep((.30-abs(u))*5),.95*(1-smoothstep((.30-abs(u))*5)))
        if chick:
            color=lambda t,u,f:pigment(.025,.86*smoothstep((.22-abs(u))*5)*(1-smoothstep((t-.59)*5)),.95*(1-smoothstep((.22-abs(u))*5)*(1-smoothstep((t-.59)*5))))
        curve(species,'swept prairie display ear feather',owner,24,20,[(side*8,69,7),(side*13,80,1),(side*20,88 if chick else 94,-8),(side*27,87 if chick else 99,-15)],lambda t:5.7-1.4*t,lambda t:2.8-1.1*t,color)
        arm='left' if side<0 else 'right'
        def wing(t,a):
            u,f=math.cos(a),math.sin(a);r=wave(t)**.5
            x=side*(18+wing_span*.30*t)+r*10*u
            yy=20+34*t+r*3*f
            z=-16+r*18*f
            bands=(.5+.5*math.cos((t+.10*u)*30))**7
            shade=clamp(.3+.55*bands)
            if chick: shade=max(shade,.9*smoothstep((.38-f)*4))
            return (x,yy,z),pigment(.12*smoothstep((f-.4)*3),.86*(1-shade),.95*shade)
        mesh_part(species,'barred wing shoulder and coverts','left' if side<0 else 'right',24,24,wing,0)
        for j in range(3):
            def vane(t,u,f):
                stripe=(.5+.5*math.cos(12*t+2*u))**8
                shaft=smoothstep((.18-abs(u))*5)
                if chick:
                    stripe=max(stripe,.94*smoothstep((abs(u)-.49)*4))
                return pigment(.38*shaft,.92*(1-stripe)*(1-shaft*.5),.92*stripe)
            curve(species,'overlapping barred wing feather',arm,20,16,[(side*20,49,6),(side*(23+j*3),37,-7),(side*(26+6*j),23-j*4,-16)],lambda t:7-2.6*t,lambda t:2.9-1.2*t,vane)
        foot='foot_left' if side<0 else 'foot_right'
        toe_col=lambda t,u,f:pigment(.035,.29*smoothstep(f),.92)
        curve(species,'scaled kicking bird ankle',foot,20,18,[(side*12,31,-4),(side*12,17,1),(side*12,6,1)],lambda t:6-2.1*t,lambda t:5-1.6*t,toe_col)
        for j in (-1,0,1):
            curve(species,'individual stamping prairie toe',foot,15,12,[(side*12,6,1),(side*12+j*5,5,10),(side*12+j*8,4,17-4*abs(j))],lambda t:3.7-1*t,lambda t:3.1-.8*t,toe_col)
            curve(species,'curved stamping claw',foot,10,10,[(side*12+j*8,4,15-4*abs(j)),(side*12+j*8,4,19-4*abs(j)),(side*12+j*8,1.5,21-4*abs(j))],lambda t:2.2-1.1*t,lambda t:1.9-.9*t,lambda t,u,f:pigment(.26,.27,.65))

scene['source']='Original Minnesota MN_113/114/115 drum prairie chicken species: increasingly large barred tail fan, booming membrane, swept display ear feather and articulated stamping feet. Exact original native pigment banks; dynamic eyes and beak remain native.'
(out/'prairie-drum-family.json').write_text(json.dumps(dict(schema=1,parts=parts),separators=(',',':'))+'\n',encoding='utf8')
bpy.ops.wm.save_as_mainfile(filepath=str((out/'prairie-drum-family.blend').resolve()),compress=True)
print('parts',len(parts),'vertices',sum(len(p['positions'])for p in parts),'triangles',sum(len(p['indices'])//3 for p in parts))
