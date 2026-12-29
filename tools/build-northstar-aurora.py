"""Original Northstar Sparkveil, Aurorill and Polarisma aurora elemental family; native 4-ink joint skin.
Blender --background --threads 3 --python build-northstar-tactunnel.py -- OUTPUT
Native model units x across, y up, +z face. Pose parts retain original pivots.
"""
import bpy,bmesh,json,math,sys
from pathlib import Path
from mathutils import Vector
from collections import Counter
out=Path(sys.argv[sys.argv.index('--')+1]);out.mkdir(parents=True,exist_ok=True)
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
scene=bpy.context.scene
scene.render.threads_mode='FIXED';scene.render.threads=3
PI=math.pi
specs={'sparkveil':((180,238,115),(49,115,164)), 'aurorill':((106,238,189),(98,65,197)), 'polarisma':((164,213,246),(98,57,189))}
parts=[]
def xyz(p):x,y,z=p;return (x/100,-z/100,y/100)
def native(p):return [round(p.x*100,5),round(p.z*100,5),round(-p.y*100,5)]
def pigment(w=0,l=0,d=0):
 a=[max(0,min(1,x)) for x in (w,l,d)];s=max(1,sum(a));return (*[x/s for x in a],1)
def clamp(x):return max(0,min(1,x))
def materials(species):
 mat=bpy.data.materials.new(species+' native pigment studio');mat.use_nodes=True
 nodes=mat.node_tree.nodes;links=mat.node_tree.links
 a=nodes.new('ShaderNodeVertexColor');a.layer_name='NativePigmentWeights'
 sep=nodes.new('ShaderNodeSeparateColor');links.new(a.outputs['Color'],sep.inputs[0])
 pal=[(1,1,1),*[tuple(v/255 for v in rgb) for rgb in specs[species]]]
 # RGB555 colors are sRGB source. Studio shader converts them to linear.
 linear=lambda v:v/12.92 if v<=.04045 else ((v+.055)/1.055)**2.4
 cs=[]
 for j,color in enumerate(pal):
  n=nodes.new('ShaderNodeVectorMath');n.operation='SCALE';n.inputs[0].default_value=tuple(linear(x) for x in color)
  links.new(sep.outputs[j],n.inputs['Scale']);cs.append(n.outputs['Vector'])
 ad=nodes.new('ShaderNodeVectorMath');ad.operation='ADD';links.new(cs[0],ad.inputs[0]);links.new(cs[1],ad.inputs[1])
 add=nodes.new('ShaderNodeVectorMath');add.operation='ADD';links.new(ad.outputs[0],add.inputs[0]);links.new(cs[2],add.inputs[1])
 p=nodes.get('Principled BSDF');links.new(add.outputs[0],p.inputs['Base Color']);p.inputs['Roughness'].default_value=.76;p.inputs['Specular IOR Level'].default_value=.19
 return mat
