"""Original Minnesota griddle pancake family: uneven griddle crumb, syrup drape and native arm curls."""
import bpy,bmesh,json,math,sys
from pathlib import Path
PI=math.pi
out=Path(sys.argv[sys.argv.index('--')+1]);out.mkdir(parents=True,exist_ok=True)
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
scene=bpy.context.scene;coll=bpy.data.collections.new('Northstar · original Minnesota griddle cake family');scene.collection.children.link(coll)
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
 words={'flapip':(12062,5457),'stackajack':(8927,4336)}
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


for tall,species in enumerate(('flapip','stackajack')):
    # Procedural authored closed cake surfaces emulate genuinely fluffy
    # griddle crumb, uneven rim and toasted crust using actual relief.
    # Flapip balances vertically; Stackajack stacks its three cakes
    # horizontally with slightly offset rims and edible overhangs.
    for layer in range(3 if tall else 1):
        owner='body' if tall and layer<2 else 'head'
        phase=layer*1.74
        def cake(t,a):
            u,f=math.cos(a),math.sin(a)
            rim=max(0,1-(2*t-1)**6)**.36
            grain=math.sin(17*a+phase)*math.cos(22*t-3*a)
            pore=(.5+.5*math.cos(23*a+phase+6*t))**7*(.5+.5*math.cos(26*t-3*a))**6
            bulge=1.4*math.cos(7*a+phase)+1.15*grain-.95*pore
            rad=rim*(39+bulge)
            if tall:
                x=rad*u+1.4*math.sin(phase);yy=15+21*layer+23*t+1.4*u*rim*math.cos(phase)
                z=rad*f
            else:
                x=rad*u;yy=50-rad*f;z=29*t-12-.8*pore*rim*(1-t)
            # Pale soft crumb edge between dark toasted cap and base.
            toast=smoothstep((.25-t)*11)
            if tall:toast=max(toast,.66*smoothstep((t-.78)*7))
            else:toast=max(toast,.58*smoothstep((rim-.68)*5)*smoothstep((t-.52)*3.2),.18*smoothstep((t-.86)*6))
            mottled=(.5+.5*math.cos(8*a+13*t))**7*(.5+.5*math.sin(16*t+a))**6
            shade=clamp(toast*.84+.23*mottled+.25*pore)
            if not tall:
                # The original juvenile is not an unadorned biscuit.
                # Thick maple syrup drapes across its upper front and
                # runs into irregular short streaks over the true crumb.
                # This is actual integrated relief, not a floating decal.
                edge=55+4.5*math.cos(x*.20)+2.8*math.sin(x*.37)-10*math.exp(-((x+11)/5.5)**2)
                syrup=smoothstep((t-.62)*8)*smoothstep((yy-edge)*.72)
                veil=smoothstep((t-.58)*5)*(1-t)*rim
                z+=3.4*veil*syrup*(.72+.28*math.cos(x*.17)**2)
                shade=max(shade,.995*syrup)
            if tall:
                # Actual stacked griddle rings retain toasted golden crumb,
                # interrupted by narrow visibly flowing native maple drips.
                # The source front has real dark streaks, not a uniform
                # frosted cylinder: leave the face/cream rims unoccluded.
                front=smoothstep((z-8)*.065)
                drip_a=smoothstep((7.0-abs(x+16+3*math.sin(yy*.12)))*.32)
                drip_b=smoothstep((5.5-abs(x-25+2*math.sin(yy*.10)))*.42)
                run=front*max(drip_a*0.94,drip_b*0.80)*smoothstep((yy-(28 if layer==0 else 39))*0.16)
                rear=smoothstep((-z-8)*.065)
                rear_a=smoothstep((9.5-abs(x+20+3*math.sin(yy*.14)))*.30)
                rear_b=smoothstep((7.5-abs(x-16+2*math.cos(yy*.14)))*.34)
                backrun=rear*max(.97*rear_a,.89*rear_b)*smoothstep((yy-(24 if layer==0 else 32))*.17)
                # The front syrup drape is seated over a broader native wet
                # maple area, eliminating the visually separate chocolate
                # disc/tongue against an otherwise pale stack.
                center=front*smoothstep((21-abs(x+4+2*math.sin(yy*.15)))*.26)
                center*=smoothstep((yy-27)*.18)*smoothstep((62-yy)*.22)
                shade=max(shade,run,backrun,.96*center)
            pale=.12*(1-shade)*smoothstep((t-.22)*8)
            return (x,yy,z),pigment(pale,.95*(1-shade)*(1-pale),.94*shade)
        mesh_part(species,'fluffy horizontal griddle cake layer' if tall else 'vertical toasted griddle cake disc',owner,32,48,cake,0)
    # Butter is a bevelled solid rectangular pat, not a cube. Four
    # rounded corners and an actual slightly dented top melt softly.
    def butter(t,a):
        u,f=math.cos(a),math.sin(a);r=wave(t)**.24
        squircle=(u**6+f**6)**(1/6)
        x=3+r*11.5*u/squircle
        yy=(78 if tall else 83)+8*t-.65*r*u*u
        z=r*10*f/squircle
        shade=.14*smoothstep((.25-t)*5)
        return (x,yy,z),pigment(.96*(1-shade),.6*shade,.04*shade)
    mesh_part(species,'softened bevelled butter pat','crest',22,28,butter,0)
    # Native full arms bend and carry a curved draped syrup drop on their
    # independently animated wrist/tip attachment, not loose props.
    for side in (-1,1):
        arm='left' if side<0 else 'right';tip='tip_left' if side<0 else 'tip_right'
        col=lambda t,u,f:pigment(.06,.91*(1-.21*t),.94*.21*t)
        curve(species,'folded soft pancake arm',arm,27,22,[(side*25,43,1),(side*39,40,4),(side*55,37,9)],lambda t:11-2.4*t,lambda t:9-1.5*t,col)
        def syrupcurl(t,a):
            u,f=math.cos(a),math.sin(a);r=wave(t)**.50
            x=side*(54-13*t+5*r)+9*r*u
            yy=21+29*t
            z=10+r*(9.7*f+1.8*math.cos(6*u))
            glint=.19*math.exp(-((u-.38)/.24)**2)*r
            if not tall:
                # Shorter folded toasted hand, with the broad gold edge
                # of the native pancake flap instead of a brown hanging
                # bean. Preserve exact wrist ownership and outside reach.
                yy=29+21*t+2.2*r*u
                z=10+r*(6.5*f+1.3*math.cos(6*u))
                rim=smoothstep((abs(u)-.58)*5)
                toast=smoothstep((abs(f)-.20)*3)*(1-rim)
                shine=.08*rim*max(0,f)
                return (x,yy,z),pigment(shine,.95*(1-toast)*(1-shine),.96*toast)
            # The adult carries two actual golden folded pancake mitts,
            # each with toasted edges and a dark thin syrup crease rather
            # than smooth chocolate-bean blobs. Preserve wrist envelope.
            yy=21+29*t+2.1*r*u*math.sin(PI*t)
            z=10+r*(7.0*f+1.2*math.cos(6*u))
            rim=smoothstep((abs(u)-.52)*4.5)
            vein=smoothstep((.20-abs(u+.22*math.sin(8*t)))*5)*smoothstep((f-.05)*2.5)
            toast=max(.75*(1-rim)*smoothstep((abs(f)-.36)*2.5),.92*vein)
            return (x,yy,z),pigment(.04*rim,.95*(1-toast),.96*toast)
        mesh_part(species,'rounded hanging maple syrup wrist curl',tip,28,24,syrupcurl,0)
        foot='foot_left' if side<0 else 'foot_right'
        col=lambda t,u,f:pigment(.03,.59*smoothstep(f),.95*smoothstep((-f+.32)*3))
        curve(species,'small griddle cake leg',foot,22,20,[(side*11,30,0),(side*16,19,4),(side*22,8,5)],lambda t:9-1*t,lambda t:8-1.7*t,col)
        def pad(t,a):
            u,f=math.cos(a),math.sin(a);r=wave(t)**.46
            dx=11.8*u*r*(1+.18*f);dz=16*f*r+8-9*t
            return (side*22+.92*dx+.39*side*dz,1+16*t,8+.92*dz-.39*side*dx),pigment(.04,.83*(.58+.4*t),.92*(1-(.58+.4*t)))
        mesh_part(species,'broad flared griddle foot','foot_left' if side<0 else 'foot_right',25,24,pad,0)
    if tall:
        # Real maple syrup flows outward over the upper plate. Closed
        # curved cap profile with irregular drips and scallops at rim;
        # bright edge glints use native pigment, not a separate decal.
        def cover(t,a):
            u,f=math.cos(a),math.sin(a)
            if t<.48:
                q=t/.48;rad=39*q;yy=78.5+2.7*math.sin(PI*q/2)
            else:
                q=(t-.48)/.52;rad=39*(1-q)
                drips=(.5+.5*math.cos(8*a+.7))**8
                yy=80-12*drips*math.sin(PI*q)**.58-3.0*(1-q)
            irregular=1+.035*math.cos(7*a)+.02*math.sin(12*a+3*t)
            rad*=irregular
            shine=.16*math.exp(-((a-.52)/.38)**2-((t-.35)/.18)**2)
            return (rad*u+1.2,yy,rad*f),pigment(.09*shine,.78*shine,.95*(1-shine))
        mesh_part(species,'flowing scalloped maple syrup crown cap','head',38,48,cover,0)
        def beard(t,a):
            u,f=math.cos(a),math.sin(a);r=wave(t)**.32
            # Broad lower amber rivulets merge into a narrow upper drip
            # running physically from the crown. This is a thin drape on
            # the actual curved front, not a detached brown oval plate.
            w=23*r*(1-.82*smoothstep((t-.53)*3.5))
            center=-4.3*smoothstep((t-.42)*3.5)
            x=center+w*u
            lobes=(.5+.5*math.cos(3*PI*u+2*t))**4
            yy=24.78135+52*t+9.8*r*lobes*smoothstep((.46-t)*4)+2.6*smoothstep((t-.80)*5)
            z=math.sqrt(max(0.,39.2**2-x*x))+.45+r*(2.25*f+.7*math.cos(9*u))
            # Keep the exact former native depth normalization through
            # a narrow syrup ridge, not an inflated chest-wide oval.
            z-=4.2*smoothstep((t-.80)*5)
            z+=1.59368*math.exp(-((x-.90404)/2.0)**2-((yy-52.51468)/3.0)**2)*max(0.,f)
            # The fluid edge flattens into the actual crumb; narrow
            # translucent-looking gold glints trace irregular syrup veins.
            vein=smoothstep((.20-abs(math.sin(8*u+3*t)))*5)*smoothstep((f+.1)*2)
            rim=smoothstep((abs(u)-.70)*4)
            shine=.40*max(vein,.42*rim)*r
            return (x,yy,z),pigment(.04*shine,.88*shine,.96*(1-shine))
        mesh_part(species,'flowing maple syrup beard','head',30,30,beard,0)
        # Two small running streams drape over the outer cake layers,
        # joining the crown rather than floating as detached decorations.
        for side in (-1,1):
            curve(species,'attached outer maple syrup drip','head',25,23,[(side*32,77,18),(side*39,68,19),(side*37,54,21),(side*32,48,22)],lambda t:5.0-2.4*t,lambda t:2.8-1.5*t,lambda t,u,f:pigment(.02,.14*smoothstep(f),.96))
scene['source']='Original MN_045/046 Minnesota griddle cake family: one vertically held cake becomes three offset fluffy horizontal cakes, real pore relief, melting butter, draped viscous syrup beard/crown and articulated wrist curls. Original native dynamic facial geometry preserved.'
(out/'griddle-cake-family.json').write_text(json.dumps(dict(schema=1,parts=parts),separators=(',',':'))+'\n',encoding='utf8')
bpy.ops.wm.save_as_mainfile(filepath=str((out/'griddle-cake-family.blend').resolve()),compress=True)
print('parts',len(parts),'vertices',sum(len(p['positions'])for p in parts),'triangles',sum(len(p['indices'])//3 for p in parts))
