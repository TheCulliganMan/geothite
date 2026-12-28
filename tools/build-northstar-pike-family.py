"""Original editable northern pike family, measured from the 949b71be artwork.
Native +Y up/+Z face; Blender +Z up/-Y face. Export original four-ink coverage
and native joint names, with the adult pressure carapace authored separately.
blender -b --threads 2 --python tools/build-northstar-pike-family.py -- OUTPUT [PREVIEW_DIR]
"""
import bpy,bmesh,json,sys,math,os
from pathlib import Path
from mathutils import Vector
args=sys.argv[sys.argv.index('--')+1:];out=Path(args[0]);out.mkdir(parents=True,exist_ok=True)
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
scene=bpy.context.scene;parts=[];groups={}
WORDS={'pikeling':[32767,8112,9634,0],'pikeman':[32767,3839,15713,0],'musketunge':[32767,26356,8521,0]}
PALETTES={s:[tuple(round(((w>>(5*k))&31)*255/31)for k in range(3))for w in ws]for s,ws in WORDS.items()}
for species in PALETTES:
 col=bpy.data.collections.new('Northstar / '+species);scene.collection.children.link(col);groups[species]=col

def xyz(p):x,y,z=p;return(x/100,-z/100,y/100)
def native(p):return[round(p.x*100,5),round(p.z*100,5),round(-p.y*100,5)]
def mix(w,l,d):
 s=max(1,w+l+d);return(w/s,l/s,d/s,1)
def pcolor(s,w):
 colors=PALETTES[s];return tuple(sum((w[j] if j<3 else max(0,1-sum(w[:3])))*colors[j][k]/255 for j in range(4))for k in range(3))
def material(species):
 m=bpy.data.materials.get(species)
 if m:return m
 m=bpy.data.materials.new(species);m.use_nodes=True;b=m.node_tree.nodes.get('Principled BSDF');b.inputs['Roughness'].default_value=.65 if species=='pikeling' else .50
 a=m.node_tree.nodes.new('ShaderNodeVertexColor');a.layer_name='PreviewApprovedPalette';m.node_tree.links.new(a.outputs['Color'],b.inputs['Base Color']);return m

def mesh(species,name,joint,verts,faces,pigments,sub=1,export=True):
 me=bpy.data.meshes.new(name);me.from_pydata([xyz(p)for p in verts],[],faces);me.update();bm=bmesh.new();bm.from_mesh(me);bmesh.ops.recalc_face_normals(bm,faces=list(bm.faces));bm.to_mesh(me);bm.free()
 a=me.color_attributes.new(name='NativePigmentWeights',type='FLOAT_COLOR',domain='POINT');pv=me.color_attributes.new(name='PreviewApprovedPalette',type='FLOAT_COLOR',domain='POINT')
 for i,c in enumerate(pigments):
  a.data[i].color=c; rgb=pcolor(species,c)
  pv.data[i].color=tuple(v/12.92 if v<=.04045 else ((v+.055)/1.055)**2.4 for v in rgb)+(1,)
 for p in me.polygons:p.use_smooth=True
 ob=bpy.data.objects.new(name,me);groups[species].objects.link(ob);me.materials.append(material(species));ob['native_joint']=joint;ob['native_species']=species;ob['native_part']=name
 ob['source']='Original pike-family silhouette matched to native 949b71be art'
 if sub:
  mod=ob.modifiers.new('Smooth shaped pike control rings','SUBSURF');mod.levels=sub;mod.render_levels=sub
 if not export:return
 bpy.context.view_layer.update();g=bpy.context.evaluated_depsgraph_get();ev=ob.evaluated_get(g);m=ev.to_mesh(preserve_all_data_layers=True,depsgraph=g);m.calc_loop_triangles();a=m.color_attributes['NativePigmentWeights']
 parts.append(dict(species=species,name=name,joint=joint,positions=[native(v.co)for v in m.vertices],normals=[[round(v.normal.x,6),round(v.normal.z,6),round(-v.normal.y,6)]for v in m.vertices],pigments=[[round(max(0,min(1,a.data[i].color[k])),6)for k in range(3)]for i in range(len(m.vertices))],indices=[i for t in m.loop_triangles for i in t.vertices]));ev.to_mesh_clear()

