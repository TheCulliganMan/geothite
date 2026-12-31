"""Original Northstar F045 Kettlurk: sculpted waterfall vortex, approved native front/back."""
import bpy,bmesh,json,math,sys
from pathlib import Path
from mathutils import Vector
PI=math.pi
args=sys.argv[sys.argv.index("--")+1:];mesh_only="--mesh-only" in args;args=[a for a in args if a!="--mesh-only"];out=Path(args[0]).resolve();out.mkdir(parents=True,exist_ok=True);preview=Path(args[1]).resolve() if len(args)>1 else out;preview.mkdir(parents=True,exist_ok=True)
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
scene=bpy.context.scene;parts=[];objects={}
PALS={'kettlurk':((12/31,25/31,29/31),(7/31,7/31,20/31))}
def native(p):return [round(p.x*100,5),round(p.z*100,5),round(-p.y*100,5)]
def xyz(p):x,y,z=p;return(x/100,-z/100,y/100)
def clamp(x):return min(1,max(0,x))
def wave(t):return max(0,math.sin(PI*t))
def pigment(w,l,d):
 w,l,d=(max(0,x)for x in (w,l,d));s=max(1,w+l+d);return(w/s,l/s,d/s,1)
def live_mix(label,w):
 # Studio uses the same vertex pigment binding as the native Rust view.
 # The editable native four-ink weights remain separate and unmodified.
 if label in ('narrow angular spectral eye socket','tiny pointed spectral gaze','sharp angled brow blade','swept horn','forked crown crest'):return w
 transfers={'surface foam eddy ribbon':(.015,.30),'raised blade of spiral foam':(.015,.30),'foaming foot spur':(.015,.30),'arm whitewater seam':(.015,.30),'palm whitewater seam':(.015,.30),'upper current arm':(.43,.36),'webbed palm':(.75,.60),'curved web finger':(.23,.50),'dark angular inner current cut':(.10,.33),'dark angular upper current cut':(.10,.33),'angular water mask':(.10,.30),'interwoven current':(.10,.50),'slanted neck and shoulder surge':(.12,.36)}
 a,b=transfers.get(label,(.15,.42) if label.startswith('jagged base spray blade') else (.38,.38))
 x,y,z,k=w
 return(x*(1-a),y+x*a+z*b,z*(1-b),k)
def material(species):
 name=species+' original four-ink preview';mat=bpy.data.materials.get(name)
 if mat:return mat
 mat=bpy.data.materials.new(name);mat.use_nodes=True;mat.diffuse_color=(*PALS[species][0],1);nodes=mat.node_tree.nodes;links=mat.node_tree.links;at=nodes.new('ShaderNodeVertexColor');at.layer_name='PreviewPigmentWeights';sep=nodes.new('ShaderNodeSeparateColor');links.new(at.outputs['Color'],sep.inputs[0]);results=[]
 for j,c in enumerate(((1,1,1),*PALS[species])):
  c=tuple(v/12.92 if v<=.04045 else ((v+.055)/1.055)**2.4 for v in c)
  n=nodes.new('ShaderNodeVectorMath');n.operation='SCALE';n.inputs[0].default_value=c;links.new(sep.outputs[j],n.inputs['Scale']);results.append(n.outputs['Vector'])
 a=nodes.new('ShaderNodeVectorMath');a.operation='ADD';links.new(results[0],a.inputs[0]);links.new(results[1],a.inputs[1]);b=nodes.new('ShaderNodeVectorMath');b.operation='ADD';links.new(a.outputs['Vector'],b.inputs[0]);links.new(results[2],b.inputs[1]);links.new(b.outputs['Vector'],nodes.get('Principled BSDF').inputs['Base Color']);rough=nodes.new('ShaderNodeMath');rough.operation='MULTIPLY_ADD';links.new(sep.outputs[0],rough.inputs[0]);rough.inputs[1].default_value=.36;rough.inputs[2].default_value=.46;links.new(rough.outputs[0],nodes.get('Principled BSDF').inputs['Roughness']);nodes.get('Principled BSDF').inputs['Specular IOR Level'].default_value=.12;nodes.get('Principled BSDF').inputs['IOR'].default_value=1.333;return mat

def part(species,name,joint,rows,sides,sample):
 verts=[];weights=[];faces=[]
 for j in range(rows+1):
  for i in range(1 if j in (0,rows) else sides):
   p,c=sample(j/rows,2*PI*i/sides);verts.append(xyz(p));weights.append(c)
 def ring(j,i):return 1+(j-1)*sides+i%sides
 for i in range(sides):
  faces.append((0,ring(1,i),ring(1,i+1)))
  for j in range(1,rows-1):faces.append((ring(j,i),ring(j+1,i),ring(j+1,i+1),ring(j,i+1)))
  faces.append((ring(rows-1,i),len(verts)-1,ring(rows-1,i+1)))
 label=f'{species} / {name} / {joint}';me=bpy.data.meshes.new(label);me.from_pydata(verts,[],faces);me.update();bm=bmesh.new();bm.from_mesh(me);bmesh.ops.recalc_face_normals(bm,faces=list(bm.faces));
 if bm.calc_volume(signed=True)<0:bmesh.ops.reverse_faces(bm,faces=list(bm.faces))
 bm.to_mesh(me);bm.free();attr=me.color_attributes.new(name='NativePigmentWeights',type='FLOAT_COLOR',domain='POINT');preview_attr=me.color_attributes.new(name='PreviewPigmentWeights',type='FLOAT_COLOR',domain='POINT')
 for i,c in enumerate(weights):attr.data[i].color=c;preview_attr.data[i].color=live_mix(name,c)
 for poly in me.polygons:poly.use_smooth=True
 ob=bpy.data.objects.new(label,me);objects[species].objects.link(ob);ob['native_joint']=joint;ob['native_part']=name;ob['native_species']=species;me.materials.append(material(species));bpy.context.view_layer.update();graph=bpy.context.evaluated_depsgraph_get();ev=ob.evaluated_get(graph);m=ev.to_mesh(preserve_all_data_layers=True,depsgraph=graph);m.calc_loop_triangles();attr=m.color_attributes['NativePigmentWeights']
 parts.append(dict(species=species,name=name,joint=joint,positions=[native(v.co)for v in m.vertices],normals=[[round(v.normal.x,6),round(v.normal.z,6),round(-v.normal.y,6)]for v in m.vertices],pigments=[[round(clamp(attr.data[i].color[k]),6)for k in range(3)]for i in range(len(m.vertices))],indices=[i for tri in m.loop_triangles for i in tri.vertices]));ev.to_mesh_clear()


