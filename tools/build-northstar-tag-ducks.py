"""Original Minnesota tag duck family: actual three-stage waterfowl signature and native articulated feathers."""
import bpy,bmesh,json,math,sys
from pathlib import Path
PI=math.pi
out=Path(sys.argv[sys.argv.index('--')+1]);out.mkdir(parents=True,exist_ok=True)
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
scene=bpy.context.scene;coll=bpy.data.collections.new('Northstar · original tag duck family');scene.collection.children.link(coll)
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
 words={'tapduck':(6975,3378),'dartduck':(19309,9603),'greytag':(25300,18858)}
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
def curve(species,name,joint,rows,sides,control,width,depth,colour,outer_x=None):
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
 if outer_x is not None:
  # Keep the original maximum wing reach around the actual wrist, using
  # the exact existing center-primary extent (not a rig/scene scale).
  sign=1 if outer_x>0 else -1
  extent=max(sign*sample(k/rows,2*PI*j/sides)[0][0] for k in range(rows+1) for j in range(1 if k in (0,rows) else sides))
  old_sample=sample
  gain=(abs(outer_x)-28)/(extent-28)
  def sample(t,a):
   p,c=old_sample(t,a)
   return (sign*(28+(sign*p[0]-28)*gain),p[1],p[2]),c
 mesh_part(species,name,joint,rows,sides,sample,0)