mats={s:materials(s) for s in specs}
colls={s:bpy.data.collections.new(s+' | original northern-lights elemental') for s in specs}
for c in colls.values():scene.collection.children.link(c)
def part(species,name,joint,rows,sides,sampler,level=0,export=True):
 verts=[];colors=[];faces=[]
 for j in range(rows+1):
  for i in range(1 if j in (0,rows) else sides):
   p,c=sampler(j/rows,2*PI*i/sides);verts.append(xyz(p));colors.append(c)
 def ring(j,i):return 1+(j-1)*sides+i%sides
 for i in range(sides):
  faces.append((0,ring(1,i+1),ring(1,i)))
  for j in range(1,rows-1):faces.append((ring(j,i),ring(j,i+1),ring(j+1,i+1),ring(j+1,i)))
  faces.append((ring(rows-1,i),ring(rows-1,i+1),len(verts)-1))
 label=f'{species} / {name} / {joint}'
 me=bpy.data.meshes.new(label);me.from_pydata(verts,[],faces);me.update()
 bm=bmesh.new();bm.from_mesh(me);bmesh.ops.recalc_face_normals(bm,faces=list(bm.faces));bm.to_mesh(me);bm.free()
 attrs=me.color_attributes.new(name='NativePigmentWeights',type='FLOAT_COLOR',domain='POINT')
 for i,c in enumerate(colors):attrs.data[i].color=c
 for f in me.polygons:f.use_smooth=True
 ob=bpy.data.objects.new(label,me);colls[species].objects.link(ob);ob['native_joint']=joint;ob['native_part']=name;ob['native_species']=species;ob['preview_only']=not export
 me.materials.append(mats[species])
 if level:
  m=ob.modifiers.new('Smooth sculpt','SUBSURF');m.levels=level;m.render_levels=level
 if not export:return
 bpy.context.view_layer.update();g=bpy.context.evaluated_depsgraph_get();ev=ob.evaluated_get(g);mesh=ev.to_mesh(preserve_all_data_layers=True,depsgraph=g);mesh.calc_loop_triangles();attr=mesh.color_attributes['NativePigmentWeights']
 parts.append(dict(species=species,name=name,joint=joint,positions=[native(v.co)for v in mesh.vertices],normals=[[round(v.normal.x,6),round(v.normal.z,6),round(-v.normal.y,6)]for v in mesh.vertices],pigments=[[round(max(0,min(1,attr.data[i].color[k])),6)for k in range(3)]for i in range(len(mesh.vertices))],indices=[i for tri in mesh.loop_triangles for i in tri.vertices]))
 ev.to_mesh_clear()
def ell(s,n,j,center,radii,paint,level=0,export=True):
 def sample(t,a):
  R=math.sin(PI*t);x=math.cos(a);z=math.sin(a)
  return (center[0]+radii[0]*R*x,center[1]+radii[1]*math.cos(PI*t),center[2]+radii[2]*R*z),paint(t,a)
 part(s,n,j,15,20,sample,level,export)
def tube(s,n,j,points,radii,paint,rows=22,sides=14,level=0,export=True):
 points=[Vector(v) for v in points]
 # Stable sweep frame selected from the whole curve, not from a switching
 # per-sample up vector (which can twist a vertical steam curl or keel).
 axes=[Vector((1,0,0)),Vector((0,1,0)),Vector((0,0,1))]
 tangents=[(b-a).normalized() for a,b in zip(points,points[1:])]
 ref=min(axes,key=lambda axis:max(abs(axis.dot(t)) for t in tangents))
 def sample(t,a):
  u=t*(len(points)-1);i=min(len(points)-2,int(u));b=u-i
  A=points[max(0,i-1)];B=points[i];C1=points[i+1];D=points[min(len(points)-1,i+2)]
  Q=(-A+3*B-3*C1+D);R=(2*A-5*B+4*C1-D);S=(-A+C1)
  C=.5*((2*B)+S*b+R*b*b+Q*b*b*b)
  tangent=(S+2*R*b+3*Q*b*b).normalized();v=tangent.cross(ref)
  if v.length<.1:v=tangent.cross(Vector((0,0,1)))
  v.normalize();w=tangent.cross(v).normalized()
  R=(radii[i]*(1-b)+radii[i+1]*b)*min(1,math.sin(PI*t)*12)
  q=C+R*(math.cos(a)*v+math.sin(a)*w)
  return q,paint(t,a)
 part(s,n,j,rows,sides,sample,level,export)