def paint(species,t,a,head=False,jaw=False):
 up=math.cos(a);side=math.sin(a)
 if jaw:return mix(.85 if up<.35 else .22,.38 if up>0 else .06,.50 if up>.55 else .05)
 # Color field follows actual lateral line: dark dorsal back, saturated
 # light flank, continuous pale ventral strip. Irregular crosses/short flecks
 # on upper flank match field art without generic fish scales.
 lower=max(0,min(1,(-up-.45)*3));stripe=max(0,min(1,(-up+.26)*3))*(1-lower)
 spots=max(0,math.cos(t*math.tau*5 + up*3.1))**2 * max(0,1-abs(up-.38)*2.7)
 if species=='musketunge':
  if head:
   # Current actual packed source has dark olive crown, pale
   # silver cheek and white lower jaw, no generic grey wash.
   crown=max(0,min(1,(up-.10)*7.0))
   lower=max(0,min(1,(-up-.29)*5.3))
   crest=.22*max(0,1-abs(up-.66)*7)*max(0,math.sin(t*math.pi))**2
   light=max(0,1-crown-lower-crest)
   fissure=.18*max(0,1-abs(up-.30)*8)*max(0,math.sin(t*math.tau*1.2))
   return mix(min(1,lower+crest),light*(1-fissure),.60*crown*(1-crest)*(1-fissure))
  # Broad light silver oblique zigzag flanks split dark olive
  # top and white ventral plane. Retain distinct pike silhouette.
  lower=max(0,min(1,(-up-.36)*5.2))
  crown=max(0,min(1,(up-.36)*5.0))
  bands=max(0,min(1,(math.cos(t*math.tau*3.0+up*3.8)-.05)*5.0))
  light=(.06+.94*bands)*(1-lower)*(1-crown)
  return mix(lower,light,(1-lower-light)*.65)
 if head:spots*=.15;stripe=max(stripe,.78*(1-max(0,up)))
 light=max(stripe,.98*spots);dark=max(0,1-lower-light)
 return mix(lower,light,dark)

def loft(species,name,joint,rows,N,head=False,jaw=False):
 # Explicit narrow tail, muscular shoulder, flattened snout. Not an ellipse
 # stretched in one axis. Close each finite, non-degenerate anatomical cage.
 # Two in-between control rings carry the actual color marks; the single
 # subdivision pass follows the authored contour instead of smearing dots.
 rows=[tuple(a[k]+(b[k]-a[k])*j/3 for k in range(5)) for a,b in zip(rows,rows[1:]) for j in range(3)]+[rows[-1]]
 v=[];f=[];c=[]
 for j,(z,x,y,w,h) in enumerate(rows):
  for k in range(N):
   a=k*math.tau/N;u=math.sin(a);up=math.cos(a)
   # A broad flattened adult pressure muzzle preserves its physical
   # length, with sharper side planes instead of a tapering round beak.
   exp_side=.70 if head and species=='musketunge' else (.9 if head else .97)
   exp_up=.54 if head and species=='musketunge' else (.72 if head else .96)
   v.append((x+w*math.copysign(abs(u)**exp_side,u),y+h*math.copysign(abs(up)**exp_up,up),z))
   c.append(paint(species,j/(len(rows)-1),a,head,jaw))
 for j in range(len(rows)-1):
  for k in range(N):a=j*N+k;b=j*N+(k+1)%N;f.append((a,b,b+N,a+N))
 f.extend([tuple(range(N-1,-1,-1)),tuple(range((len(rows)-1)*N,len(rows)*N))]);mesh(species,name,joint,v,f,c,1)

