"""Original Northstar sentient harbor boiler species, editable Blender source."""
import bpy,bmesh,json,sys,math
from pathlib import Path
from mathutils import Vector
args=sys.argv[sys.argv.index('--')+1:];out=Path(args[0]);out.mkdir(parents=True,exist_ok=True)
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
scene=bpy.context.scene;parts=[];groups={}
WORDS={'tugget':[32767,6717,16775,0],'lakernaut':[32767,7807,15686,0]}
PAL={s:[tuple(round(((w>>(5*k))&31)*255/31)for k in range(3))for w in ws]for s,ws in WORDS.items()}
for s in PAL:groups[s]=bpy.data.collections.new('Northstar / '+s);scene.collection.children.link(groups[s])
def xyz(p):x,y,z=p;return(x/100,-z/100,y/100)
def native(p):return[round(p.x*100,5),round(p.z*100,5),round(-p.y*100,5)]
def mix(w,l,d):
 w,l,d=[max(0,x)for x in (w,l,d)];n=max(1,w+l+d);return(w/n,l/n,d/n,1)
def pigment(s,c):return tuple(sum((c[j] if j<3 else max(0,1-sum(c[:3])))*PAL[s][j][k]/255 for j in range(4))for k in range(3))
def mat(s):
 m=bpy.data.materials.get(s)
 if m:return m
 m=bpy.data.materials.new(s);m.use_nodes=True;n=m.node_tree.nodes.new('ShaderNodeVertexColor');n.layer_name='ApprovedPalette';b=m.node_tree.nodes.get('Principled BSDF');b.inputs['Roughness'].default_value=.67;m.node_tree.links.new(n.outputs['Color'],b.inputs['Base Color']);return m

def surface(s,name,joint,rows,cols,sample):
 v=[];c=[];f=[]
 for j in range(rows+1):
  N=1 if j in (0,rows) else cols
  for k in range(N):p,w=sample(j/rows,k*math.tau/cols);v.append(xyz(p));c.append(w)
 def ring(j,k):return 1+(j-1)*cols+k%cols
 for k in range(cols):
  f.append((0,ring(1,k),ring(1,k+1)))
  for j in range(1,rows-1):f.append((ring(j,k),ring(j+1,k),ring(j+1,k+1),ring(j,k+1)))
  f.append((ring(rows-1,k),len(v)-1,ring(rows-1,k+1)))
 me=bpy.data.meshes.new(name);me.from_pydata(v,[],f);me.update();bm=bmesh.new();bm.from_mesh(me);bmesh.ops.recalc_face_normals(bm,faces=list(bm.faces));bm.to_mesh(me);bm.free()
 a=me.color_attributes.new(name='NativePigmentWeights',type='FLOAT_COLOR',domain='POINT');p=me.color_attributes.new(name='ApprovedPalette',type='FLOAT_COLOR',domain='POINT')
 for i,w in enumerate(c):
  a.data[i].color=w;rgb=pigment(s,w);p.data[i].color=tuple(x/12.92 if x<=.04045 else ((x+.055)/1.055)**2.4 for x in rgb)+(1,)
 ob=bpy.data.objects.new(name,me);groups[s].objects.link(ob);me.materials.append(mat(s));ob['native_joint']=joint;ob['native_species']=s;ob['native_part']=name;ob['source']='Original packed 2603 Tugget/Lakernaut front/rear'
 for poly in me.polygons:poly.use_smooth=True
 bpy.context.view_layer.update();g=bpy.context.evaluated_depsgraph_get();ev=ob.evaluated_get(g);m=ev.to_mesh(preserve_all_data_layers=True,depsgraph=g);m.calc_loop_triangles();a=m.color_attributes['NativePigmentWeights']
 parts.append(dict(species=s,name=name,joint=joint,positions=[native(v.co)for v in m.vertices],normals=[[round(v.normal.x,6),round(v.normal.z,6),round(-v.normal.y,6)]for v in m.vertices],pigments=[[round(max(0,min(1,a.data[i].color[k])),6)for k in range(3)]for i in range(len(m.vertices))],indices=[i for t in m.loop_triangles for i in t.vertices]));ev.to_mesh_clear()

def interp(rows,t):
 u=t*(len(rows)-1);j=min(len(rows)-2,int(u));f=u-j;return[x+(v-x)*f for x,v in zip(rows[j],rows[j+1])]
def bezier(ps,t):p,q,r,s=ps;u=1-t;return u*u*u*p+3*u*u*t*q+3*u*t*t*r+t*t*t*s