# Original North Star fixed core: clear sharp continuous four-point
# sculpted body with native iridescent curtain limbs, not flat icons.
for stage,s in enumerate(specs):
 light=lambda t,a:pigment(.025,.95,.01)
 dark=lambda t,a:pigment(.009,.012,.95)
 white=lambda t,a:pigment(.98,.015,0)
 ink=lambda t,a:pigment(.003,.006,.045)
 # Exact radial solution for a subtly rounded four-point North Star polygon.
 # Eight outer/inner corner points, stage-specific tip geometry. At poles
 # star transitions smoothly into a compact central convex facial lens.
 outer=46+stage*2
 inner=20.2+stage*.55
 def r_star(a):
  interval=PI/4
  i=int((a%(2*PI))/interval);b=(a%(2*PI))-i*interval
  r0=outer if i%2==0 else inner;r1=inner if i%2==0 else outer
  return (r0*r1*math.sin(interval))/(r1*math.sin(interval-b)+r0*math.sin(b))
 def star(t,a):
  R=math.sin(PI*t);x=math.sin(a);up=math.cos(a)
  radial=(22*R+(r_star(a)-22)*R**3.9)
  # Convex front/rear lens; thin outward bevel and four embossed spokes.
  ray=(.5+.5*math.cos(4*a))**5
  z=6-16*math.cos(PI*t)
  rear=max(0,math.cos(PI*t))
  spoke=ray*(R**3.0)
  z-=rear*5*spoke
  # Central lens stays tinted, outward edge broad white on native palette.
  # Bright inner bevel separated from the outer dark blue/violet
  # perimeter by a narrow continuous native dark-ink outline. Rear
  # radial ray bands reproduce the source back sprite's visible prism.
  edge=clamp((.21-abs(t-.57))*5)
  darkrim=clamp((.065-abs(t-.50))*16)
  raydark=clamp(.7*(1-ray)*rear*R)
  violet=clamp(.91*darkrim+.67*raydark)
  pale=clamp(max(edge*.65,.62*spoke*rear)*(1-violet))
  P=(radial*x*(1.10+stage*.02),68+radial*up,z)
  if stage==0:
   # The juvenile source is a lime compass bounded by a deep-blue edge,
   # not a pastel crystal. Follow the four true ray ridges around the lens.
   rim=clamp((.125-abs(t-.50))*25)
   seam=clamp((.21-abs(t-.50))*18)*(1-rim)
   return P,pigment(.012+.13*seam,.97*(1-rim),.98*rim)
  if stage==2:
   # Original final aurora has a broad luminous compass face framed
   # by violet rays and real rear prism spokes. Keep all four cardinal
   # maxima distinct, sharpen the actual native bands on both faces.
   front=clamp((t-.50)*3.1)
   inner=clamp(1-abs(x)*1.05)*clamp((R-.13)*2.5)
   spoke=clamp((.40-abs(math.sin(2*a)))*5)*R
   violet=max(violet,.88*clamp((R-.60)*3.3)*(1-spoke))
   white=max(.96*front*inner,.80*spoke*front,.68*spoke*rear)*(1-violet)
   return P,pigment(white,.97*(1-violet)*(1-white),.96*violet*(1-white))
  return P,pigment(.035+.84*pale,.92-.79*pale-.85*violet,.015+.92*violet)
 part(s,'continuous four-point north-star living lens','head',36,100,star)
 # Sharply pointed crest spark on native CREST. Juvenile shorter and
 # final form longer like the brightest ray; back remains cored.
 def spark(t,a):
  R=math.sin(PI*t)**.63;u=math.cos(a);v=math.sin(a)
  return (4*R*u,82+(20+stage*2)*t,19-7*t+2.9*R*v),white(t,a)
 # Native highest star extends y114..118, crest spark embedded front.
 part(s,'slender white compass-flare crest','crest',23,18,spark)
 # Aurora curtains are curved closed membranes with a slowly rotating
 # frame and genuinely corrugated contour. Section taper endpoints remain
 # continuous. Pigment is an actual four-ink gradient, not opacity.
 def ribbon(name,joint,ctrl,width,depth,phase,rows=30,sides=24,brightness=1.0,twist=.0):
  pts=[Vector(p) for p in ctrl]
  ax=[Vector((1,0,0)),Vector((0,1,0)),Vector((0,0,1))]
  curtain=stage==2 and name in ('layered magnetic aurora curtain','arched upper aurora shoulder sweep')
  ref=Vector((0,0,1)) if curtain else min(ax,key=lambda q:max(abs(q.dot((b-a).normalized())) for a,b in zip(pts,pts[1:])))
  # Parallel-transport the adult membrane frame along the real swept
  # curve: a broad fold must not twist edge-on at its middle.
  frames=[]
  if curtain:
   for j in range(rows+1):
    t=j/rows;f=t*(len(pts)-1);i=min(len(pts)-2,int(f));b=f-i
    A=pts[max(0,i-1)];B=pts[i];C=pts[i+1];D=pts[min(len(pts)-1,i+2)]
    Q=(-A+3*B-3*C+D);R=(2*A-5*B+4*C-D);S=(-A+C)
    T=(S+2*R*b+3*Q*b*b).normalized()
    U=T.cross(ref).normalized()
    if frames:
     U=(frames[-1][0]-T*frames[-1][0].dot(T)).normalized()
    V=T.cross(U).normalized();frames.append((U,V))
  def sample(t,a):
   f=t*(len(pts)-1);i=min(len(pts)-2,int(f));b=f-i
   A=pts[max(0,i-1)];B=pts[i];C=pts[i+1];D=pts[min(len(pts)-1,i+2)]
   Q=(-A+3*B-3*C+D);R=(2*A-5*B+4*C-D);S=(-A+C)
   center=.5*(2*B+S*b+R*b*b+Q*b*b*b)
   tangent=(S+2*R*b+3*Q*b*b).normalized()
   u,v=frames[round(t*rows)] if curtain else (tangent.cross(ref).normalized(),tangent.cross(tangent.cross(ref).normalized()).normalized())
   theta=(.47*twist*math.sin(PI*t)+.14*math.sin(4*t+phase)) if curtain else twist*math.sin(PI*t)+.35*math.sin(4*t+phase)
   u,v=u*math.cos(theta)+v*math.sin(theta),v*math.cos(theta)-u*math.sin(theta)
   p=math.cos(a);q=math.sin(a)
   R=math.sin(PI*t)**(.37 if curtain else .55)*(1-.17*clamp((t-.72)*4))
   if curtain and name=='layered magnetic aurora curtain':
    # A mature aurora ends in sharp trailing streamers rather than
    # round hanging bean shapes; protect width maxima above t=.70.
    R*=1-.56*clamp((t-.70)/.30)**1.4
   wav=.80+.20*math.sin(PI*t)
   r1=R*width*wav
   ripple=math.sin((5.3 if curtain else 8)*p+6*t+phase)
   if curtain:
    # The approved wing is an undulating sheet of aurora with rounded
    # accordion curvature across its breadth. A narrower raised trailing
    # lip makes the attached panels read as one moving curtain in oblique
    # views without turning them into heavy opaque blocks.
    r1*=1+.08*math.sin(8*t+phase)*abs(p)
    if name=='layered magnetic aurora curtain' and width>=14:
     # Jagged transverse pleats, restrained in the upper arch.
     # Three lateral drapes form angular descending folds, not tubes.
     flank=clamp((t-.25)*2.0)*clamp((.93-t)*5)
     ripple+=.38*flank*math.sin(9*p+3*t+phase)
     r1*=1-.13*flank*(.5+.5*math.sin(7*t+phase))
     r1*=1+.16*flank*(max(0,math.sin(13*t+phase))-.35)*abs(p)**2
    P=center+r1*p*u+R*(depth*q+2.65*ripple)*v+tangent*(2.25*R*math.sin(4*p+7*t+phase))
   else:
    P=center+r1*p*u+R*(depth*q+.55*ripple)*v
   if stage==2 and name in ('layered magnetic aurora curtain','folded inner pale current hem') and abs(pts[0].x)>40:
    # Outer mature curtain formerly touched only 3/5 shoulder
    # vertices. Seat its first curved rings into the articulated
    # shoulder at the actual junction, leaving all outer tip extrema.
    root=clamp((.29-t)/.29)**2
    P+=Vector((-math.copysign(5.8,pts[0].x)*root,-3.6*root,1.7*root))
   # Dark curtain outside; saturated cyan/blue-green vertical light
   # channel with white reflected streaks within. Native palette only.
   stripe=clamp((.38-abs(p-.08*math.sin(6*t+phase)))*3.3)
   edge=clamp((abs(p)-.69)*4)
   fine=clamp((.07-abs(p+.48+.06*math.sin(7*t)))*13)
   white=clamp((.65*stripe+.48*fine)*brightness)
   green=clamp(.23+.73*stripe+.48*edge)
   if stage==0 and name in ('layered magnetic aurora curtain','arched upper aurora shoulder sweep'):
    # Origin art carries dark cobalt outer currents and stout lime electrical
    # bands which wrap both surfaces. Follow actual path t and folded cross
    # section (p), so two arcs retain readable stripes at battle distance.
    # Hard-edged cores meet narrow transition rings, rather than washing
    # the entire aurora green or white. Shape and articulation are unchanged.
    u=math.cos(2*PI*(2.15*t+.09*p+phase*.24))
    arc=clamp((u-.04)*8)
    # Broad green bands with a thin bright inner edge; dark trough is pure ink.
    stripe=clamp((.20-abs(p+.37-.07*math.sin(2*PI*t)))*8)*arc
    return P,pigment(.012+.11*stripe,.95*arc*(1-.11*stripe),.98*(1-arc))
   if curtain:
    # Strong broad pale blue channels with violet folded troughs, matching
    # both F013 frontal and rear illustration. Do not paint hard ice slabs.
    broad=clamp((.54-abs(p-.13*math.sin(5*t+phase)))*3.5)
    rim=clamp((abs(p)-.77)*5)
    flared=.24*clamp((t-.47)*2.7)*(.5+.5*math.sin(8*p+phase))
    pale=clamp(.47*broad+.24*rim)
    blue=clamp(.11+.78*broad+.10*rim+flared)
    return P,pigment(pale,.94*blue*(1-pale),.97*(1-blue)*(1-pale))
   return P,pigment(.75*white,.93*green-.66*white,.92-.90*green)
  part(s,name,joint,rows,sides,sample)
 # Central trailing ribbon curls between paired limbs while remaining
 # suspended from the head. Distinct progression in length and width.
 ribbon('central undulating magnetic tail','body',[(0,64,-5),(-3,48,-5),(6,32,-5),(-4,15,-5),(1,0,-5)],5.2+stage*.85,2.65,stage*.6,rows=30,sides=21,brightness=.50,twist=.65)
 for sign,arm,tip in [(-1,'left','tip_left'),(1,'right','tip_right')]:
  # Native shoulder pivots under star and arch out in a short sweeping
  # starter or broad mature canopy, then tip limbs hang separately.
  ribbon('arched upper aurora shoulder sweep',arm,[(sign*11,65,-4),(sign*23,70,-8),(sign*34,66,-12),(sign*44,56,-13)],(13.3 if stage==2 else 10.2+stage*.9),3.2,sign*.55,rows=29,sides=23,brightness=.52,twist=.45)
  for i in range(stage+1):
   # Each stage adds an outward hanging real curtain. Tips vary in
   # reach and depth, not identical copies; silhouette has true openings
   # between isolated striated curtains.
   if stage==0:
    ctrl=[(sign*30,60,-9),(sign*43,49,-9),(sign*37,35,-3),(sign*28,26,0)]
    w=10
   else:
    if i==0:
     ctrl=[(sign*30,60,-9),(sign*45,51,-8),(sign*33,34,0),(sign*33,21,1)] if stage==1 else [(sign*30,60,-9),(sign*39,50,-8),(sign*38,28,0),(sign*41,10,6)]
     w=15.1 if stage==2 else 10.3
    elif i==1:
     ctrl=[(sign*37,62,-12),(sign*55,52,-12),(sign*59,32,-6),(sign*47,16,-3)] if stage==1 else [(sign*37,62,-12),(sign*52,48,-12),(sign*54,28,-9),(sign*58,6,-7)]
     w=14.3 if stage==2 else 11
    else:
     ctrl=[(sign*43,65,-13),(sign*57,72,-12),(sign*68,37,-12),(sign*63,9,-10)]
     w=11.8
   ribbon('layered magnetic aurora curtain',tip,ctrl,w,(3.7+i*.36 if stage==2 else 2.9+i*.32),sign*i*.9+stage*.4,rows=33,sides=26,brightness=.72+stage*.12,twist=sign*(.55+i*.21))
   # Narrow light current folded into the same curtain near the lower
   # endpoint but separately volumetric. Adult has more cascades.
   if stage>=1:
    p0,p1,p2,p3=ctrl
    ctrl2=[(p0[0],p0[1]-1,p0[2]+1.5),(p1[0]-sign*3,p1[1]-3,p1[2]+4),(p2[0]+sign*1.5,p2[1],p2[2]+4),(p3[0]-sign*4,p3[1]+2,p3[2]+1.5)]
    if stage==2:
     # Folded light hems nest into their actual membrane rather than
     # hanging as extra individual blade-like tentacles.
     ctrl2=[(x,y,z+1.0) for x,y,z in ctrl]
    ribbon('folded inner pale current hem',tip,ctrl2,2.9 if stage==2 else 3.6+stage*.45,1.2 if stage==2 else 1.7,sign*.7+i,rows=26,sides=17,brightness=1.05,twist=sign*.7)
 # Preview only: actual native eye uses dark rim, colored crescent and
 # tiny glints, not white spherical cartoon eyes.
 for sign in (-1,1):
  ell(s,'preview native iris rim','head',(sign*8,68,21),(3.9,5,2.8),ink,0,False)
  ell(s,'preview tinted native iris crescent','head',(sign*8,67.4,23),(3.3,3.0,1.2),lambda t,a:pigment(.06,.64,.18),0,False)
  ell(s,'preview native pupil','head',(sign*8,68.5,23.3),(2.2,2.9,1.5),ink,0,False)
  ell(s,'preview tiny pupil catchlight','head',(sign*8-.95,69.6,24.0),(1.1,1.35,.68),white,0,False)
