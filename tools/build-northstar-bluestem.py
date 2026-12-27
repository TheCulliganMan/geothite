"""Original Minnesota bluestem grass duel family: living folded blades, root toes and three-stem progression."""
import bpy,bmesh,json,math,sys
from pathlib import Path
PI=math.pi
out=Path(sys.argv[sys.argv.index('--')+1]);out.mkdir(parents=True,exist_ok=True)
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
scene=bpy.context.scene;coll=bpy.data.collections.new('Northstar · original bluestem grass dueling family');scene.collection.children.link(coll)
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
 words={'bluestip':(15121,10630),'stembolt':(19182,11589),'prairion':(14135,13701)}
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


# A blade is a real thin variable-width folded plant membrane. Veins in
# the vertex pigment align to physical ridges on the closed leaf loft.
def blade(species,label,joint,points,width,thick,stage,rows=24,sides=20):
    pts=[Vector(p) for p in points]
    def path(t):
        x=clamp(t)*(len(pts)-1);i=min(len(pts)-2,int(x));u=x-i
        a,b,c,d=pts[max(i-1,0)],pts[i],pts[i+1],pts[min(i+2,len(pts)-1)]
        return .5*(2*b+(-a+c)*u+(2*a-5*b+4*c-d)*u*u+(-a+3*b-3*c+d)*u*u*u)
    frames=[];prev=None
    for j in range(rows+1):
        t=j/rows;p=path(t);tangent=(path(min(1,t+.002))-path(max(0,t-.002))).normalized()
        if prev is None:
            side=tangent.cross(Vector((0,0,1))).normalized()
            if side.length<.5:side=tangent.cross(Vector((1,0,0))).normalized()
        else:
            side=prev.rotation_difference(tangent)@side
            side=(side-tangent*side.dot(tangent)).normalized()
        norm=side.cross(tangent).normalized()
        frames.append((p,side.copy(),norm));prev=tangent
    def sample(t,a):
        p,side,norm=frames[round(t*rows)]
        u,f=math.cos(a),math.sin(a)
        r=wave(t)**(.73 if stage==0 else .84)
        r*=1.14-.44*t
        vein=math.exp(-(u/.10)**2)
        edge=smoothstep((abs(u)-.74)*5)
        minor=(.5+.5*math.cos((t-abs(u)*.14)*48))**12*smoothstep((abs(u)-.12)*5)
        fold=(.33+.26*stage)*width*r*u*u
        p=p+side*(u*width*r)+norm*(f*thick*r+fold+vein*.9*r+.40*minor*r)
        dark=max(.92*edge,.78*vein,.35*minor,.55*smoothstep((-f-.12)*3))
        pale=.18*smoothstep((f+.1)*3)*vein*(1-dark*.4)
        return tuple(p),pigment(pale,.94*(1-dark)*(1-pale),.92*dark)
    mesh_part(species,label,joint,rows,sides,sample,0)