name='kettlurk';coll=bpy.data.collections.new(name+' / horned breaking-wave guardian');scene.collection.children.link(coll);objects[name]=coll
def catmull(points,t,tension=.32):
 ps=list(map(Vector,points));u=t*(len(ps)-1);i=min(len(ps)-2,int(u));f=u-i
 p0=ps[max(0,i-1)];p1=ps[i];p2=ps[i+1];p3=ps[min(len(ps)-1,i+2)]
 # A restrained tangent creates angular flow instead of a curving torus.
 a=(p2-p0)*tension;b=(p3-p1)*tension
 return (2*f**3-3*f**2+1)*p1+(f**3-2*f**2+f)*a+(-2*f**3+3*f**2)*p2+(f**3-f**2)*b
def flowing_curve(points,t):
 # C2 smooth bending of the water centre-line, with exact end anchors.
 # Unlike interpolating every angular control marker, this avoids a sharp
 # internal stream kink whose radius is smaller than its own physical skin.
 ps=list(map(Vector,points));q=t*(len(ps)-1);i=min(len(ps)-2,int(q));f=q-i
 a=ps[i-1] if i else 2*ps[0]-ps[1];b=ps[i];c=ps[i+1]
 d=ps[i+2] if i+2<len(ps) else 2*ps[-1]-ps[-2]
 return ((1-f)**3*a+(3*f**3-6*f*f+4)*b+(-3*f**3+3*f*f+3*f+1)*c+f**3*d)/6
def stip(t):
 return max(0,min(1,t*14))*max(0,min(1,(1-t)*12))
# Flat faceted beveled blade cross-section: broad faces and close bevels,
# not a circular tube or torus. Back and front have the same physical
# ridge and native 4-ink surface design.
CROSS=[(1,0),(.92,.18),(.72,.61),(.25,.92),(0,1),(-.28,.89),(-.72,.62),(-.93,.18),(-1,0),(-.93,-.19),(-.72,-.61),(-.25,-.92),(0,-1),(.28,-.88),(.72,-.61),(.93,-.18)]
def section(a):
 v=(a/(2*PI)%1)*len(CROSS);i=int(v)%len(CROSS);s=v-int(v);u,f=CROSS[i];p,q=CROSS[(i+1)%len(CROSS)];return u+(p-u)*s,f+(q-f)*s
def colors(t,u,f,phase=0,foam=False):
 # Angular white breaker cutting across dark indigo and true cyan.
 # A narrow ink accent follows the trough edge like native sprite ink.
 shift=.16*math.sin(9*t+phase)+.09*math.sin(21*t+phase*.5)
 band=u+shift
 white=clamp((.40-abs(band-.42))*11.0)
 dark=clamp((-band-.05)*5.8)
 ink=.54*clamp((-band-.83)*8.0)+.25*clamp((abs(u)-.95)*15)
 if foam:
  white=max(white,.88*clamp((u-.07)*2.9));dark*=.65
 return pigment(white*(1-ink),.98*(1-white)*(1-dark)*(1-ink),.99*(1-white)*dark*(1-ink))