def fin(species,name,joint,outline,root,normal):
 # A real cupped fin with a broad triangular outer silhouette. Close to the
 # body its wide proximal base is buried, not a narrow floating oval.
 nn=Vector(normal).normalized();root=Vector(root);p=[Vector(x)for x in outline];ctr=sum(p,Vector())/len(p);N=len(p);v=[];c=[];f=[]
 # Anchor both cap centers close to the interior of the living attachment,
 # but keep two close edge rings around the broad membrane outline.
 for shrink,depth in [(.19,-.8),(.80,-1.8),(.97,-.75),(1,0),(.97,.75),(.80,1.8),(.19,.8)]:
  for k,q in enumerate(p):
   pos=ctr+(q-ctr)*shrink+nn*(depth*(1+.21*math.cos(k*math.pi)))
   if species=='musketunge':
    if shrink>.96:col=mix(0,.08,.67)
    elif k%3==0:col=mix(.14,.80,.04)
    else:col=mix(0,.16,.73)
   elif shrink>.96:col=mix(0,.10,.90)
   elif k%3==0:col=mix(0,.95,.05)
   else:col=mix(0,.50,.50)
   v.append(tuple(pos));c.append(col)
 for j in range(6):
  for k in range(N):a=j*N+k;b=j*N+(k+1)%N;f.append((a,b,b+N,a+N))
 f.extend([tuple(range(N-1,-1,-1)),tuple(range(6*N,7*N))]);mesh(species,name,joint,v,f,c,0)

# Profile plan: center z, offset x, waterline y, body half width, half height.
# All three retain the same normalized native height and Dex-driven size.
for s,i in [('pikeling',1),('pikeman',2),('musketunge',3)]:
 adult=i==3;w=[0,18,24,28][i];h=[0,17,20,23][i];mid=43
 # long pike fusiform trunk, tapered caudal peduncle with natural curvature.
 trunk=[(-65,2,mid,5,6),(-52,0,mid,w*.48,h*.5),(-36,0,mid,w*.83,h*.79),(-16,0,mid,w,h),(4,0,mid+1,w*.98,h*.92),(25,0,mid,w*.88,h*.86),(43,0,mid,w*.65,h*.67),(50,0,mid,8,9)]
 if adult:trunk=[(-65,2,43,5,6),(-52,0,43,13.5,13),(-36,0,44,21,19),(-16,0,46,26,23),(4,0,47,29,24),(25,0,47,28,25),(43,0,46,23,21),(54,0,44,12,11)]
 loft(s,'long lateral line trunk','body',trunk,28)
 # Lens-shaped gill shoulder then long, distinctly flattened spear muzzle.
 # Adult's pressure chambers remain independent and overlap the trunk.
 tip=[0,83,96,108][i];hw=[0,17,22,24][i]
 skull=[(23,0,44,hw*.90,h*.86),(36,0,46,hw*.98,h*.91),(42,0,48,hw,18),(55,0,47,hw*.83,13),(tip-18,0,43,hw*.64,7),(tip-7,0,40,hw*.50,5),(tip,0,39,hw*.38,3)]
 jaw=[(44,0,33,hw*.56,5),(56,0,32,hw*.75,5),(tip-14,0,31,hw*.56,4),(tip-5,0,31,hw*.45,3),(tip+1,0,31,hw*.30,2)]
 if adult:
  # Broad muscular muzzle, nose retains original longitudinal length.
  # A high dark crown houses the forward side-facing eye, with the
  # short, broad pressure mouth underneath instead of a pointed spear.
  skull=[(28,0,46,22,20),(47,0,49,24,22),(63,0,52,25,22),(76,0,51,25,18),(91,0,48,23,13),(103,0,47,21,10),(108,0,46,19,8)]
  jaw=[(47,0,35,13.5,7),(60,0,32,20,7.5),(79,0,28.8,22,6.5),(97,0,27.5,21,5.5),(106,0,27.8,19,4.8),(109,0,27.8,16,4)]
 loft(s,'sloped muzzle skull','head',skull,24,True)
 loft(s,'long mobile ventral jaw','jaw',jaw,20,True,True)
 # Tail root inside fusiform trunk. Both distal lobe membranes share tip joint;
 # authored swept caudal position matches native tail_pivots.
 loft(s,'swept caudal peduncle','tail',[(-46,0,43,w*.59,h*.63),(-63,3,44,w*.40,h*.38),(-75,9,46,w*.27,h*.26),(-87,15,48,w*.20,h*.23),(-93,18,49,4,5)],20)
 for side,label in [(-1,'lower'),(1,'upper')]:
  root=(17,49,-89); span=[0,21,27,29][i]
  outline=[(15,49,-86),(18,49+side*span*.36,-94),(24,49+side*span,-118),(27,49+side*span*.89,-123),(24,49+side*span*.30,-113),(20,49,-105)]
  fin(s,label+' forked tail lobe','tail_tip',outline,root,(1,0,.18))
 # Far-rear dorsal and anal fin, not forward shark crest. Separate fins are
 # swept backwards and colored by each stage's source art.
 fin(s,'posterior rayed dorsal','body',[(0,48,-31),(0,61,-41),(1,82 if adult else 74,-56),(2,74 if adult else 66,-69),(2,44,-76)],(0,43,-44),(1,0,.03))
 fin(s,'small swept anal fin','body',[(0,40,-35),(0,20,-48),(1,9 if i==2 else 14,-67),(2,16,-75),(1,42,-70)],(0,39,-48),(1,0,.04))
 for side,joint in [(-1,'foot_left'),(1,'foot_right')]:
  # Adult uses its separately authored pressure carapace bracing fins.
  if not adult:
   root=(side*(w-7),37,12)
   fin(s,'paired pectoral paddle '+str(side),joint,[root,(side*(w+5),23,8),(side*(w+18),10,-10),(side*(w+14),12,-24),(side*(w-7),36,-15)],root,(0,.8,.45))
  fin(s,'posterior pelvic ray '+str(side),'body',[(side*6,38,-19),(side*16,21,-26),(side*23,14,-42),(side*15,19,-47),(side*6,38,-35)],(side*8,31,-27),(0,.8,.5))
 if i==2:
  # Distinct Pikeman armor is a shaped cheek/gill plate, not an invented lance
  # prop; exact navy/gold ink, without copying adult ribbed pressure chambers.
  for side in (-1,1):
   root=(side*19,43,35)
   fin(s,'Pikeman swept cheek shield '+str(side),'head',[(side*19,56,47),(side*26,55,37),(side*30,47,22),(side*26,32,20),(side*19,32,38)],root,(side,0,0))

