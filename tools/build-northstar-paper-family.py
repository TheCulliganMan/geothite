"""Original Northstar animated folded note papers; native sculpt surfaces."""
import bpy,bmesh,json,math,sys
from pathlib import Path
PI=math.pi
out=Path(sys.argv[sys.argv.index('--')+1]);out.mkdir(parents=True,exist_ok=True)
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
scene=bpy.context.scene;coll=bpy.data.collections.new('Northstar · original evolved first partners');scene.collection.children.link(coll)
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
 mats={'jotlet':(13/31,9/31,6/31,1),'memofold':(12/31,7/31,14/31,1),'recallisk':(8/31,18/31,15/31,1)}
 mat=bpy.data.materials.new(label);mat.diffuse_color=mats[species];mat.use_nodes=True;nodes=mat.node_tree.nodes;links=mat.node_tree.links;attr=nodes.new('ShaderNodeVertexColor');attr.layer_name='NativePigmentWeights';sep=nodes.new('ShaderNodeSeparateColor');links.new(attr.outputs['Color'],sep.inputs[0]);pals={'jotlet':((30/31,28/31,16/31),(13/31,9/31,6/31)),'memofold':((28/31,21/31,26/31),(12/31,7/31,14/31)),'recallisk':((29/31,27/31,22/31),(8/31,18/31,15/31))};light,dark=pals[species];sums=[];parts_c=[];
 for j,c in enumerate(((1,1,1),light,dark)):
  c=tuple((v/12.92 if v<=.04045 else ((v+.055)/1.055)**2.4) for v in c)
  scale=nodes.new('ShaderNodeVectorMath');scale.operation='SCALE';scale.inputs[0].default_value=c;links.new(sep.outputs[j],scale.inputs['Scale']);parts_c.append(scale.outputs['Vector'])
 for a,b in ((parts_c[0],parts_c[1]),):
  add=nodes.new('ShaderNodeVectorMath');add.operation='ADD';links.new(a,add.inputs[0]);links.new(b,add.inputs[1]);sums.append(add.outputs['Vector'])
 add=nodes.new('ShaderNodeVectorMath');add.operation='ADD';links.new(sums[0],add.inputs[0]);links.new(parts_c[2],add.inputs[1]);links.new(add.outputs['Vector'],nodes.get('Principled BSDF').inputs['Base Color']);nodes.get('Principled BSDF').inputs['Roughness'].default_value=.52;me.materials.append(mat)



from mathutils import Vector
def clamp(x):return max(0,min(1,x))
def wave(t):return max(0,math.sin(PI*t))
def curve(species,name,joint,rows,sides,center,width,depth,colour):
 frames=[];prev=None
 for j in range(rows+1):
  t=j/rows;p=Vector(center(t));d=(Vector(center(min(1,t+.001)))-Vector(center(max(0,t-.001)))).normalized()
  if prev is None:
   lateral=d.cross(Vector((0,0,1))).normalized()
   if lateral.length<.5:lateral=d.cross(Vector((1,0,0))).normalized()
  else:
   lateral=prev.rotation_difference(d)@lateral;lateral=(lateral-d*lateral.dot(d)).normalized()
  normal=lateral.cross(d).normalized()
  frames.append((p,lateral.copy(),normal));prev=d
 def sample(t,a):
  u=math.cos(a);f=math.sin(a);p,lateral,normal=frames[round(t*rows)]
  r=wave(t)**.48
  return tuple(p+r*(width(t)*u*lateral+depth(t)*f*normal)),colour(t,u,f)
 mesh_part(species,name,joint,rows,sides,sample,0)

def oval(species,name,joint,center,radii,colour,rows=18,sides=22):
 def p(t,a):
  r=wave(t);u=math.cos(a);v=math.sin(a)
  return(center[0]+r*radii[0]*u,center[1]-radii[1]*math.cos(PI*t),center[2]+r*radii[2]*v),colour(t,u,v)
 mesh_part(species,name,joint,rows,sides,p,0)