def pw(x,e):return math.copysign(abs(x)**e,x)
def shell(s,name,joint,rows,coat,rows_n=28,cols=28,power=.72):
 # Closed, radiused stamped shell with controlled cross section.
 def sample(t,a):
  x,y,z,wx,wz=interp(rows,t);u,f=pw(math.cos(a),power),pw(math.sin(a),power)
  return (x+wx*u,y,z+wz*f),coat(t,u,f)
 surface(s,name,joint,rows_n,cols,sample)
def dark(t,u,f):return mix(0,.04,.96)
def gold(t,u,f):return mix(.04*max(0,f),.94,.02)
def trunk(s,adult):
 w=38 if adult else 24
 rows=[(0,12,0,0,0),(0,17,-2,w*.66,20),(0,29,-1,w,29),(0,44,0,w*.96,31),(0,55,0,w*.84,24),(0,63 if adult else 56,-2,w*.55,17),(0,66 if adult else 58,0,0,0)]
 def coat(t,u,f):
  # Broad orange waterline/boiler collar carved into the blue steel belly.
  stripe_t=t+.10*u*max(0,-f)+.06*(-f) if adult else t
  strip=max(0,min(1,(.11-abs(stripe_t-.65))*15));underside=.38*max(0,min(1,(.20-t)*7));light=max(strip,underside)
  return mix(0,light,1-light)
 shell(s,'radiused steel boiler hull','body',rows,coat,36,36,.64)
 # The authentic black-lined orange firebox lies in front of the body.
 def grill(t,a):
  u,f=pw(math.cos(a),.45),pw(math.sin(a),.48);h=math.sin(math.pi*t)**.36
  x=(26 if adult else 18)*h*u;y=22+28*t;# The rear furnace casting seats deep into the steel boiler, rather
  # than hovering one source unit ahead of the hull on the adult.
  # Keep the visible front silhouette and original vents unchanged.
  z=(39 if adult else 31)+h*(7 if f>=0 else (16 if adult else 10))*f
  # Recessed vent slots alternate with the five actual grille bars.
  front=max(0,f);slots=max(0,1-abs(math.sin((u*2.5+.5)*math.pi))*4);inset=max(0,min(1,(.78-abs(u))*10))*max(0,min(1,(.37-abs(t-.5))*10))*front
  z-=inset*slots*2
  ink=inset*slots
  return (x,y,z),mix(.05*(1-ink),(1-ink)*.95,0)
 surface(s,'radiused orange furnace grille with recessed dark vents','body',34,44,grill)
 # A visibly deep black cast-metal grille insert with five separate raised
 # gold bars, which reads from actual normal and rear quarter cameras.
 base=39 if adult else 31;span=26 if adult else 18
 def slotbed(t,a):
  r=math.sin(math.pi*t)**.32;u,f=pw(math.cos(a),.38),pw(math.sin(a),.65);return(span*.79*r*u,25+22*t,base+5+3.3*r*f),mix(0,0,0)
 surface(s,'inset black cast-metal firebox slotbed','body',20,26,slotbed)
 for i in range(-2,3):
  x=i*span*.26
  def rib(t,a):
   # Outer bars are shorter on the radiused slotbed. Their ends turn
   # back into the casting so the ribs are seated metal, not floating rods.
   r=max(0,math.sin(math.pi*t));h=r**.4;inset=abs(i)*1.5
   y=26+inset+(20-2*inset)*t;z=base+5.2+3.3*r**.5
   return(x+2.1*h*math.cos(a),y,z+2.3*h*math.sin(a)),mix(.04,.96,0)
  surface(s,'raised golden firebox grille rib '+str(i),'body',12,14,rib)
def head(s,adult):
 c=68 if adult else 59;w=30 if adult else 22
 rows=[(0,c-17,5,0,0),(0,c-14,7,w*.70,15),(0,c-4,8,w,20),(0,c+7,7,w*.96,21),(0,c+15,4,w*.72,18),(0,c+19,1,0,0)]
 def coat(t,u,f):
  nose=max(0,min(1,(.16-abs(t-.40))*10))*max(0,min(1,(f-.28)*4));rear=max(0,min(1,(.11-abs(t-.27))*13))*max(0,min(1,(-f-.1)*3))
  light=max(nose,rear);return mix(.05*max(0,f),light*(.95),max(0,.95-light*.95))
 shell(s,'shaped domed wheelhouse head','head',rows,coat,34,36,.79)
 # The thick orange mustache-shaped rim is a native source feature.
 for side in (-1,1):
  def sample(t,a):
   p=(side*(6+20*t),c-5+5*t*t,34-6*t*t);rad=max(0,math.sin(math.pi*t))**.42;return (p[0],p[1]+5.5*rad*math.cos(a),p[2]+4*rad*math.sin(a)),gold(t,0,0)
  surface(s,'swept orange facial rim '+str(side),'head',20,24,sample)