# Adult side-facing eye lens geometry, authored in real Blender and
# exported on the existing native eye tracks. Flattened raised rim with
# a pale angular sclera and dark pupil facing each lateral quarter.
def adult_eye(side):
 def lens(label,joint,ctr,radii,style):
  x,y,z=ctr;dx,dy,dz=radii;N=20;rows=12;verts=[];colors=[];faces=[]
  for j in range(rows+1):
   t=j/rows;ang=math.pi*t;r=math.sin(ang);ax=math.cos(ang)
   for i in range(1 if j in (0,rows) else N):
    a=math.tau*i/N;u=math.sin(a)*r;v=math.cos(a)*r
    # Tilt forward by 0.18z to keep both side and oblique gaze readable.
    if style in ('sclera','pupil') and v>0:v=min(v,.62-.37*u)
    verts.append((side*(x+dx*ax+.18*dz*u),y+dy*v-.21*dz*u,z+dz*u))
    if style=='sclera':
     inner=max(0,min(1,(ax-.33)*5.8));top=max(0,min(1,(v-.65)*3.0))
     col=mix(inner*(1-top),.09*inner,0.12*top)
    elif style=='pupil':col=mix(0,0,0)
    elif style=='brow':col=mix(0,.06,.88)
    else:col=mix(1,0,0)
    colors.append(col)
  def ring(j,i):return 1+(j-1)*N+i%N
  for i in range(N):
   faces.append((0,ring(1,i),ring(1,i+1)))
   for j in range(1,rows-1):faces.append((ring(j,i),ring(j+1,i),ring(j+1,i+1),ring(j,i+1)))
   faces.append((ring(rows-1,i),len(verts)-1,ring(rows-1,i+1)))
  mesh('musketunge',label+' '+str(side),joint,verts,faces,colors,0)
 lens('pressure eye sclera','lid_0',(22.8,58,77),(3.5,9.5,11.2),'sclera')
 lens('pressure eye pupil','focus_0',(25.7,58.0,80),(1.5,6.0,4.9),'pupil')
 lens('pressure eye glint','focus_0',(26.9,60.4,82),(0.45,1.3,1.05),'glint')
 lens('pressure crown brow','brow_left' if side<0 else 'brow_right',(23.2,63.4,76),(2.6,2.2,11.5),'brow')