CURRENT_SAMPLES=[]
def blade(label,joint,points,width,depth,rows=32,sides=24,phase=0,foam=False,serrated=False,sharp=False):
 frames=[]
 def spread(P,t):
  if label not in ('interwoven current','dark angular inner current cut'):return P
  q=clamp(min((P.y-35)/15,(83-P.y)/13))
  q=q*q*(3-2*q)
  if label=='interwoven current':
   gate=clamp(min(t/.19,(1-t)/.13));q*=gate*gate*(3-2*gate)
  sign=1 if phase>=0 else -1
  return P+Vector((sign*1.4*q,0,-sign*1.1*q))
 # Anatomically continuous water volumes have smooth tangent and round
 # cross-sections. Horns, gaze and distal claws alone remain razor sharp.
 fluid=label in ('interwoven current','upper current arm','webbed palm','lower current leg','raised blade of spiral foam','slanted neck and shoulder surge') or label.startswith('jagged base spray blade')
 tension=.49 if fluid else .32
 base_curve=(lambda t:flowing_curve(points,t)) if fluid else (lambda t:catmull(points,t,tension))
 curve=base_curve
 def make_frames(path):
  result=[]
  for j in range(rows+1):
   t=j/rows;p=path(t);axis=(path(min(1,t+.003))-path(max(0,t-.003))).normalized();u=axis.cross(Vector((0,0,1))).normalized()
   if u.length<.6:u=axis.cross(Vector((1,0,0))).normalized()
   if fluid and result:
    prev_u,prev_v=result[-1][1:]
    projected=prev_u-axis*prev_u.dot(axis)
    if projected.length<.06:projected=prev_v-axis*prev_v.dot(axis)
    u=projected.normalized()
    if u.dot(prev_u)<0:u=-u
   v=u.cross(axis).normalized();result.append((p,u,v))
  return result
 frames=make_frames(curve)
 if label=='upper current arm':
  # Keep the actual original shoulder-root frame; all later rings now
  # feed a contiguous descending whitewater side surge, rather than
  # preserving the rejected articulated elbow/palm outline.
  baseline=[(-15,80,0),(-31,79,2),(-54,74,4),(-68,65,8),(-75,53,14),(-72,42,24),(-74,31,34),(-75,21,39),(-75,16,40)] if phase<0 else [(15,80,-8),(30,79,-4),(54,74,-8),(68,65,-12),(75,54,-18),(73,43,-25),(75,32,-34),(75,22,-39),(76,16,-41)]
  original_frames=make_frames(lambda t:flowing_curve(baseline,t))
  for j,(P,U,V)in enumerate(frames):
   t=j/rows;gate=clamp((t-.025)/.17);gate=gate*gate*(3-2*gate)
   OP,OU,OV=original_frames[j];frames[j]=(OP.lerp(P,gate),OU.lerp(U,gate).normalized(),OV.lerp(V,gate).normalized())
 def sample(t,a):
  # The local frame follows the swept volume rather than snapping
  # surface strips to the nearest loft ring. Continuous interpolation
  # avoids the former polygonal stepping in the visible whitewater.
  q=t*rows;j=min(rows-1,int(q));blend=q-j
  p0,u0,v0=frames[j];p1,u1,v1=frames[j+1]
  if fluid:p=p0.lerp(p1,blend);U=u0.lerp(u1,blend).normalized();V=v0.lerp(v1,blend).normalized()
  else:p,U,V=frames[round(t*rows)]
  u,f=(math.cos(a),math.sin(a)) if fluid else section(a);
  if label=='interwoven current':
   f=math.copysign(abs(f)**.74,f);u=math.copysign(abs(u)**.86,u)
  turn=(.18*math.sin(t*PI+phase) if "interwoven" in label else .65*math.sin(t*PI*.85+phase) if "current arm" in label or "palm" in label or "finger" in label else .0)
  if label=="upper current arm":turn+=(-.45 if phase<0 else -.55)*wave(t)
  oldU,oldV=U,V;U=oldU*math.cos(turn)+oldV*math.sin(turn);V=-oldU*math.sin(turn)+oldV*math.cos(turn);r=stip(t)**(.52 if sharp else .34);r*=1-.65*t if sharp else 1
  # Sparse asymmetric ripples make broken water edges rather than inflated
  # cylinders. On serrated crests and fingers, individual teeth are geometry.
  teeth=max(0,1-abs((t*(6 if serrated else 3)+phase*.16)%1-.57)/.22) if serrated else (.5+.5*math.sin(t*PI*5+phase))**4
  if label in ('webbed palm','upper current arm','raised blade of spiral foam'):
   teeth=max(max(0,1-abs(t-c)/w)**.72*h for c,w,h in ((.28,.16,.85),(.51,.13,.5),(.79,.16,1.0)))
  skew=(.035 if fluid else .11 if serrated else .045)*math.sin(t*(7 if fluid else 13)+phase)
  W=width(t)*r*(1+skew*u+(.44 if label=='raised blade of spiral foam' else .13 if fluid else .46 if serrated else .05)*teeth*max(0,u)**3)
  D=depth(t)*r*((.96+.04*abs(f)) if fluid else (.85+.15*abs(f)));
  if label=='interwoven current':
   # Authored falling faces keep the transported orthonormal frame
   # but become broad, shallow water curtains after the crest.
   gate=clamp((t-.34)/.20)*clamp((1-t)/.13) if phase>=0 else clamp((t-.12)/.22)*clamp((1-t)/.14)
   gate=gate*gate*(3-2*gate)
   W*=1+(0.08 if phase>=0 else 0.14)*gate
   D*=1-(0.28 if phase>=0 else 0.32)*gate
  if label=='interwoven current' and phase>=0:
   # A descending waterfall neck narrows into the flaring base, rather
   # than retaining the equal tube thickness of a manufactured ring.
   taper=1-.27*math.exp(-((t-.80)/.13)**2)*clamp((t-.58)/.08)
   W*=taper;D*=taper
  if label in ('upper current arm','webbed palm'):
   D*=(.72+.32*max(0,-u))*(1+.05*math.sin(7*t+phase)*max(0,-u));W*=1+.04*math.sin(7*t+phase)*max(0,u)
  if label=='upper current arm':
   # As the surge falls, the thin sheet broadens beside the main breaker;
   # no broad muscular shoulder, isolated palm or wrist. The taper at
   # the distal wash forms irregular free edges of one contiguous flow.
   gate=clamp((t-.09)/.20)*clamp((.94-t)/.12);gate=gate*gate*(3-2*gate)
   W*=1-.18*gate+.10*gate*max(0,u)**3*max(0,math.cos(17*t+phase))
   if phase<0: W*=1-.27*math.exp(-((t-.40)/.18)**2)
   D*=1-.48*gate
  curled=label in ('interwoven current','upper current arm','webbed palm','lower current leg','raised blade of spiral foam') or label.startswith('jagged base spray blade')
  if curled:
   roll=.32 if label=='interwoven current' else .26 if label in ('upper current arm','webbed palm') else .23
   if label=='lower current leg':roll=.44
   if label in ('upper current arm','webbed palm'):roll=.34
   # Offset across the sheet so the outer edges bend along the flow,
   # and the open centre is a different plane than the upper curl.
   sweep=roll*W*(u*u-.40)*(1 if phase>=0 else -1)
   depthfactor=.89+.11*(1-u*u) if label=='interwoven current' else .88+.10*(1-u*u)
   pos=p+U*(u*W)+V*(f*D*depthfactor+sweep)
  else:pos=p+U*(u*W)+V*(f*D)
  if label in ('interwoven current','upper current arm') and .012<t<.988:
   # A full-width water volume can fold into itself at a tight internal
   # elbow, even with transported frames. Squeeze only its inward lobe
   # against the local smooth radius; retain the expansive outer curl.
   c0=curve(t-.012);c1=curve(t);c2=curve(t+.012)
   b0=c1-c0;b1=c2-c1
   K=b1.normalized()-b0.normalized()
   if K.length>1e-5:
    limit=.81*(b0.length+b1.length)*.5/K.length
    direction=K.normalized()
    extent=(pos-p).dot(direction)
    if extent>limit*.50:
     corrected=limit*.50*(1+math.tanh((extent-limit*.50)/(limit*.50)))
     pos-=direction*(extent-corrected)
  if label=="interwoven current":
   # Actual shallow longitudinal water furrows run down the falling
   # curtain. Each continuous groove follows the transported flow
   # frame; no disconnected floating decoration or roughness-only hack.
   gate=clamp(min((t-.27)/.14,(.87-t)/.15))
   groove=2.0*gate*(.5+.5*math.cos(6*a+2.1*PI*t+phase))**2
   if phase>=0:groove*=clamp((pos.z+41.17683)/5)
   pos-=(pos-p).normalized()*groove
   # The new cambered breaker has a wider low lip; lift only near the
   # physical pool. No hard clipping or zero-normal underside.
   y=pos.y-.23;pos.y=.23+.5*(y+math.sqrt(y*y+.09))
  if label=="lower current leg" or label.startswith('jagged base spray blade'):pos.y=max(.25,pos.y)
  tipfoam=foam or (t>.68 and label in ("curved web finger","webbed palm","swept horn","forked crown crest"))
  if label=='raised blade of spiral foam':
   y=pos.y-.28;pos.y=.28+.5*(y+math.sqrt(y*y+.14))
   if phase<.5:
    # The upper foam shelf was higher than both horns; fold it into the
    # true wave crest and add a sharp irregular spilling lip, preserving
    # the shoulder-contact region.
    peak=clamp((pos.y-97)/18)
    pos.y-=7.5*peak*peak
    fringe=max(0,math.cos(9*PI*t+1.4))*wave(t)
    pos+=U*(3.3*fringe*max(0,u)**3)+V*(2.8*fringe*max(0,-f))
    tooth=max(0,1-abs((t*9+.16)%1-.57)/.24)
    pos.y+=3.3*tooth*max(0,f)**.9*clamp((pos.y-92)/10)
   # White surf runs along the crest lip, receding into the deep blue
   # at the folded root; its exposed edge is bright from either side.
   edge=section(a)[0]
   crest=clamp((.82-abs(edge))*1.9)
   scallop=.52+.48*math.sin(9*PI*t+2.1*edge)
   white=.28+.69*clamp(crest+.34*scallop*max(0,edge))
   return tuple(pos),pigment(white,.95*(1-white),.02*(1-white))
  paint_u,paint_f=section(a)
  col=colors(t,paint_u,paint_f,phase,tipfoam)
  if label=='interwoven current':
   # Advancing fingers of whitewater along actual curling geometry.
   crest_gate=clamp((.41-t)/.28)
   wash_gate=clamp((t-.70)/.22)
   finger_wave=math.sin(22*t+phase+2.8*paint_u)
   fork_wave=math.sin(43*t+phase*2-4.0*paint_u)
   foam_edge=clamp((.17+.19*crest_gate+.12*wash_gate-abs(paint_u-.26-.13*finger_wave))*6)
   breakup=clamp((.20+finger_wave+.25*fork_wave)*1.3)
   surf=max(col[0],(.88*crest_gate+.81*wash_gate)*foam_edge*(.47+.53*breakup))
   remain=(1-surf)/max(.001,1-col[0])
   col=pigment(surf,col[1]*remain,col[2]*remain)
  pos=spread(pos,t)
  if label=='interwoven current' and phase>=0:
   # A breaker is steep near its front lip and descends along a
   # slanted, broad sloping back. A symmetric loop is a pretzel.
   # Shape the broad middle/lower back without moving either real
   # shoulder or grounded root; attached foam and trough sample this
   # same deformed surface.
   gate=clamp(min((pos.y-18)/18,(76-pos.y)/18))
   gate=gate*gate*(3-2*gate)
   # Preserve the previous exact native depth limit, tapering the bend
   # smoothly to zero at the original outermost point.
   pos.z-=8.0*gate*(1-math.exp(-max(0,pos.z+41.17683)/8.0))
   # Crest rises into a divergent open face, not a rounded crown dome.
   pos.y-=4.8*clamp((pos.y-99)/14)**2
   pos.y-=2.7*math.exp(-((t-.52)/.135)**2)*clamp((pos.y-23)/20)
   # Thin falling current becomes a shallow wash before joining the
   # fixed final apron, not an inflated horizontal ring segment.
   wash=clamp((t-.73)/.12)*clamp((1-t)/.09)
   pos.y*=1-.32*wash
   # Seat the existing first right-arm bearing rings within the
   # continuous upper wave rather than a nearly exposed root.
   root=math.exp(-((pos.x-15)/11)**2-((pos.y-81)/9)**2-((pos.z+8)/10)**2)*clamp((pos.z+30)/8)
   pos.y-=4.2*root;pos.z+=1.4*root
  if label=='interwoven current':
   # Continuous deforming wave surface: upper crest stays rooted, while
   # the returning current spreads across the lower centre into a
   # diagonal sheet, giving the upper aperture a slanted, tapering
   # bottom instead of a mathematically round donut.
   y=pos.y; x=pos.x
   gate=math.exp(-((y-35.)/23.)**2)*clamp((y-2.)/9.)*clamp((83.-y)/18.)
   if phase<0:
    # Local horizontal shear moves the inner high face inwards and
    # broadens its positive-facing sheet, not its side-view depth.
    center=-24.+.55*max(0.,55.-y)
    offset=x-center
    pos.x+=gate*(14.5+16.5*math.tanh(offset/14.))
    # In the side view the lower sheet also folds into the main
    # falling water. Converge only below the genuine high aperture.
    pos.z-=11.0*math.exp(-((y-27.)/14.)**2)*(y*y/(y*y+100.))
   else:
    # Outer falling curtain stops curling up into the low ring.
    # Continue its physical fall outward before meeting the existing apron.
    pos.x+=10.5*math.exp(-((y-17.)/19.)**2)*(y*y/(y*y+100.))
  if label=='interwoven current':
   # The falling faces carry broad cyan water and long delicate
   # pale veins, never a solid navy metallic girdle.
   vein=clamp((.14-abs(math.sin(5.6*paint_u+.7*math.sin(5*t+phase))))*6.0)
   rim=clamp((abs(paint_u)-.80)*5.0)
   trough=clamp((-paint_f-.18)*2.0)
   white=max(.55*vein,.76*rim,.64*col[0])
   white=max(white,.62*clamp((t-.62)*2.8)*(.38+.62*rim))
   dark=.83*trough
   ink=.74*clamp((-paint_u-.82)*6.0)
   col=pigment(white*(1-ink),.99*(1-white)*(1-dark)*(1-ink),.98*(1-white)*dark*(1-ink))
  if label=='upper current arm':
   # Broad trailing whitewater side sheet, no additional shoulder
   # displacement/sag and no artificially widened distal palm.
   edge=clamp((abs(paint_u)-.86)*7.0)
   vein=clamp((.16-abs(math.sin(4.6*paint_u+.65*math.sin(t*5+phase))))*5.0)
   white=max(col[0]*.80,.70*vein,.78*edge)
   dark=.78*clamp((-paint_f-.12)*2.1)
   ink=.70*clamp((-paint_u-.82)*6.0)
   col=pigment(white*(1-ink),.98*(1-white)*(1-dark)*(1-ink),.96*(1-white)*dark*(1-ink))
  if label=='forked crown crest':
   # Indigo wedge with a narrow bright wave edge, both sides of the
   # actual two-pronged crown retain dark silhouette from native views.
   rim=clamp((abs(paint_u)-.70)*4.4)*clamp((.92-t)*4)
   hornfoam=clamp((t-.78)*3.7)*clamp((paint_u+.30)*1.9)
   col=pigment(.87*max(rim,hornfoam),.65*rim+.18*hornfoam,.97*(1-max(rim,hornfoam)))
  if label=='swept horn':
   # Preserve the physical original crown/floor frame after the deliberate
   # profile widening. The local upper horn feather has a shorter tip.
   pos.y-=0.0329412*max(0,pos.y-125.)
   # Dark angular crown spike with distinct cyan inner bevel and narrow
   # irregular white edge; actual dark ink underside preserves profile.
   edge=clamp((abs(paint_u)-.57)*3.4)*clamp((.93-t)*5.0)
   white=.88*edge
   halo=clamp((paint_u+.35)*2.9)*clamp((.73-abs(paint_u))*4.2)
   ink=.82*clamp((-paint_u-.63)*4.7)*clamp((.86-t)*4.0)
   col=pigment(white*(1-ink),.97*(1-white)*halo*(1-ink),.99*(1-white)*(1-halo)*(1-ink))
  # The old raw envelope is the native rig's normalization basis.
  # Tiny trailing spray extensions, not larger torso/shoulders, retain
  # its exact lateral and depth limits at the low ends of these currents.
  if label=='upper current arm' and phase>0:
   pos.x+=4.16137*clamp((pos.x-80.)/11.13367)
  if label=='curved web finger':
   pos.x-=2.29610*clamp((-pos.x-80.)/9.4)
   pos.z+=6.13752*clamp((pos.z-45.)/5.99096)-6.11163*clamp((-pos.z-45.)/6.98206)
  return tuple(pos),col
 part(name,label,joint,rows,sides,sample)
 def surface_normal(t,a):
  # At a curled ribbon the radial direction is not its real normal.
  # Offset the whitewater layer along the local loft tangent cross
  # product rather than through its folded cyan sidewall.
  p=Vector(sample(t,a)[0])
  dt=Vector(sample(min(1,t+.001),a)[0])-Vector(sample(max(0,t-.001),a)[0])
  da=Vector(sample(t,a+.008)[0])-Vector(sample(t,a-.008)[0])
  n=dt.cross(da).normalized()
  if label in ('interwoven current','upper current arm'):
   # The actual vertical sheeting/sheer displacement changes the centre
   # of the cross-section. Use its physical opposite point, not the
   # old rounded spline axis, to keep the thin extruded foam wound out.
   radial=p-Vector(sample(t,a+PI)[0])
  else:radial=p-spread(curve(t),t)
  if n.dot(radial)<0:n=-n
  return p,n
 if label=='interwoven current':
  CURRENT_SAMPLES.append(surface_normal)
  for azimuth,lo,hi in [(1.32,.17,.88),(-1.50,.25,.82)]:
   def foamtrace(t,a):
    u=lo+(hi-lo)*t;theta=azimuth+.18*math.sin(t*4+phase)+.045*math.sin(t*9+phase)
    q=stip(t)**.62
    # Conform both sides of this closed whitewater skin to the exact round
    # current. It is a soft surface layer, not a tangent board standing off
    # the wave, so the white edge has no false black shadow gap.
    lobes=.78+.22*math.sin(7*PI*t+phase)+.12*math.sin(13*PI*t+phase*.7)
    angle=theta+(.48*q*lobes)*math.cos(a)+.045*q*math.sin(8*PI*t)
    P,normal=surface_normal(u,angle)
    pos=P+normal*(.20+(.42+.65*max(0,math.sin(5*PI*t+phase)))*q*math.sin(a))
    if phase>=0 and pos.z < -40.5:
     pos.z=-40.5-.67683*math.tanh((-40.5-pos.z)/.67683)
    white=.82+.16*(1-abs(math.cos(a)))*wave(t)
    return tuple(pos),pigment(white,.98*(1-white),0)
   part(name,'surface foam eddy ribbon',joint,18,10,foamtrace)

 # The raised white lip physically follows the actual local sheet, on
 # both exposed faces. Same attachment as the parent water, not a new
 # floating decorative limb. Each seam feathers into the cyan surface.
 if label in ('upper current arm','webbed palm'):
  for azimuth in (-1.36,1.43):
   def arm_foam(t,a):
    lo,hi=(.12,.92) if label=='upper current arm' else (.08,.91)
    v=lo+(hi-lo)*t;theta=azimuth+.12*math.sin(4*t+phase)+.035*math.sin(9*t+phase)
    taper=stip(t)**.60
    angle=theta+(.37 if label=='upper current arm' else .24)*taper*math.cos(a)
    P,normal=surface_normal(v,angle)
    pos=P+normal*(.20+.32*taper*math.sin(a))
    white=.82+.16*(1-abs(math.cos(a)))*wave(t)
    return tuple(pos),pigment(white,.98*(1-white),0)
   part(name,'arm whitewater seam' if label=='upper current arm' else 'palm whitewater seam',joint,22,8,arm_foam)
 return sample,surface_normal