def arm(s,adult,side):
 w=38 if adult else 24;arm='arm_left' if side<0 else 'arm_right';tip='tip_left' if side<0 else 'tip_right'
 # Rounded shoulder casing with orange rim around its broad steel bearing.
 rows=[(side*(w-5),29,0,0,0),(side*w,33,0,11,13),(side*w,43,0,15,16),(side*w,52,0,12,13),(side*w,57,0,0,0)]
 def paint(t,u,f):
  trim=max(0,min(1,(abs(u)-.68)*4))*max(0,min(1,(.44-abs(t-.5))*6));return mix(0,trim*.80,1-trim*.8)
 shell(s,'armored circular bearing shoulder '+str(side),arm,rows,paint,24,28,.84)
 x=side*(w+6);h=20 if adult else 11
 if adult:
  # The final approved middle-stage source has actual broad, open
  # ore-hold limbs, not armored boxing gloves or rocket nozzles. The
  # orange rim is a real curved lip over a recessed dark cargo cavity.
  C=Vector((side*(w+4),34,17));N=Vector((side*.68,.66,.36)).normalized()
  U=Vector((0,1,0)).cross(N).normalized();V=N.cross(U).normalized()
  profile=[(-15,0),(-12,8),(-6,15),(2,18),(9,19),(11,19),
           (11,15.4),(7,14.8),(2,12),(-4,8),(-8,0)]
  def hold(t,a):
   d,r=interp(profile,t);u,f=pw(math.cos(a),.76),pw(math.sin(a),.72)
   P=C+N*d+U*(r*u)+V*(.84*r*f)
   rim=max(0,min(1,(.18-abs(t-.49))*12))
   if t>.64:
    # Deep, dark-blue chamber preserves the black contact gaps between
    # loaded ore rocks and the orange mouth.
    col=mix(.015*rim,.18*rim,.64+.28*(1-rim))
   else:
    goldband=max(rim,.22*max(0,math.sin(a)))
    col=mix(.025*rim,.98*goldband,.96*(1-goldband))
   return tuple(P),col
  surface(s,'open orange-rimmed ore hold cup '+str(side),tip,32,28,hold)
  # Three separately sculpted dark slate ore clasts in each real cup.
  # Their roots sit in its interior under the rim; distinct facet edges
  # make the original load readable even from the rear-quarter camera.
  for i,(u0,v0,d0,rx,ry,rz) in enumerate([(-6,-3,3.4,5.6,5.4,4.7),(5,-3,4.0,5.8,5.6,4.9),(0,6,3.7,6.1,5.2,5.0)]):
   center=C+U*u0+V*v0+N*d0
   def ore(t,a):
    y=math.sin(math.pi*(t-.5));r=max(0,math.cos(math.pi*(t-.5)))**.64
    u,f=pw(math.cos(a),.44),pw(math.sin(a),.54)
    facet=1-.12*(.5+.5*math.cos(5*a+1.4*i+3*y))**4
    P=center+U*(rx*r*u*facet)+V*(ry*r*f*facet)+N*(rz*pw(y,.76))
    bright=max(0,min(1,(y-.20)*2.4))*(.25+.35*max(0,f))
    return tuple(P),mix(.09*bright,.05*bright,.96-.2*bright)
   surface(s,'separate dark cargo ore clast '+str(side)+' '+str(i),tip,14,16,ore)
 else:
  # Juvenile retains its exact genuine compact lifting fist.
  rows=[(x,18,11,0,0),(x,22,11,h*.74,12),(x,30,11,h,16),(x,39,11,h,15),(x,46,11,h*.55,11),(x,48,11,0,0)]
  def glove(t,u,f):
   goldband=.85
   return mix(.04*max(0,f),goldband,.96-goldband)
  shell(s,'segmented marine gauntlet '+str(side),tip,rows,glove,30,28,.58)
def foot(s,adult,side):
 joint='foot_left' if side<0 else 'foot_right'
 rows=[(side*18,5,6,0,0),(side*18,11,6,10,11),(side*15,23,3,11,10),(side*13,37,0,9,9),(side*12,48,0,4,4),(side*12,50,0,0,0)]
 shell(s,'tapered steel walking strut '+str(side),joint,rows,dark,20,24)
 rows=[(side*18,0,8,0,0),(side*18,1,9,13,17),(side*18,4,11,17,19),(side*18,10,10,17,18),(side*18,15,5,11,12),(side*18,18,4,0,0)]
 def sole(t,u,f):
  orange=max(0,min(1,(t-.20)*5));fine=max(0,min(1,(abs(u)-.84)*6))*max(0,f);return mix(0,max(orange,fine),1-max(orange,fine))
 shell(s,'broad orange steel boot '+str(side),joint,rows,sole,20,28,.44)
