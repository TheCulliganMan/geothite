"""Original northern chorus frog family; exact native pigment weights and existing head and limb joints."""
import bpy,bmesh,json,math,sys
from pathlib import Path
PI=math.pi
out=Path(sys.argv[sys.argv.index('--')+1]);out.mkdir(parents=True,exist_ok=True)
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
scene=bpy.context.scene;coll=bpy.data.collections.new('Northstar · original chorus frog family');scene.collection.children.link(coll)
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
 words={'chorip':(23311,17704),'choirbog':(27159,16618)}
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


for adult,species in enumerate(('chorip','choirbog')):
    # Native cartoon tree frog: a squat folded rear end with light oval spots,
    # individual high eye ridges and independently inflated singing throat.
    def body(t,a):
        u,f=math.cos(a),math.sin(a);r=wave(t)**.61
        x=r*(38+8*adult)*u
        y=6+62*t
        z=-9+5*t+(34+5*adult)*r*f
        # Paired dorsal flecks follow the skin instead of floating warts.
        spots=0
        for t0,ang in [(.35,3.7),(.57,4.6),(.76,3.5),(.40,5.9),(.65,5.4),(.80,5.8)]:
            d=(a-ang+PI)%(2*PI)-PI
            spots=max(spots,math.exp(-((t-t0)/.095)**2-(d/.27)**2))
        pale=smoothstep((spots-.30)*2.5) if adult else 0.
        return (x,y,z),pigment(.04*pale,.92*pale,.94*(1-pale))
    mesh_part(species,'spotted rounded wetland torso','body',38,38,body,0)
    def skull(t,a):
        u,f=math.cos(a),math.sin(a);r=wave(t)**.46
        x=r*(37+5*adult)*u
        y=38+44*t+4*abs(u)*r
        z=12+r*(28+2*adult)*f
        lip=smoothstep((.36+.14*abs(u)-t)*6)*smoothstep((f+.28)*4)
        mask=smoothstep((f-.45)*3)*smoothstep((t-.35)*4)
        return (x,y,z),pigment(.03*lip,.87*max(lip,.34*mask),.94*(1-max(lip,.34*mask)))
    mesh_part(species,'broad expressive frog skull and lip plane','head',34,36,skull,0)
    # Distinctive juvenile is a single great blue-green bell. Adult has two
    # broad purple resonators with asymmetrical rounded outline and separate
    # inward creases. Both are anatomically attached to the original skull.
    for side in ((0,) if not adult else (-1,1)):
        def sac(t,a):
            u,f=math.cos(a),math.sin(a);r=wave(t)**.55
            x=side*(17+10*r)+(35 if not adult else 22)*r*u
            y=(5 if not adult else 10)+(65 if not adult else 47)*t+adult*side*1.8
            z=29+3*math.sin(PI*t)+(29 if not adult else 22)*r*f
            ribs=(.5+.5*math.cos(7*a+2*t))**8
            snug=smoothstep((.14-t)*5)+smoothstep((t-.84)*6)
            glint=math.exp(-((a-.53)/.36)**2-((t-.66)/.16)**2)
            d=clamp(.18*snug+.14*ribs+.24*smoothstep((-f-.1)*3))
            if not adult:
                # A sharply readable jade resonator with blue-violet edge,
                # concentrated powdered highlight, and no generic pearly blur.
                edge=smoothstep((.23-f)*2.7)*.83
                base=.40*smoothstep((.20-t)*7)
                d=clamp(max(edge,base))
                glint=math.exp(-((a-2.10)/.26)**2-((t-.75)/.12)**2)
                return (x,y,z),pigment(.84*glint,.97*(1-d)*(1-glint*.83),d)
            return (x,y,z),pigment(.76*glint,.98*(1-d)*(1-glint*.72),d)
        mesh_part(species,'inflated paired choir resonator' if adult else 'single bell throat sac','head',38,36,sac,0)
    for side in (-1,1):
        def crest(t,a):
            u,f=math.cos(a),math.sin(a);r=wave(t)**.52
            x=side*(19+3*t)+14*r*u*(1 if adult else 1-.20*smoothstep((t-.48)*4))
            y=63+30*t
            z=17+3*t+14*r*f+(0 if adult else 5*r*max(0,f)*(1-.90*smoothstep((t-.49)*4)))
            # dark orbital rim; smooth, connected eye socket bump.
            return (x,y,z),pigment(.03,.25*smoothstep(f),.95*(1-.25*smoothstep(f)))
        mesh_part(species,'raised frog orbital crest','head',28,30,crest,0)
        # Low folded haunch continues back into the ankle and front-pointing
        # feet. Three distinct webbed lobes are sculpted into a single closed
        # palm; no separate unattached toe beads remain.
        foot='foot_left' if side<0 else 'foot_right'
        arm='left' if side<0 else 'right'
        paint=lambda t,u,f:pigment(.04*smoothstep(f),.71*smoothstep((.35-abs(u))*3)*smoothstep((f+.1)*2),.94*(1-.55*smoothstep((.35-abs(u))*3)*smoothstep((f+.1)*2)))
        xx=37+4*adult
        curve(species,'folded powerful rear haunch',foot,30,24,[(side*25,39,-14),(side*xx,30,-23),(side*(xx+7),16,-5),(side*xx,9,16)],lambda t:15-4*t,lambda t:12-3*t,paint)
        def web(t,a):
            u,f=math.cos(a),math.sin(a);r=wave(t)**.47
            spread=(1+.16*math.cos(3*PI*u)*smoothstep((t-.6)*4))
            x=side*xx+r*(17+adult*2)*u*spread
            y=8-4*t+r*4*f
            z=7+34*t+4*math.cos(3*PI*u)*r*smoothstep((t-.48)*3)
            return (x,y,z),pigment(.05*smoothstep(f),.93*smoothstep((f+.28)*4),.88*smoothstep((-f-.05)*3))
        mesh_part(species,'continuous three-webbed rear foot',foot,28,30,web,0)
        # Juvenile front arms hug the large sac. Adult wider arms prop up the choir.
        xx=28+21*adult
        ctrl=[(side*27,45,4),(side*(xx+5),35,13),(side*xx,14,29),(side*xx,9,36)]
        curve(species,'folded singing forearm',arm,30,24,ctrl,lambda t:10-4*t,lambda t:8-2*t,paint)
        def palm(t,a):
            u,f=math.cos(a),math.sin(a);r=wave(t)**.44
            x=side*xx+12*r*u
            y=10-4*t+r*3*f
            z=27+19*t+3*math.cos(3*PI*u)*r*smoothstep((t-.5)*4)
            return (x,y,z),pigment(.06,.94*smoothstep((f+.28)*4),.86*smoothstep((-f-.02)*3))
        mesh_part(species,'three-lobed webbed forehand',arm,24,28,palm,0)
        # Rounded cheek disk, the real tympanic organ just behind eyes.
        def disk(t,a):
            u,f=math.cos(a),math.sin(a);r=wave(t)**.56
            x=side*(31+7*t+adult*3)
            y=61+11*r*u
            z=9+10*r*f
            rim=smoothstep((abs(t-.5)-.22)*7)
            return (x,y,z),pigment(.04,.89*rim,.92*(1-rim))
        if adult:
            mesh_part(species,'integrated tympanic cheek disk','head',20,28,disk,0)
        else:
            # Native 2D silhouette has raised lateral jade fins (visible from
            # front and rear), not featureless round tympanic button discs.
            # The root is buried in the cheek and folds rearward toward a
            # broad swept tip; this is a thick closed surface, not a billboard.
            def frill(t,a):
                u,f=math.cos(a),math.sin(a);r=wave(t)**.50
                # Organic scalloped paired fin with broad lower and upper lobe.
                ridge=(1-.40*t)*(1+.20*math.sin(4*PI*t)*smoothstep((t-.12)*6))
                x=side*(31+20*t+r*7*u*ridge)
                y=54+31*t-r*7*u*ridge
                z=11-5*t+4*r*f+1.8*r*math.cos(2*a)
                base=.84*smoothstep((.26-t)*5)
                rim=.56*smoothstep((abs(u)-.75)*5)
                dark=clamp(max(base,rim))
                return (x,y,z),pigment(.05*(1-dark),.95*(1-dark),dark)
            mesh_part(species,'swept jade cheek frill','head',20,28,frill,0)

scene['source']='Original Minnesota chorus frog evolution, approved four native pigments. Original large single bell chorus sac matures into paired choir resonators, with actual folded amphibian limbs; dynamic eyes and mouth remain Rust runtime geometry.'
(out/'chorus-family.json').write_text(json.dumps(dict(schema=1,parts=parts),separators=(',',':'))+'\n',encoding='utf8')
bpy.ops.wm.save_as_mainfile(filepath=str((out/'chorus-family.blend').resolve()),compress=True)
print('parts',len(parts),'vertices',sum(len(p['positions'])for p in parts),'triangles',sum(len(p['indices'])//3 for p in parts))