(out/'aurora-family.json').write_text(json.dumps({'schema':1,'parts':parts},separators=(',',':')))
bpy.ops.wm.save_as_mainfile(filepath=str(out/'aurora-family.blend'))
if '--mesh-only' in sys.argv: print('PARTS',len(parts));sys.exit(0)
scene.render.engine='CYCLES';scene.cycles.samples=18;scene.cycles.use_denoising=True
scene.render.resolution_x=640;scene.render.resolution_y=640;scene.render.resolution_percentage=100
scene.world.use_nodes=True;scene.world.node_tree.nodes['Background'].inputs[0].default_value=(.075,.095,.13,1);scene.world.node_tree.nodes['Background'].inputs[1].default_value=.65
scene.view_settings.view_transform='Standard';scene.view_settings.look='None';scene.view_settings.exposure=-.38
def aim(ob,at):ob.rotation_euler=(Vector(at)-ob.location).to_track_quat('-Z','Y').to_euler()
for name,pos,power,size in [('key',(2,-3,4),275,4),('fill',(-3,-1,2),160,3),('rim',(1,3,3),215,2)]:
 data=bpy.data.lights.new(name,'AREA');data.energy=power;data.shape='DISK';data.size=size;ob=bpy.data.objects.new(name,data);scene.collection.objects.link(ob);ob.location=pos;aim(ob,(0,0,.55))
camd=bpy.data.cameras.new('Studio inspection');cam=bpy.data.objects.new('Studio inspection',camd);scene.collection.objects.link(cam);scene.camera=cam;camd.type='ORTHO'
for stage,s in enumerate(specs):
 for k,c in colls.items():c.hide_render=k!=s
 camd.ortho_scale=1.47+stage*.16
 for view,pos in [('front',(1.80,-4.8,1.55)),('back',(-2.0,4.8,1.55))]:
  cam.location=pos;aim(cam,(0,0,.57));scene.render.filepath=str(out/f'{s}-{view}.png');bpy.ops.render.render(write_still=True)
print('PARTS',len(parts))