# One high breaking wave with a continuous descending curtain to the
# shallow base. The second loft is its inner return wall, joining the
# shoulder and lower apron; never two independent horizontal ribbon loops.
blade('interwoven current','body',[(-25,80,12),(-13,87,1),(6,93,-15),(30,90,-25),(46,78,-25),(47,59,-16),(39,38,2),(28,19,15),(20,9,24),(0,7,19)],lambda t:12.0+4.9*wave(t)-4.0*t,lambda t:13.0+3.8*wave(t)+1.8*t,38,20,.7,False,True)
blade('interwoven current','body',[(-25,78,8),(-27,69,17),(-26,54,22),(-20,39,24),(-14,28,22),(-10,20,19),(-6,13,16),(3,8,14),(20,7,12)],lambda t:7.4+3.1*wave(t)+3.0*t,lambda t:5.1+2.0*wave(t),38,20,-1.6,False,True)
blade('raised blade of spiral foam','body',[(-42,93,20),(-34,101,15),(-20,105,7),(-2,104,-7),(24,98,-23),(46,84,-25),(51,68,-17),(51,57,-6)],lambda t:11.5+4.8*wave(t)+4.0*math.sin(4*PI*t)**2,lambda t:3.3+2.1*wave(t),32,20,.1,True,True,True)
# The source is a crashing, triangular fan of white water below the
# crest rather than two equal tubes surrounding an empty circle.
# Replace the old low foam ribbon with one closed sloping broad sheet,
# seated through the existing body return and both original foot roots.
def crash_apron(t,a):
 u,v=section(a)
 r=stip(t)**.42
 # Large spreading low splash, sloping narrow crest. All source root
 # and physical extent anchors remain the original primary/feet.
 y=1.2+81.0*t
 x=-10+26*t+4.0*wave(t) + r*(38.0-10*t)*math.copysign(abs(u)**.82,u)
 z=18-39*t + r*(18.5-5*t)*math.copysign(abs(v)**.68,v)
 # Angled plunging wash: the rising edge is visibly triangular; the
 # rounded bottom lip is gone. Broken water runs down the same sheet.
 y+=r*(5.2*max(0,u)-3.4*max(0,-u))*wave(t)
 z+=r*(2.4*math.sin(PI*t+u*2.6)+2.0*u*u)
 finger=clamp((.28-abs(u-.32*math.sin(4*t)))*5.5)
 foam=clamp((.55-t)*2.2)*(.60+.40*max(0,v))
 crestfoam=clamp((.22-abs(t-.42-.19*u))*7)*clamp(v+.6)
 white=max(.72*foam,.86*crestfoam,.82*finger*clamp((.78-t)*2.5))*clamp((.82-t)*2.4)
 dark=clamp((t-.18)*2.7)*clamp((.78-v)*1.9)
 return(x,y,z),pigment(white,.96*(1-white)*(1-dark),.98*(1-white)*dark)