for side in (-1,1): adult_eye(side)
# Broad open pressure inlet (rear cap -> outside lip -> interior rear
# cap). Its dark concave mouth, pale lower rim and articulated jaw can
# be examined directly in the Blender preview, not hidden in Rust.
N=32; mouth_rings=[(72,0,0,35),(82,10,3.8,35),(96,18.5,5.1,35),(103.5,20,6.8,35),(106.5,19.5,6.1,35),(105.0,16.0,4.6,35),(93,13.5,3.2,35),(74,0,0,35)]
v=[];col=[];faces=[]
for j,(z,w,h,y) in enumerate(mouth_rings):
 for i in range(1 if j in (0,len(mouth_rings)-1) else N):
  a=math.tau*i/N;u=math.sin(a);f=math.cos(a)
  v.append((w*u,y+h*f,z))
  if j>=5:color=mix(0,0,.05)
  elif j==4:color=mix(.55*max(0,-f),.25*max(0,f),.21+.21*max(0,f))
  elif j==3:color=mix(.48*max(0,-f),.30,.21)
  else:color=mix(0,.45,.52)
  col.append(color)
def ring(j,i):return 1+(j-1)*N+i%N
for i in range(N):
 faces.append((0,ring(1,i),ring(1,i+1)))
 for j in range(1,len(mouth_rings)-2):faces.append((ring(j,i),ring(j+1,i),ring(j+1,i+1),ring(j,i+1)))
 faces.append((ring(len(mouth_rings)-2,i),len(v)-1,ring(len(mouth_rings)-2,i+1)))
mesh('musketunge','pressure mouth','head',v,faces,col,0)


# Include adult redesigned pressure plates in editable preview
# collection as separately labeled imported source geometry, NOT in new export.
# Native loader continues to install the original committed geometry itself.
old=json.loads((out/'musketunge-carapace.json').read_text())['parts']
for j,p in enumerate(old):
 mesh('musketunge','Native pressure carapace / '+p['name']+' '+str(j),p['joint'],p['positions'],[tuple(p['indices'][i:i+3])for i in range(0,len(p['indices']),3)],[tuple(c)+(1,)for c in p['pigments']],0,False)
scene['native_rebuild']='tools/build-northstar-pike-family.py';scene['source']='Original 949b71be pike line silhouettes, adult pressure-gill and broad muzzle revision'
(out/'pike-family.json').write_text(json.dumps(dict(schema=1,parts=parts),separators=(',',':'))+'\n',encoding='utf8')
bpy.ops.wm.save_as_mainfile(filepath=str((out/'pike-family.blend').resolve()),compress=True)
print('Native authored parts',len(parts),'vertices',sum(len(p['positions'])for p in parts),'triangles',sum(len(p['indices'])//3 for p in parts))
if len(args)>1:
 preview=Path(args[1]).resolve();preview.mkdir(parents=True,exist_ok=True);scene.render.engine='CYCLES';scene.cycles.device='CPU';scene.cycles.samples=12;scene.render.threads_mode='FIXED';scene.render.threads=2;scene.render.resolution_x=640;scene.render.resolution_y=400;scene.render.resolution_percentage=100;scene.world.color=(.13,.13,.13);scene.view_settings.view_transform='Standard'
 def point_at(o,p):o.rotation_euler=(Vector(p)-o.location).to_track_quat('-Z','Y').to_euler()
 bpy.ops.object.camera_add(location=(3,-2,1.3));cam=bpy.context.object;scene.camera=cam;cam.data.type='ORTHO';cam.data.ortho_scale=2.7
 for pos,power,size in [((1.7,-2.1,3),170,2.5),((-2,-.4,1.6),100,2),((0,2.5,2.4),170,2)]:
  bpy.ops.object.light_add(type='AREA',location=pos);o=bpy.context.object;o.data.energy=power;o.data.shape='DISK';o.data.size=size;point_at(o,(0,0,.43))
 for species,col in groups.items():
  if os.environ.get('NORTHSTAR_PIKE_ADULT_ONLY')=='1' and species!='musketunge':continue
  for key,c in groups.items():c.hide_render=key!=species
  for side,pos in [('front',(3,-2,1.25)),('rear',(3,2,1.40))]:
   cam.location=pos;point_at(cam,(0,.08,.43));scene.render.filepath=str(preview/(species+'-'+side+'-authored.png'));bpy.ops.render.render(write_still=True)