def sheet(species,name,joint,c,w,h,tilt=0,fold=1,depth=1.8,pitch=0,flip=1):
 # Rectilinear paper faces with a genuinely bent triangular corner and
 # compressed thin edge. This creates closed thin sheets instead of
 # ellipsoids, preserving the fold on the rear and its dark underside.
 ca,sa=math.cos(tilt),math.sin(tilt);cp,sp=math.cos(pitch),math.sin(pitch)
 def sample(t,a):
  q=-math.cos(PI*t);r=(max(0,1-q**24))**.16
  su,sv=math.cos(a),math.sin(a)
  u=r*math.copysign(abs(su)**(.20 if species=="recallisk" else .28),su)
  v=q
  # Real diagonal crease turns the corner back (front face stays flat).
  crease_line=flip*u+v-1.07
  if species=='recallisk':
   # The actual grown side of the adult page is a broad diagonal
   # triangular fold, not a tiny dog ear. It turns into the green
   # reverse-facing keratin-like paper underside at the real crease.
   crease_line=flip*u+.75*v-.85
  corner=max(0,crease_line)*fold
  du=flip*(u-flip*.43*corner)
  x=w*du;y=h*(v-.39*corner)
  z=r*depth*math.copysign(abs(sv)**.32,sv)+17*corner+1.5*(u*u)-.6*v
  crease=clamp((.09-abs(crease_line))*12)*clamp(fold)
  dark=clamp(.8*corner+(.70 if sv<0 else 0)+.83*crease+.27*max(0,(abs(u)-.87)*6))
  if species=='jotlet':
   # The young note's approved reverse is pale yellow, with a single
   # diagonal dark adhesive underfold. Keep its actual front rectangle,
   # but articulate a sharply folded paper corner and curled lower rim
   # instead of two thick rounded slabs. The fold is a continuous
   # geometric crease, not a painted line or added detached accessory.
   is_face=name=='single folded rectangular front note face'
   is_support=name=='underfolded dark backing support'
   is_crest=name=='native crest dog-eared reminder fold'
   edge=clamp((abs(u)-.92)*14)
   reverse=sv<0
   if is_face:
    # Broad thin sheet; bend lower corners backward and turn the crease
    # into a narrow crisp shadow, preserving the original extremal edge
    # positions so the existing head/crest/feet remain aligned.
    local=clamp((z-(-2.50934))/18.52765)
    envelope=4*local*(1-local)
    lower=clamp((-v-.48)*2.4)
    z+=envelope*(1.7*lower*abs(u)**3-1.1*(1-lower)*math.sin(PI*u)**2)
    dark=max(clamp(corner*1.9),.76*crease,.22*edge)
    dark=max(dark,.12*clamp((v-.73)*3.5)*reverse)
   elif is_support:
    # Its visible reverse and narrower diagonal return are still paper,
    # not a solid dark backing-board. Curl inward into the main page.
    dark=max(.82*crease,clamp(corner*2.6),.34*edge,.15,.79*clamp((.13-abs(u-.35))*12))
   elif is_crest:
    # One sharp folded point over the page, contrasting inner and outer
    # faces so the recognizable dog ear reads from the rear as well.
    dark=max(.91*crease,clamp(2.3*corner),.22*edge, .46 if reverse else 0.)
   else:
    dark=max(.84*crease,clamp(corner*2.1),.20*edge,.27 if reverse else 0.)
   X,Y,Z=c[0]+x*ca-y*sa,c[1]+cp*(x*sa+y*ca)-z*sp,c[2]+sp*(x*sa+y*ca)+z*cp
   if is_support:
    # Preserve exact original rear extremum and full neutral envelope
    # while returning the interior plane toward the face.
    q=clamp((Z+13.13309)/17.03055)
    Z+=4*q*(1-q)*1.4*clamp((v+.3)*1.4)
    # A narrow diagonal folded backing strip, not a second rectangular
    # board over the original broadly pale reverse. The actual body
    # owner remains inside the same rear and foot-facing envelope.
    X=9.5+.37*X+.28*(Y-30)
   if name=='small loose paper hand':
    # The two hands are folded tabs with a shallow angular bend, not
    # little balls. Front/rear extremal tab tips are unchanged.
    hi=17.08305 if c[0]<0 else 19.84790
    q=clamp((Z-1.08793)/(hi-1.08793))
    Z+=4*q*(1-q)*1.8*clamp((abs(u)-.45)*1.7)*(-1 if reverse else 1)
   return(X,Y,Z),pigment(.05*(1-dark),.98*(1-dark),.95*dark)
  if species=='recallisk':
   # The promoted F087 redesign has pale ivory paper faces on BOTH
   # sides. Green is only the recessed crease, folded triangular
   # underside and narrow edge (the previous global 70% rear tint
   # rendered the entire guardian as a green mass).
   support=name in ('underfolded dark backing support','articulated accordion paper upper arm')
   edge=clamp((abs(u)-.86)*7)
   fold_shade=max(clamp(2.35*corner),.88*crease,.30*edge)
   backing_shade=(.20 if sv<0 else .58) if name=='underfolded dark backing support' else (.65 if support else 0.)
   dark=clamp(fold_shade+backing_shade)
   # A broad readable adhesive top strip and fine crease line,
   # part of each page, not an added office accessory or text.
   band=clamp((v-.58)*5)
   header_seam=clamp(1-19*abs(v-.59))*(1-dark)
   dark=max(dark,.30*header_seam)
   white=.22*band*(1-dark)
   X,Y,Z=c[0]+x*ca-y*sa,c[1]+cp*(x*sa+y*ca)-z*sp,c[2]+sp*(x*sa+y*ca)+z*cp
   if name=='single folded rectangular front note face':
    # The guardian mask is a folded, tapered page with a physical
    # angular cheek plane. Keep the original head/eye envelope.
    X*=1-.18*clamp((-v-.17)*1.7)*clamp((30-abs(X))/5)
    q=clamp((Z-2.49066)/(20.87098-2.49066))
    Z+=4*q*(1-q)*(2.0*abs(u)**2-1.1*clamp((-v-.34)*2))
    shade=clamp((abs(u)-.90)*12)*clamp((-v-.18)*3)
    dark=max(dark,.36*shade)
   elif name=='underfolded dark backing support':
    # At the top the paper spine actually returns into the central face,
    # not a detached board behind it. The lower/rear anchors stay put.
    upper=clamp((Y-32)/22)
    center=clamp((8-abs(X))/5)
    Z+=1.8*upper+4.5*upper*center**1.7
   elif name=='outer bent reminder hand page':
    # Each source hand is a broad folded wrapping page, not a rectangular
    # block. Curl its distal/lower lip back around the articulated tip.
    side=-1 if c[0]<0 else 1
    lower=clamp((47-Y)/13);outer=clamp((u*flip+.35)*1.7)
    Z+=5.6*lower*outer
   elif name=='movable curled lower hand tip':
    # A genuine narrow curled paper claw rooted in its own hand page.
    # Old left tip had zero contact and right only one triangle vertex.
    side=-1 if c[0]<0 else 1
    X-=side*2.1
    Z-=5.4
    Z+=2.1*clamp((v-.08)*2)*abs(u)**2
    dark=max(dark,.51*clamp((abs(u)-.68)*3)*clamp((v+.25)*2))
   elif name=='broad folded base note':
    # Broad low foot paper folds into the attached upturned toe,
    # not a floating rectangular base over a separate boot.
    side=-1 if c[0]<0 else 1
    lower=clamp((15-Y)/9)
    X+=side*6.0*lower
    Z+=4.2*lower
   elif name=='raised overlapping upper guardian note':
    # Visible long creases on both rear paper panels, with a broad
    # tapered upper corner and inward curl. Preserve the source
    # highest/rearmost silhouette rather than enlarging the creature.
    q=clamp((Z+21.55675)/(21.55675-5.64696))
    Z+=4*q*(1-q)*(3.8*abs(u)**2-1.2*clamp((v-.3)*2))
    X+=(-1 if c[0]<0 else 1)*1.5*clamp((v+.25)*1.2)*abs(u)**2
    dark=max(dark,.67*clamp((abs(u)-.78)*4)*clamp((v-.25)*2))
   white=.22*band*(1-dark)
   return(X,Y,Z),pigment(white,.985*(1-dark)*(1-white),.98*dark)
  return(c[0]+x*ca-y*sa,c[1]+cp*(x*sa+y*ca)-z*sp,c[2]+sp*(x*sa+y*ca)+z*cp),pigment(.04*(1-dark),.98*(1-dark),.95*dark)
 mesh_part(species,name,joint,24,28,sample,0)