part(name,'raised blade of spiral foam','body',30,18,crash_apron)
# Short water face support buried within the crest instead of a visible neck.
blade('slanted neck and shoulder surge','body',[(-32,74,7),(-28,81,9),(-21,88,10),(-14,93,8),(-13,94,8)],lambda t:9.1+5.5*wave(t),lambda t:3.7+2.6*wave(t),24,20,-.7,True,False,True)
# Thin angular profile mask angled toward the same leftward profile as
# the sprite. No inflated humanoid forehead or face sockets.

# Strong leftward profile, dark folded cheek and tapered hooked snout.
yaw=-1.02;cy=math.cos(yaw);sy=math.sin(yaw)
def headturn(p):
 x,y,z=p;zz=(z-9)*1.40;x*=1.33;return(-10+x*cy+zz*sy,y,-x*sy+zz*cy+9)
def mask(t,a):
 vals=[(-28,0,81,0,0),(-21,-1,88,12.5,5.8),(-13,-1,95,17,6.2),(-4,0,98,17.3,6.1),(3,0,97,14.1,5.3),(8,0,95,12.7,5.4),(14,0,91,10.4,4.7),(20,0,90,9.1,3.4),(22,0,91,6.1,2.3),(23,0,92,0,0)]
 q=t*(len(vals)-1);i=min(len(vals)-2,int(q));f=q-i;z,x,y,w,h=[a+(b-a)*f for a,b in zip(vals[i],vals[i+1])]
 u,v=section(a)
 # Actual broad crest sheet bends around both flanks. The underside
 # remains concave and dark, white water spills across the upper lip.
 y-=w*.24*u*u; z+=w*.13*u*u
 # Crest fingers at the rear blend into the body; fixed eye landmarks
 # remain untouched on the forward profile.
 rear=clamp((.58-t)/.36)
 ridge=max(0,v)*rear*(.45+.55*math.sin(5*PI*t+2.8*u)**2)
 y+=3.6*ridge
 z-=1.8*ridge*max(0,v)
 curl=max(0,1-abs((t*4.5+.15)%1-.61)/.23);w*=1+.08*curl*max(0,-u)
 # Broad swept head crest rises ABOVE the shoulder wave. Its root
 # and actual lateral eyes retain the original physical attachment.
 crown=clamp((.73-t)/.29)*clamp((t-.06)/.17)*clamp((v+.16)*1.8)
 y+=(9.0-4.0*clamp((.48-t)/.19))*crown
 w*=1+(.75-.43*clamp((.48-t)/.19))*clamp((.64-t)/.33)*clamp((t-.06)/.17)
 z-=3.5*crown
 # Crest and the two dark eye channels survive, but the low forward
 # snout is a folded thin sheet, not a distinct animal chin.
 muzzle=clamp((t-.92)/.08); low=clamp((-v+.08)*1.8)
 h*=1-.42*muzzle*low
 z-=2.7*muzzle*muzzle
 y+=3.1*muzzle*low
 pos=headturn((x+w*u,y+h*v,z))
 foam=clamp((v+.07)*1.7)*(.83+.16*math.sin(t*12+.2))
 dark=max(clamp((-.07-v)*2.7),.85*crown*clamp((abs(u)-.15)*1.6))
 white=max(.87*foam,.32*clamp((t-.79)*4.3))
 foam_finger=rear*clamp((v+.18)*2.0)*(.75+.25*math.sin(7*PI*t+3*u))
 white=max(white,.94*foam_finger,.58*clamp((.37-t)/.25)*clamp((abs(u)-.35)*2.7))
 white*=1-.86*crown*clamp((abs(u)-.25)*1.8)
 side_ink=clamp((abs(u)-.34)*2.8)*clamp((.55-v)*2.1)
 white*=1-.85*side_ink;dark=max(dark,.95*side_ink)
 eye_band=clamp((abs(u)-.78)*5.0)*clamp(1.0-abs(z-12.7)/8.0)*clamp((.45-v)*2.6);white*=1-.88*eye_band;dark=max(dark,.72*eye_band)
 return pos,pigment(white,.96*(1-white)*(1-dark),.96*(1-white)*dark)
