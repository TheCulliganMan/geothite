"""Original Mississippi mayfly hatch family: real venated wings, fine split cerci and articulated six-leg anatomy."""
import bpy,bmesh,json,math,sys
from pathlib import Path
PI=math.pi
out=Path(sys.argv[sys.argv.index('--')+1]);out.mkdir(parents=True,exist_ok=True)
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
scene=bpy.context.scene;coll=bpy.data.collections.new('Northstar · original Mississippi mayfly hatch family');scene.collection.children.link(coll)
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
 words={'mayquip':(20309,15817),'hatchrush':(27510,18792)}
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


for adult,species in enumerate(('mayquip','hatchrush')):
    y=30 if adult else 28
    # Real continuous thorax and segmented abdomen, with small scutes and
    # darker ventral ridges. Adult body slimmer and more sharply segmented.
    def thorax(t,a):
        u,f=math.cos(a),math.sin(a);r=wave(t)**.58
        rib=(.5+.5*math.cos(6*PI*t+1.7*u))**10
        x=r*(17 if not adult else 16.5)*u*(1+.06*rib)
        yy=y+3+r*(16+1.5*adult)*f+max(0,f)*rib*r*1.9
        z=-25+46*t
        shield=smoothstep((f-.16)*3.5)
        return (x,yy,z),pigment(.05*shield,.91*shield*(1-.34*rib),.93*(1-shield)+.28*rib)
    mesh_part(species,'ridged continuous mayfly thorax','body',34,32,thorax,0)
    def abdomen(t,a):
        u,f=math.cos(a),math.sin(a);r=wave(t)**.47
        ribs=(.5+.5*math.cos((8+2*adult)*PI*2*t))**6
        taper=(1.20-.73*t)*(1-.17*ribs)
        x=(12-2*adult)*r*taper*u
        yy=y-2-5*t+(11-2*adult)*r*taper*f+5*wave(t)
        z=1-(61+4*adult)*t
        light=smoothstep((f+.18)*3)*(1-.73*ribs)
        return (x,yy,z),pigment(.05*light,.93*light,.95*(1-light))
    mesh_part(species,'deeply segmented narrowing abdomen','body',48,30,abdomen,0)
    def skull(t,a):
        u,f=math.cos(a),math.sin(a);r=wave(t)**.48
        x=r*(16+2*adult)*u
        yy=y-8+27*t
        z=19+r*15.5*f
        mask=smoothstep((abs(u)-.42)*4)*smoothstep((f+.08)*3)
        visor=smoothstep((t-.65)*4)*smoothstep((f+.15)*3)
        return (x,yy,z),pigment(.17*visor,.90*(1-mask)*(1-.25*visor),.92*mask)
    mesh_part(species,'faceted eye-bearing mayfly skull','head',30,32,skull,0)
    for side in [-1,1]:
        owner='crest' if side<0 else 'crest_right'
        def stalk_colour(t,u,f):return pigment(.03,.17*smoothstep(f),.93)
        curve(species,'separate sweeping antenna',owner,24,16,[(side*7,y+7,26),(side*18,y+21,35),(side*25,y+26,40),(side*32,y+25,43)],lambda t:3.1-1.7*t,lambda t:2.6-1.5*t,stalk_colour)
        # Long original caudal threads turn high on both species. They are
        # not fat decorative tail props: each has a tapered segmented
        # continuous shaft, raised ring collars and an actual curved tip.
        ctrl=[(side*1,y-4,-48),(side*15,y-6,-69),(side*26,y+9,-91),(side*35,y+30,-105),(side*40,y+47,-108)]
        rings=lambda t,u,f:pigment(.04,.68*(.5+.5*math.cos(PI*t*20))**5,.95*(1-.55*(.5+.5*math.cos(PI*t*20))**5))
        curve(species,'long paired annulated mayfly cercus','body',44,18,ctrl,lambda t:3.4-2.8*t,lambda t:3.1-2.6*t,rings)
        # Upright natural mayfly wings: actual variable-width thin
        # aerofoils with membrane vein furrows, branching cells, and
        # curved edges. Hatchrush's forewing massive; juvenile small.
        arm='left' if side<0 else 'right';tip='tip_left' if side<0 else 'tip_right'
        def membrane(owner,hind):
            root=Vector((side*(4 if hind else 3),y+(0 if hind else -3),2 if hind else 4))
            end=Vector((side*(63 if adult else 39),86 if adult else 29,-34 if adult else -38)) if hind else Vector((side*(44 if adult else 30),110 if adult else 53,-25 if adult else -29))
            axial=(end-root).normalized()
            across=axial.cross(Vector((0,0,1))).normalized()
            normal=across.cross(axial).normalized()
            def surface(t,a):
                u,f=math.cos(a),math.sin(a);r=wave(t)**(.70 if adult else .63)
                w=(13.8 if hind else 19.5) if adult else (7 if hind else 10)
                # The leading edge arches more deeply at the outer half;
                # a slight scallop on the trailing edge echoes the approved fan.
                width=w*r*(.70+.44*t)*(1+.065*math.cos((6 if adult else 4)*PI*t))
                mid=root.lerp(end,t)+Vector((side*4*wave(t),4*wave(t),-4*wave(t)))
                # Veins sit proud of thin membrane using continuous relief;
                # color and geometry align to the actual branching cell network.
                primary=math.exp(-((u+.08+.10*math.sin(PI*t))/.075)**2)
                lateral=max(math.exp(-((u-.45-.16*t)/.09)**2),math.exp(-((u+.45+.13*t)/.09)**2))
                branch=(.5+.5*math.cos((t-(.14*abs(u)+.06*u*u))*(8 if adult else 5)*PI))**18
                vein=max(primary,lateral*.80,branch*.72)
                edge=smoothstep((abs(u)-.78)*5)
                thickness=r*(.7+.47*vein+.31*edge)
                p=mid+across*(u*width)+normal*(f*thickness+.65*wave(t)*u*u)
                white=(.88 if adult else .20)*smoothstep((t-.24)*2.5)*(1-.78*vein)*(1-edge*.8)
                dark=max(.85*vein,.83*edge)
                return tuple(p),pigment(white,.94*(1-white)*(1-dark),.91*dark)
            mesh_part(species,'venated broad hatch membrane' if adult else 'small veined juvenile membrane',owner,42,38,surface,0)
        membrane(arm,False);membrane(tip,True)
        # Complete the actual six bent insect legs. Middle leg shares the
        # opposite native owner as the pre-existing tripod gait.
        fore='foot_left' if side<0 else 'foot_right'
        middle='foot_right' if side<0 else 'foot_left'
        rear='hind_left' if side<0 else 'hind_right'
        for i,owner in [(-1,rear),(0,middle),(1,fore)]:
            spread=27+adult*2
            ctrl=[(side*5,y,i*10),(side*(spread-8),23,i*21),(side*(spread-2),11,i*26),(side*spread,4,i*28),(side*(spread+3),2,i*28+7)]
            def tarsus(t,u,f):
                seam=(.5+.5*math.cos(PI*t*12))**10
                return pigment(.025,.36*(1-seam),.94*max(seam,.68))
            curve(species,'jointed tapering insect leg',owner,24,18,ctrl,lambda t:3.6-2.0*t,lambda t:3.1-1.8*t,tarsus)
            for claw in [-1,1]:
                end=(side*spread+claw*3,1,i*28+12)
                curve(species,'split insect tarsal claw',owner,10,10,[(side*(spread+2),3,i*28+5),(side*spread+claw*2,2,i*28+9),end],lambda t:1.6-.8*t,lambda t:1.5-.8*t,tarsus)

scene['source']='Original MN_063/064 mayfly hatch species. Thin cell-venated wing membrane, articulated antenna and six legs, paired fine curved caudal filaments. Approved palette weights; runtime eyes/jaw unchanged.'
(out/'mayfly-hatch-family.json').write_text(json.dumps(dict(schema=1,parts=parts),separators=(',',':'))+'\n',encoding='utf8')
bpy.ops.wm.save_as_mainfile(filepath=str((out/'mayfly-hatch-family.blend').resolve()),compress=True)
print('parts',len(parts),'vertices',sum(len(p['positions'])for p in parts),'triangles',sum(len(p['indices'])//3 for p in parts))