for stage,species in enumerate(('jotlet','memofold','recallisk'),1):
 y=(39,44,53)[stage-1]
 # Rectangular actual note face, not a body slab. Young yellow note
 # has one unmarked folded face; the later paper golem gains layers.
 sheet(species,'single folded rectangular front note face','head',(0,y,5),26+2*(stage-1),25,0,1.0,2)
 sheet(species,'underfolded dark backing support','body',(0,y-12,-5),22,18,0,.45,6.5 if stage==3 else 2.8,-.3)
 sheet(species,'native crest dog-eared reminder fold','crest',(15,y+15,5),10,11,.23,1.0,1.5,.35)
 if stage==3:
  # The exact promoted adult is a seven-note organism: one central
  # face + two tiered rear pages + two wide curled gripping pages +
  # two broad base pages. Other parts below are small folded seams
  # and rigid headers of those SAME seven pages, never a conventional
  # humanoid limb or a clutter stack of additional loose notes.
  for s in (-1,1):
   arm='left' if s<0 else 'right';tip='left_tip' if s<0 else 'right_tip';foot='foot_left' if s<0 else 'foot_right'
   # Two broad folded base sheets, rather than thin conventional legs.
   sheet(species,'broad folded base note',foot,(s*14,19.5,4),14,18,s*.12,.56,2.1,-.78,flip=s)
   sheet(species,'flat upturned paper toe',foot,(s*19,(5.93943 if s<0 else 6),(11.98646 if s<0 else 12)),12,12,s*.1,.66,1.7,1.32)
   # Supporting accordion fold meets the face and underlying same
   # page. The large side page itself stays on the established arm.
   sheet(species,'articulated accordion paper upper arm',arm,(s*19,43,0),9,8,s*.42,.48,2.2,-.2)
   sheet(species,'outer bent reminder hand page',arm,((-33.56914 if s<0 else 39.65644),46,-2),21.7,20,-s*.29,.85,2,.15,flip=s)
   sheet(species,'movable curled lower hand tip',tip,(s*45,39,8),9,10,s*.75,.9,1.7,.75,flip=-s)
   # Two tall stepped rear notes, both broad and pale rather than
   # three indistinguishable dark leaf backs. Their actual folded
   # bases remain connected into the common body.
   sheet(species,'raised overlapping upper guardian note','body',(s*18,(69.31901 if s>0 else 63),-14.40163),20,23,s*.17,.72,1.8,-.23,flip=s)
 else:
  for s in (-1,1):
   arm='left' if s<0 else 'right';tip='left_tip' if s<0 else 'right_tip';foot='foot_left' if s<0 else 'foot_right'
   # Back-folded segmented paper leg with a folded boot/toe at ground.
   sheet(species,'angular folded paper leg',foot,(s*14,(y-12)*.5,1),6,(y-14)*.5,s*.17,.38,1.9,-.38)
   sheet(species,'flat upturned paper toe',foot,(s*19,6,12),12 if stage>1 else 10,12,s*.1,.66,1.7,1.32)
   if stage==1:
    sheet(species,'small loose paper hand',arm,(s*23,y-14,5),8,8,s*.65,.8,1.4,.43)
   else:
    sheet(species,'articulated accordion paper upper arm',arm,(s*23,y-9,0),12,10,s*.5,.6,2.2,-.2)
    sheet(species,'outer bent reminder hand page',arm,(s*31,y-7,-2),20,17,-s*.29,.85,2,.15)
    sheet(species,'movable curled lower hand tip',tip,(s*38,y-11,0),10,10,s*.35,.9,1.7,.42)
  if stage>1:
   sheet(species,'rear folded reminder sheet','body',(0,y+4,-10),24,23,-.2,.9,1.8,-.18)
scene['source']='Original Northstar living note creatures with individually folded closed paper sheets in approved yellow, pink and ivory/green native pigment palettes.'
(out/'paper-family.json').write_text(json.dumps(dict(schema=1,parts=parts),separators=(',',':'))+'\n',encoding='utf8')
bpy.ops.wm.save_as_mainfile(filepath=str((out/'paper-family.blend').resolve()),compress=True)
for s in ('jotlet','memofold','recallisk'):print(s,sum(len(p['positions'])for p in parts if p['species']==s))