part(name,'angular water mask','head',26,20,mask)
# Actual lateral eye slots are cut into the side of the narrow face,
# not forward-facing humanoid eye sockets. Thin bright needle slits and
# very shallow angular dark rim move with native blink/focus.
for side in (-1,1):
 def slit(t,a):
  r=stip(t)**.48;u,f=section(a);x=side*(12.45-2.5*t);y=92.3-1.8*t;z=8.8+10.8*t
  return headturn((x+.30*r*f,y+2.65*r*u,z)),pigment(0,0,.28)
 part(name,'narrow angular spectral eye socket','lid_0',12,14,slit)
 def focus(t,a):
  r=stip(t)**.48;u,f=section(a);x=side*(12.4-2.1*t)+side*.53;y=92.6-1.45*t;z=9.9+8.1*t
  return headturn((x+.40*r*f,y+2.38*r*u,z)),pigment(.96,.04,0)
 part(name,'tiny pointed spectral gaze','focus_0',12,14,focus)
 def ridge(t,a):
  r=stip(t)**.53;u,f=section(a);x=side*(12.55-2.6*t);y=94.05-1.8*t;z=7.8+11.3*t
  return headturn((x+.25*r*f,y+1.0*r*u,z)),pigment(0,.025,.72)
 part(name,'sharp angled brow blade','brow_left' if side<0 else 'brow_right',12,14,ridge)