def stack(s,adult,side):
 c=68 if adult else 59;x=0;joint='crest'
 rows=[(x,c+3,-6,0,0),(x,c+6,-6,7,7),(x,c+18,-8,8,8),(x,c+27,-10,11,11),(x,c+31,-10,11,11),(x,c+34,-10,0,0)]
 def coat(t,u,f):
  black=max(0,min(1,(t-.72)*8));rim=max(0,min(1,(.08-abs(t-.66))*20));return mix(0,(1-black)*(.80+.20*rim),.20*(1-black))
 shell(s,'rolled rim exhaust stack '+str(side),joint,rows,coat,22,28,.83)
 # Source has a white comma of steam growing from the chimney. Real plume
 # with billowing continuous volume retains the original crest animation.
 def smoke(t,a):
  if adult:
   # One continuous sideways comma of white steam is visible from both
   # front and rear quarter views as in the selected r18 artwork. The
   # plume is real swept volume, not two identical detached particles.
   ps=list(map(Vector,[(0,c+29,-10),(1,c+42,-10),(18,c+51,-13),(31,c+48,-12)]))
   P=bezier(ps,t)
   T=(bezier(ps,min(1,t+.005))-bezier(ps,max(0,t-.005))).normalized()
   U=T.cross(Vector((0,0,1))).normalized();V=T.cross(U).normalized()
   r=max(0,math.sin(math.pi*t))**.44
   P+=U*((4.8+4.3*t)*r*math.cos(a))+V*((4.3+2.0*t)*r*math.sin(a))
   return tuple(P),mix(.98-.10*t,0,.10*t)
  blow=22;y=c+30+24*t;z=-10-25*t*t;r=max(0,math.sin(math.pi*t))**.44*(9+1.9*math.sin(t*math.pi*5));return(x+blow*t*t+r*math.cos(a),y+r*.21*math.sin(t*9),z+r*math.sin(a)),mix(1-.22*t,0,.22*t)
 surface(s,'sculpted living exhaust steam plume '+str(side),joint,28,28,smoke)
for s,adult in [('tugget',False),('lakernaut',True)]:
 trunk(s,adult);head(s,adult)
 for side in (-1,1):arm(s,adult,side);foot(s,adult,side)
 stack(s,adult,-1)

scene['source']='Original Tugget and Lakernaut living harbor boiler automata';scene['native_rebuild']='tools/build-northstar-tug.py'
(out/'tug-family.json').write_text(json.dumps(dict(schema=1,parts=parts),separators=(',',':'))+'\n',encoding='utf8');bpy.ops.wm.save_as_mainfile(filepath=str((out/'tug-family.blend').resolve()),compress=True)
print('Native geometry',len(parts),sum(len(p['positions'])for p in parts),sum(len(p['indices'])//3 for p in parts))
if len(args)>1:
 preview=Path(args[1]);preview.mkdir(parents=True,exist_ok=True);scene.render.engine='CYCLES';scene.cycles.device='CPU';scene.cycles.samples=12;scene.render.threads_mode='FIXED';scene.render.threads=2;scene.render.resolution_x=640;scene.render.resolution_y=440;scene.render.resolution_percentage=100;scene.world.color=(.14,.14,.14);scene.view_settings.view_transform='Standard'
 def point_at(o,p):o.rotation_euler=(Vector(p)-o.location).to_track_quat('-Z','Y').to_euler()
 bpy.ops.object.camera_add(location=(2,-3,1.1));cam=bpy.context.object;scene.camera=cam;cam.data.type='ORTHO';cam.data.ortho_scale=2.05
 for pos,power,size in [((1.4,-2,3),165,2.5),((-1.7,-.3,1.5),95,2),((0,2.5,2.2),160,2)]:
  bpy.ops.object.light_add(type='AREA',location=pos);o=bpy.context.object;o.data.energy=power;o.data.shape='DISK';o.data.size=size;point_at(o,(0,0,.52))
 for species,col in groups.items():
  for key,c in groups.items():c.hide_render=key!=species
  for side,pos in [('front',(2.1,-3.2,1.35)),('rear',(2.1,3.2,1.35))]:
   cam.location=pos;point_at(cam,(0,0,.62));scene.render.filepath=str(preview/(species+'-'+side+'-authored.png'));bpy.ops.render.render(write_still=True)