for stage,species in enumerate(('bluestip','stembolt','prairion')):
    sprout=stage==0;mature=stage==2;y=47 if sprout else 64;width=20 if sprout else 15
    # Continuous tapered grass sheath torso, triangular leaf-plated
    # chest and strong narrowed waist. First stage round and compact;
    # warrior stage taller reed stem, mature broad angular blade shoulders.
    def body(t,a):
        u,f=math.cos(a),math.sin(a);r=wave(t)**.50
        seam=(.5+.5*math.cos(4*a+7*t))**9
        ripple=(1-.12*seam)
        x=r*(17 if sprout else 16+5*mature)*(0.75+.37*t)*u*ripple
        yy=12+(y-7)*t
        z=-3+3*t+r*(12+2*mature)*f*ripple
        chest=smoothstep((f-.05)*4)*smoothstep((t-.2)*4)
        midriff=smoothstep((.42-t)*4)
        dark=max(.85*(1-chest),.30*seam,.34*midriff)
        return (x,yy,z),pigment(.08*chest,.94*chest*(1-dark*.6),.93*dark)
    mesh_part(species,'tapered living stem torso with leaf seam','body',32,30,body,0)
    def skull(t,a):
        u,f=math.cos(a),math.sin(a);r=wave(t)**.48
        x=r*(width+2*mature)*u*(1+.12*smoothstep((.52-t)*3))
        yy=y-16+33*t+2*mature*r*abs(u)
        z=7+f*r*(17+1*mature)
        visor=smoothstep((f+.06)*3)*smoothstep((.83-t)*4)
        ridge=(.5+.5*math.cos(4*a+5*t))**8
        dark=max(.93*(1-visor),.20*ridge)
        return (x,yy,z),pigment(.10*visor,.93*visor,.90*dark)
    mesh_part(species,'angular leaf-crested expressive skull','head',30,30,skull,0)
    # Three leaves are the primary native signal; mature long swept
    # crown and extra side vanes create the original duelist silhouette.
    rake=-32 if mature else 0
    blade(species,'central three-stem crown leaf','crest',[(0,y+8,8),(rake*.20+4,y+23,7),(rake*.65+3,y+37,-1),(rake,y+45,-7)],8.2 if sprout else 9.5,2.4,stage)
    for side in (-1,1):
        crest='crest' if side<0 else 'crest_right'
        blade(species,'lateral three-stem crown leaf',crest,[(0,y+8,7),(rake*.16+side*10,y+19,6),(rake*.65+side*20,y+30+side,-8),(rake+side*27,y+35+3*side,-17)],8.6 if sprout else 9.5,2.3,stage)
        if mature:
            blade(species,'mature swept outer crown vane',crest,[(0,y+3,2),(side*15,y+11,-4),(side*26,y+16,-17),(side*39,y+16,-29)],9,2.2,stage)
        blade(species,'tapered cheek leaf flare','head',[(side*6,y-6,21),(side*(width-1),y-5,16),(side*(width+6),y-3,6)],5.3,2,stage,24,20)
        # Crossed overlapping leaf sheaths, not round ball clothing.
        blade(species,'overlapping diagonal chest sheath','body',[(side*10,y-13,-3),(side*7,y-20,12),(-side*7,y/2,16)],6.2 if not mature else 8.,2.6,stage)
        blade(species,'curved back stem sheath','body',[(side*9,y-9,3),(side*4,y-23,-10),(-side*5,17,-16)],6.1,2.2,stage)
        # Small sprout leaves replace arms; mature form has two elbows,
        # long articulated stalk arms, and sickle-like folded grass swords.
        arm='left' if side<0 else 'right';tip='tip_left' if side<0 else 'tip_right'
        if sprout:
            blade(species,'small reaching seedling leaf arm',arm,[(side*8,25,2),(side*18,30,4),(side*31,42+7*side,5),(side*42,50+9*side,3)],12,2.5,stage)
        else:
            elbow=(side*29,y-14,side*7)
            wrist=(side*44,69 if mature else 44,side*11)
            paint=lambda t,u,f:pigment(.05*smoothstep(f),.72*smoothstep((f+.15)*3),.93*smoothstep((-f-.09)*3))
            curve(species,'jointed living blade-bearing stalk',arm,26,22,[(side*5,45,0),elbow,(side*35,wrist[1]-5,side*9),wrist],lambda t:7.6-2.2*t,lambda t:6-1.2*t,paint)
            end=(side*68,21 if mature else 30,side*13+19)
            blade(species,'curved fighting grass blade',tip,[(side*37,wrist[1],side*9),(side*49,wrist[1]+9,side*11+6),(side*(64 if mature else 59),wrist[1]-6,side*13+15),end],13 if mature else 11.2,2.6,stage,30,24)
            blade(species,'folded fighting blade guard',tip,[(side*39,wrist[1],side*10),(side*48,wrist[1]+7,side*11),(side*56,wrist[1]+8,side*9)],6.3,2.0,stage,22,18)
            for j in range(2 if mature else 1):
                blade(species,'rear sweeping sheath blade','body',[(side*4,32,-4),(side*(12+j*5),43-j*5,-17),(side*(17+j*10),56-j*14,-39)],8.0 if mature else 7.0,2.4,stage,22,18)
        # Rooted toes are real tapering root fibres with visible seams.
        x=16 if sprout else 27;foot='foot_left' if side<0 else 'foot_right'
        col=lambda t,u,f:pigment(.04,.68*smoothstep(f),.91*smoothstep((-f+.3)*3))
        curve(species,'articulated rooting lower stem',foot,23,20,[(side*6,y/2,0),(side*12,y/3,2),(side*x,5,-3)],lambda t:8-3.8*t,lambda t:6.5-2.8*t,col)
        curve(species,'rear bracing root',foot,18,16,[(side*x,5,-3),(side*(x+1),4,-9),(side*(x+4),1,-16)],lambda t:4.4-2.8*t,lambda t:3.8-2.7*t,col)
        for j in (-1,0,1):
            curve(species,'splayed gripping prairie root',foot,15,14,[(side*x,5,-3),(side*x+j*5,4,4),(side*x+j*9,2,13)],lambda t:4.0-2.2*t,lambda t:3.2-1.7*t,col)

scene['source']='Original MN_116/117/118 three-stem and prairie grass dueling family: real folded leaf veins, rooting toes and articulated sickle grass blades with original swept mature crown; exact original pigments and native animated face.'
(out/'bluestem-family.json').write_text(json.dumps(dict(schema=1,parts=parts),separators=(',',':'))+'\n',encoding='utf8')
bpy.ops.wm.save_as_mainfile(filepath=str((out/'bluestem-family.blend').resolve()),compress=True)
print('parts',len(parts),'vertices',sum(len(p['positions'])for p in parts),'triangles',sum(len(p['indices'])//3 for p in parts))