# Two strongly swept, asymmetric narrow serrated crown blades.
for s,arm,tip,crest,foot in [(-1,'left','tip_left','crest','foot_left'),(1,'right','tip_right','crest_right','foot_right')]:

 if s<0:
  horn=[(-9,94,-3),(-11,101,-3),(-13,107,-6),(-14,111,-9),(-19,115,-12)]
  fork=[(-8,96,-3),(-12,103,-2),(-19,108,1),(-27,111,5)]
 else:
  horn=[(7,94,-3),(10,102,-4),(13,108,-6),(15,113,-9),(18,116,-13)]
  fork=[(8,96,-3),(14,103,-2),(20,107,2),(27,110,6)]
 # Wider high dark crown blades, not two tiny upright needles.
 # Growth starts after each real authored crest hinge/root.
 horn=[headturn((x*(1+.37*clamp((y-96)/18)),y+15.2*clamp((y-96)/20),z-8*clamp((y-96)/18))) for x,y,z in horn]
 fork=[headturn((x*(1+.32*clamp((y-96)/14)),y+12.2*clamp((y-96)/18),z-4*clamp((y-96)/14))) for x,y,z in fork]
 blade('swept horn',crest,horn,lambda t:11.6-3.6*t+11.0*wave(t),lambda t:5.1-1.5*t+3.2*wave(t),24,18,s*.5,False,True,True)
 blade('forked crown crest',crest,fork,lambda t:9.3-2.8*t+7.8*wave(t),lambda t:3.1+2.4*wave(t),20,16,s*.7,False,True,True)
 # Two asymmetrical trailing side streams fuse to the main breaker
 # through their full upper course. Only low foaming tails fan outward;
 # the former arm/wrist/talon owning joints remain for native motion.
 if s<0:
  upper=[(-15,80,0),(-26,72,11),(-25,58,20),(-23,43,22),(-29,29,25),(-43,20,29),(-62,14,36),(-79,11,42),(-87,9,44)]
 else:
  upper=[(15,80,-8),(27,75,-10),(41,65,-15),(49,49,-18),(51,33,-20),(56,22,-27),(67,14,-34),(83,11,-40),(90,9,-43)]
 arm_sample,arm_normal=blade('upper current arm',arm,upper,lambda t:7.5+7.8*wave(t)+3.4*math.exp(-((t-.56)/.26)**2),lambda t:1.7+0.65*wave(t),54,20,s*.9,False,True)
 # Three real torn whitewater streamers continue from each side of the
 # surging sheet. Their original distal motion owner remains, but these
 # are progressively tapering spray tails, not hooked fingers or claws.
 for i in (-1,0,1):
  X=s*(75+5.8*i);Z=39 if s<0 else -40;d=-s;offset=9*i
  points=[(s*60,14,Z+offset*.17),(s*68,12,Z+offset*.42),(s*75,11,Z+offset*.70),(s*(81+3*i),7+abs(i),Z+d*1.2+offset),(s*(86+2*i),4+abs(i),Z+d*2.3+offset),(s*(88+1.4*i),2.8+abs(i),Z+d*2+offset*1.10)]
  # Seat each actual digit inside the folded moving palm. Its root
  # follows the parent surface frame, not an unrelated world axis.
  def rooted_digit(t):
   P,N=arm_normal(t,PI/2+i*.67*s)
   return tuple(P-N*.55)
  delay=.018 if i!=0 else 0.
  points[0]=rooted_digit(.74+delay);points[1]=rooted_digit(.82+delay)
  points[2]=tuple(Vector(points[1]).lerp(Vector(points[2]),.70))
  blade('curved web finger',tip,points,lambda t:3.0*(1-.70*t),lambda t:1.0-.40*t,24,16,s*.9+i*.6,True,True,True)
 # Real sloping spindrift returns rapidly to a nearly flat wash.
 # Retain the original two foot hinge/support owners and both endpoints
 # but eliminate shins that read as planted physical animal legs.
 depth=1 if s<0 else -1;leg=[(s*5,24,2),(s*9,14,depth*5+(4 if s>0 else 0)),(s*16,6,depth*10+(4 if s>0 else 0)),(s*23,3.9,depth*16),(s*31,2.8,depth*22),(s*38,2,depth*29)]
 blade('lower current leg',foot,leg,lambda t:5.8+23.0*t+1.8*wave(t),lambda t:1.85+1.40*wave(t),24,20,s*.6,False,True)
 # Thin wedge feet: source's sharp triangular feet, not bulbous boots.
 def floorheight(t,a):
  u,f=section(a);r=stip(t)**.34;raw=1.7+.7*math.sin(t*7)+(2.6+1.1*math.sin(t*8))*r*f;return .5*(raw+math.sqrt(raw*raw+.09))
 floor0=min(floorheight(j/20,2*PI*i/20) for j in range(21) for i in range(1 if j in (0,20) else 20))
 def footmesh(t,a):
  u,f=section(a);r=stip(t)**.34;X=s*(12+20*t)+r*(16+15*t)*u*(1+.23*math.sin(t*16)*u);Y=floorheight(t,a)-floor0;Z=depth*7+depth*31*t+5.8*r*math.sin(t*11)
  # Ground contact geometry retains its precise original flat footprint.
  # Colour is a bright frothy eddy rim around a cyan pool, not shoes.
  rim=clamp((abs(u)-.30)*2.8)
  broken=.68+.32*math.sin(5*PI*t+s*.7)**2
  eddy=clamp((.18-abs(f-.35*math.sin(5*t+s*.6)))*6)
  white=max(.88*rim*broken,.76*eddy)*clamp((f+.5)*1.6)
  dark=.44*clamp((-f-.20)*2.6)
  return(X,Y,Z),pigment(white,.96*(1-white)*(1-dark),.97*(1-white)*dark)
 part(name,'braced water foot',foot,20,20,footmesh)
 for i in (-1,1):
  # Jagged little secondary wave breakers at both ankles.
  splash=[(s*17,5,depth*8),(s*(18+2*i),10,depth*11),(s*(20+4*i),8,depth*14),(s*(23+4*i),4,depth*20)]
  blade('foaming foot spur',foot,splash,lambda t:3.8-1.9*t,lambda t:1.25,16,16,s*.6+i*.3,True,True,True)