for stage,species in enumerate(('tapduck','dartduck','greytag')):
    baby=stage==0;runner=stage==1;stride=(7,17,23)[stage]
    # Longitudinal drake torso, upright soft breast and real curved neck.
    # Juvenile round chick, stage two lean sprinting bird and adult broad
    # athletic chest; different geometry at every stage.
    def torso(t,a):
        u,f=math.cos(a),math.sin(a);r=wave(t)**(.49 if baby else .63)
        x=r*(21 if baby else 16 if runner else 26)*u
        y=35+9*t+r*(22 if baby else 16 if runner else 23)*f
        z=-24-5*stage+(53+8*stage)*t
        grooves=(.5+.5*math.cos(7*a+23*t))**9
        x*=1+.045*grooves;sweep=smoothstep((.25-f)*3)*smoothstep((t-.16)*3)
        if baby:
            # Original juvenile white chest bib, warm golden upper wings
            # and ochre flank, not a uniform olive-yellow toy.
            bib=smoothstep((t-.40)*5)*smoothstep((f+.08)*5)
            return (x,y,z),pigment(.74*bib+.04*grooves,.95*(1-.78*bib)*(1-.15*sweep),.19*sweep*(1-bib))
        return (x,y,z),pigment(.94*sweep*(.89 if runner else .60),.87*sweep*(.08 if runner else .44),.95*(1-sweep)+.04*grooves)
    mesh_part(species,'plume-textured athletic waterfowl breast and torso','body',36,36,torso,0)
    def neck(t,a):
        u,f=math.cos(a),math.sin(a);r=wave(t)**.44
        x=r*(15 if baby else 12 if runner else 15)*u
        y=36+36*t
        z=10+8*t+r*(14-5*t)*f
        bib=smoothstep((f+.04)*3);band=math.exp(-((t-.55)/.14)**2)
        if baby:return (x,y,z),pigment(.70*bib,.95*(1-.72*bib),.04*(1-bib))
        return (x,y,z),pigment(.87*bib*band,.90*bib*(1-band*.65),.91*(1-bib))
    mesh_part(species,'tapered living neck and collar bib','body',30,28,neck,0)
    def skull(t,a):
        u,f=math.cos(a),math.sin(a);r=wave(t)**(.47 if baby else .55)
        x=r*(21 if baby else 18 if runner else 23)*u*(1+.08*smoothstep((.55-t)*3))
        y=49+39*t
        z=18+r*(20 if baby else 19 if runner else 21)*f+2.3*r*smoothstep((.62-t)*3)*smoothstep((f-.18)*4)
        cheek=smoothstep((.66-t)*4)*smoothstep((f+.15)*4)
        stripe=math.exp(-((t-.62-.13*f)/.13)**2)*smoothstep((abs(u)-.23)*3)
        top=smoothstep((t-.62)*4)
        if baby:return (x,y,z),pigment(.45*cheek,.98*(1-.43*cheek),.07*top)
        pale=max(.77*stripe,.74*cheek if runner else .35*cheek)
        return (x,y,z),pigment(.91*pale,.94*(1-pale)*(1-.83*top),.92*top*(1-pale))
    mesh_part(species,'curved expressive duck skull and cheek stripe','head',34,34,skull,0)
    # Native duck bill is a broad shallow scoop, rather than a round
    # procedural oval. Only the upper bill is authored; lower jaw remains
    # the original dynamic native joint. Nostril placements stay native.
    def upper_bill(t,a):
        u,f=math.cos(a),math.sin(a);r=wave(t)**.36
        x=(13+1.8*stage)*r*u*(.73+.36*t)
        y=63-2*t+r*(4.8-1.5*t)*f
        z=30+(24+2*stage)*t
        rim=smoothstep((abs(u)-.74)*5)
        return (x,y,z),pigment(.05*smoothstep(f),.38*smoothstep(f)*(1-rim),.94*(1-.34*smoothstep(f))+rim*.04)
    mesh_part(species,'flattened textured upper duck bill','head',24,28,upper_bill,0)
    # One/two/four feathers are the original head signal, not mammalian
    # ears. Each blade's vane and spine are actual layered narrow geometry
    # with the same native crest owner, bright central feather shafts.
    digits=(1,2,4)[stage]
    def vane_colour(t,u,f):
        spine=smoothstep((.13-abs(u))*8)*smoothstep((t-.1)*4)
        barbs=(.5+.5*math.cos((t+abs(u)*.07)*45))**7
        edge=smoothstep((abs(u)-.76)*5)
        white=.76*spine+.14*barbs*(1-edge)
        return pigment(white,.93*(1-white)*(1-edge*.4),.76*edge+.21*barbs)
    for i in range(digits):
        d=2*i+1-digits
        owner='crest' if d<=0 else 'crest_right'
        # signal follows actual source, swept feather fingers, not spikes
        crest=[(d*2,77,18),(d*4,88,14),(d*6,103-2*abs(d),6 if baby else -4),(d*7,106-2*abs(d),4 if baby else -9)]
        curve(species,'native signal crest feather',owner,22,18,crest,lambda t:6.7*(1-.31*t),lambda t:2.5-1.0*t,vane_colour)
    for side in (-1,1):
        arm='left' if side<0 else 'right';tip='tip_left' if side<0 else 'tip_right'
        wrist=(28*side,44,13) if baby else (31*side,45+side*5,-side*18)
        # Wide rounded secondary feather-bearing wing, with a sculpted
        # underside/coverts and native bent wrist (both arms still drum).
        def wing_colour(t,u,f):
            coverts=(.5+.5*math.cos(27*t+6*u))**8
            band=smoothstep((t-.25)*5)*smoothstep((.74-t)*5)
            if baby:return pigment(.25*band,.95*(1-.18*band),.17*coverts)
            return pigment(.83*band*(.82 if runner else .53),.89*band*(.18 if runner else .5),.93*(1-band)+.16*coverts)
        curve(species,'rounded feather bearing wing shoulder',arm,26,24,[(side*10,42,0),(side*17,46,2),wrist],lambda t:12-4*t,lambda t:8-2*t,wing_colour)
        for j in range(3):
            end=(wrist[0]-side*(5+j*3),wrist[1]-10-j*4,wrist[2]*(4-j)/5-9)
            ctrl=[(side*11,47,0),(side*20,44-j*2,2),end]
            curve(species,'overlapping sculpted secondary feather',arm,22,16,ctrl,lambda t:7-3.6*t,lambda t:2.6-1.4*t,wing_colour)
        for j in (-1,0,1):
            # finger-like primary feathers on reachable outer wing tip
            x=wrist[0]+side*(16-3*j*j+stage*3);yy=wrist[1]+10*j;zz=wrist[2]-side*5
            ctrl=[(wrist[0]-side*2,wrist[1]+j*4,wrist[2]),((wrist[0]+x)*.52,yy+2,wrist[2]-side*2),(x,yy,zz)]
            if baby:
                # Three parallel tapered true vanes sweep back from the
                # same animated wrist. Overlap like feathers, not fingers.
                yy=wrist[1]+6*j
                zz=wrist[2]-18-3*j
                ctrl=[(wrist[0]-side*2,wrist[1]+j*4,wrist[2]),((wrist[0]+x)*.52,yy+2,wrist[2]-6),(x,yy,zz)]
                curve(species,'independent tag wing primary feather',tip,22,18,ctrl,lambda t:9.0-3.7*t,lambda t:1.85-.8*t,
                      lambda t,u,f:pigment(.20*smoothstep((.24-abs(u))*5),.96*(1-.16*abs(u)),.13*abs(u)**3),
                      outer_x=(-44.10409 if side<0 else 44.10410) if j==0 else None)
            else:
                curve(species,'independent tag wing primary feather',tip,22,18,ctrl,lambda t:7.2-4.2*t,lambda t:2.5-1.4*t,vane_colour)
        # Tail fans are anatomically attached to tail rump, not independent props.
        for j in range(2 if baby else 3):
            x=side*((11 if baby else 15)+6*j)
            ctrl=[(side*4,33,-10),(side*(8+j*3),45,-25),(x,55+stage*2-j*3,-35-stride/2-j*4)]
            if baby:
                # Raised rear fan rather than two detached dark stubs.
                # Same anatomical rump anchor and original backmost reach.
                ctrl=[(side*4,33,-10),(side*(8+j*3),46,-25),(x,64-j*5,-35-stride/2-j*4)]
                curve(species,'overlapping swept tail fan feather','body',22,18,ctrl,lambda t:10-3.8*t,lambda t:2.25-1.1*t,
                      lambda t,u,f:pigment(.15*smoothstep((.26-abs(u))*5)+.12*smoothstep((t-.7)*4),.96*(1-.19*abs(u)),.20*abs(u)**4))
            else:
                curve(species,'overlapping swept tail fan feather','body',22,18,ctrl,lambda t:8-3.6*t,lambda t:2.6-1.7*t,vane_colour)
        foot='foot_left' if side<0 else 'foot_right'
        kick=-side*stride;lift=stride/2 if side>0 else 0;ax=side*(11+stride//4)
        curve(species,'articulated pivoting web-foot leg',foot,22,20,[(side*9,30,0),(ax,19+lift,kick*.62),(ax,7+lift,kick)],lambda t:7-2*t,lambda t:5-1*t,lambda t,u,f:pigment(.03,.20,.89))
        # Real broad webbed paddle foot. Rounded webbing is one mesh
        # with splayed three toe outlines and two visible tendon channels.
        def paddle(t,a):
            u,f=math.cos(a),math.sin(a);r=wave(t)**.46
            w=(11 if baby else 15 if runner else 17)*(0.64+.53*t)
            x=ax+r*w*u+side*3*t
            y=6+lift+r*4.8*f-2*t
            zz=kick-4+(29+3*stage)*t+4*math.cos(3*PI*u)*r*smoothstep((t-.4)*4)
            tendon=(.5+.5*math.cos(3*PI*u))**8*smoothstep((t-.18)*5)
            return (x,y,zz),pigment(.05*max(0,f),.22+.21*tendon,.87*(1-tendon*.34))
        mesh_part(species,'splayed three-toed continuous webbed foot',foot,28,30,paddle,0)

scene['source']='Original MN_267/268/092 native Minnesota tag waterfowl. Distinct 1/2/4 crest feather signals, real layered wing feathers and webbed pivot feet; native exact pigments and animated eye/jaw/wing joints.'
(out/'tag-duck-family.json').write_text(json.dumps(dict(schema=1,parts=parts),separators=(',',':'))+'\n',encoding='utf8')
bpy.ops.wm.save_as_mainfile(filepath=str((out/'tag-duck-family.blend').resolve()),compress=True)
print('parts',len(parts),'vertices',sum(len(p['positions'])for p in parts),'triangles',sum(len(p['indices'])//3 for p in parts))