# Jagged froth flaring around the base of the open vortex. These are
# pointed coherent splashes attached at the lower current, not white balls.
for i,points in enumerate([
 [(-19,20,10),(-23,28,15),(-28,24,22),(-37,13,24)],
 [(-11,17,7),(-2,21,15),(4,19,23),(12,12,27)],
 [(9,18,7),(17,23,-8),(23,19,-14),(32,9,-20)],
 [(0,30,-1),(10,25,-8),(23,16,-17),(36,7,-25),(49,2,-30)],
 [(0,30,8),(-10,25,13),(-24,16,19),(-37,7,27),(-49,2,32)]
]):
 blade('jagged base spray blade '+str(i),'body',points,(lambda t:12.8+7.0*wave(t)-2*t) if i>=3 else (lambda t:4.2+2.2*wave(t)-1.6*t),(lambda t:2.6+1.2*wave(t)) if i>=3 else (lambda t:1.3+.6*wave(t)),20,16,i*.9,True,True,True)
# Local blade-like shadow troughs physically cut through the surface current.
# They follow the two distinct contours and use their original ink palette.
# Two dark channels conform to the actual bearing current as closed
# shallow surface ribbons. They cannot hover off the newly curved sheet.
def dark_channel(label,parent,lo,hi,azimuth):
 def section_at(t,a):
  q=stip(t)**.62
  u=lo+(hi-lo)*t
  theta=azimuth+.11*math.sin(t*5)
  P,N=CURRENT_SAMPLES[parent](u,theta+.12*q*math.cos(a))
  pos=P+N*(.40+.075*q*math.sin(a))
  return tuple(pos),pigment(.02,.18+.10*wave(t),.75-.10*wave(t))
 part(name,label,'body',20,16,section_at)
dark_channel('dark angular inner current cut',1,.19,.78,1.0)
dark_channel('dark angular upper current cut',0,.10,.44,-1.0)
scene['source']='Authorized Northstar F045 Kettlurk 2603 sprite; rooted asymmetric descending breaker, distinct swept crown and original spectral-eye and curtain rig.'
scene['native_rebuild']='tools/build-northstar-kettlurk.py'
sys.path.insert(0,str(Path(__file__).resolve().parent))
from kettlurk_breaker import apply_kettlurk_breaker
apply_kettlurk_breaker(parts)
from kettlurk_crest_whitewater import enrich_kettlurk
enrich_kettlurk(parts)
from kettlurk_horizontal_wave import apply_horizontal_wave
apply_horizontal_wave(parts)
from kettlurk_wave_refinement import apply_wave_refinement
apply_wave_refinement(parts)
# The editable mesh uses the exact frozen compact triangle stream. Blender
# originally sampled evaluated quads *before* the analytic deformation, so
# preserving those quads in the saved file allows its tessellator to choose
# a different diagonal after deformation. Rebuild only the mesh datablock;
# the original objects, collection, owner tags and material stay intact.
for i,(ob,p) in enumerate(zip(objects[name].objects,parts)):
 assert ob['native_part']==p['name'] and ob['native_joint']==p['joint']
 old=ob.data;old_name=old.name
 assert old.users==1 and old.shape_keys is None
 assert len(old.vertices)==len(p['positions'])==len(p['pigments'])
 materials=list(old.materials)
 assert len(materials)==1
 faces=[tuple(p['indices'][j:j+3]) for j in range(0,len(p['indices']),3)]
 me=bpy.data.meshes.new(old_name+' / exact native triangles')
 me.from_pydata([xyz(v) for v in p['positions']],[],faces)
 me.update()
 for key,value in old.items():me[key]=value
 for mat in materials:me.materials.append(mat)
 native_weights=me.color_attributes.new(name='NativePigmentWeights',type='FLOAT_COLOR',domain='POINT')
 preview_weights=me.color_attributes.new(name='PreviewPigmentWeights',type='FLOAT_COLOR',domain='POINT')
 for j,w in enumerate(p['pigments']):
  native_weights.data[j].color=(*w,1)
  preview_weights.data[j].color=live_mix(p['name'],(*w,1))
 for poly in me.polygons:poly.use_smooth=True
 me.update();me.calc_loop_triangles()
 # Compare cyclic oriented faces, not unoriented triples or vertex counts.
 def cyclic(v):
  v=tuple(v);return min(v,v[1:]+v[:1],v[2:]+v[:2])
 assert sorted(cyclic(t.vertices) for t in me.loop_triangles)==sorted(cyclic(t) for t in faces),(i,p['name'])
 ob.data=me
 bpy.data.meshes.remove(old)
 me.name=old_name
(out/'kettlurk-guardian.json').write_text(json.dumps(dict(schema=1,parts=parts),separators=(',',':'))+'\n',encoding='utf8')
bpy.ops.wm.save_as_mainfile(filepath=str(out/'kettlurk-guardian.blend'),compress=True)
print('vertices',sum(len(p['positions'])for p in parts),'parts',len(parts),flush=True)
if mesh_only:sys.exit(0)
# Real exported geometry only, including actual lid/focus/brow meshes;
# matte lighting intentionally avoids glossy toy-like reflections.
bpy.ops.mesh.primitive_plane_add(size=200,location=(0,0,-.008));m=bpy.data.materials.new('matte neutral studio ground');m.diffuse_color=(.21,.23,.25,1);bpy.context.object.data.materials.append(m)
scene.world.color=(.18,.18,.18);scene.view_settings.view_transform='Standard';scene.view_settings.exposure=-.24
for loc,power,size,col in [((-3,-4,4),380,3,(1,.98,.94)),((4,-2,3),155,4,(.86,.91,1)),((1,4,4),250,3,(.91,.96,1))]:
 bpy.ops.object.light_add(type='AREA',location=loc);o=bpy.context.object;o.data.energy=power;o.data.shape='DISK';o.data.size=size;o.data.color=col;o.rotation_euler=(Vector((0,0,.58))-o.location).to_track_quat('-Z','Y').to_euler()
bpy.ops.object.camera_add();cam=bpy.context.object;cam.data.type='ORTHO';cam.data.ortho_scale=2.02;scene.camera=cam
scene.render.engine='CYCLES';scene.cycles.device='CPU';scene.cycles.samples=14;scene.cycles.use_denoising=True;scene.render.resolution_x=800;scene.render.resolution_y=960;scene.render.resolution_percentage=100;scene.render.image_settings.file_format='PNG'
for v,loc in [('front',(0,-4.6,1.15)),('front-three-quarter',(-3.3,-3.3,1.28)),('other-three-quarter',(3.3,-3.3,1.28)),('rear',(0,4.6,1.15)),('side',(-4.6,0,1.15)),('other-side',(4.6,0,1.15))]:
 cam.location=loc;cam.rotation_euler=(Vector((0,0,.64))-cam.location).to_track_quat('-Z','Y').to_euler();scene.render.filepath=str(preview/('kettlurk-'+v+'.png'));bpy.ops.render.render(write_still=True)
