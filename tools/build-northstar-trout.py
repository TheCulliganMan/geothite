"""Original native Minnesota trout family from the approved 2603 artwork.
Distinct deep curved bodies and raised caudal fighting pose, natural opercula,
true dorsal/adipose/pectoral fins and stage-specific authentic pigment paths.
Blender -- OUT [PREVIEW]. Native existing rig and exact colors preserved.
"""
import bpy,bmesh,json,sys,math
from pathlib import Path
from mathutils import Vector
args=sys.argv[sys.argv.index('--')+1:];out=Path(args[0]);out.mkdir(parents=True,exist_ok=True)
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
scene=bpy.context.scene;parts=[];groups={}
WORDS={'rillbow':[32767,26455,15782,0],'torrout':[32767,18235,9607,0]}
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
 ob=bpy.data.objects.new(name,me);groups[s].objects.link(ob);me.materials.append(mat(s));ob['native_joint']=joint;ob['native_species']=s;ob['native_part']=name;ob['source']='Original packed 2603 Rillbow/Torrout front/rear'
 for poly in me.polygons:poly.use_smooth=True
 bpy.context.view_layer.update();g=bpy.context.evaluated_depsgraph_get();ev=ob.evaluated_get(g);m=ev.to_mesh(preserve_all_data_layers=True,depsgraph=g);m.calc_loop_triangles();a=m.color_attributes['NativePigmentWeights']
 parts.append(dict(species=s,name=name,joint=joint,positions=[native(v.co)for v in m.vertices],normals=[[round(v.normal.x,6),round(v.normal.z,6),round(-v.normal.y,6)]for v in m.vertices],pigments=[[round(max(0,min(1,a.data[i].color[k])),6)for k in range(3)]for i in range(len(m.vertices))],indices=[i for t in m.loop_triangles for i in t.vertices]));ev.to_mesh_clear()

def interp(rows,t):
 u=t*(len(rows)-1);j=min(len(rows)-2,int(u));f=u-j;return[x+(v-x)*f for x,v in zip(rows[j],rows[j+1])]
def bezier(ps,t):p,q,r,s=ps;u=1-t;return u*u*u*p+3*u*u*t*q+3*u*t*t*r+t*t*t*s

def trout_pigment(s,t,a,head=False):
 u,f=math.sin(a),math.cos(a);adult=s=='torrout'
 white=max(0,min(1,(-f-.22)*3.0));stripe=max(0,min(1,1-4.8*abs(f+.14+.12*math.sin(t*math.tau))))
 # Distinct original markings: ice-blue juvenile's angled light lateral band
 # and narrow dash streaks; adult broad ochre trout-salmon flank patches.
 if adult:
  # Mature trout has a dark emerald back, oblique gold bars and
  # a wide pale band above a rounded warm belly, not oval juvenile
  # polka dots. Native pigment weights follow actual flank height.
  mark=max(max(0,1-abs((t-q+.060*f)/.12)-abs((f+.005)/.35)) for q in (.23,.42,.62,.81))
  light=max(.90*max(0,min(1,(1-abs(f+.80)*3.6))),min(1,2.15*mark),.70*stripe)
  white=max(0,min(1,(.25-abs(f+.44+.04*math.sin(t*math.tau)))*7))
  white=max(white,.45*max(0,(-f-.79)*4))
  if head:
   light=max(light,.9*max(0,min(1,(.37-abs(f+.12))*4)))
   white=max(white,.92*max(0,min(1,(-f+.05)*4)))
   return mix(white,(1-white)*light,(1-white)*(1-light))
 else:
  mark=max(0,math.cos((t*5.3 + f*.83)*math.tau))**4*max(0,1-abs(f-.12)*3.1)
  light=max(.91*stripe,min(1,1.25*mark))
 if head:light=max(light,.70*max(0,1-abs(f+.16)*2.7));white=max(white,.68*max(0,1-abs(f+.54)*3))
 return mix(white,(1-white)*light,(1-white)*(1-light))

def body(s,adult):
 # Not the long pike profile: powerful deep trout barrel, tightly curved
 # rear saddle, rounded shoulder and lower keel in one closed form.
 w=34 if adult else 27;h=30 if adult else 25
 rows=[(-43,22,52,0,0),(-35,14,50,11,10),(-22,7,49,w*.71,h*.69),(-5,1,48,w,h),(12,0,48,w*.98,h*.97),(29,0,49,w*.81,h*.86),(40,0,49,w*.38,h*.49),(43,0,49,0,0)]
 def sample(t,a):
  z,x,y,wx,hy=interp(rows,t);u,f=math.sin(a),math.cos(a);p=(x+wx*u,y+hy*f,z)
  if adult:
   # Deep mature barrel and curved golden keel. Actual body stays
   # above the existing lower anal fin and leaves every fin anchor.
   p=(p[0],p[1]-5.4*math.sin(math.pi*t)**1.5*max(0,-f)**2.6,z)
  return p,trout_pigment(s,t,a)
 surface(s,'continuous deep trout body','body',52,48,sample)

def muzzle(s,adult):
 w=34 if adult else 27
 # Rounded head becomes heavier brow in adult. Forehead and tapered gill
 # shoulder meet the native blinking eyes; short trout mouth, not spear pike.
 rows=[(22,49,0,0),(27,52,w*.70,19),(39,52,w*.85 if adult else 25.9,22),(50,49,w*.71 if adult else 25.0,17),(59,44,w*.52,11),(68.43859,42,0,0)]
 def sample(t,a):
  z,y,wx,hy=interp(rows,t);u,f=math.sin(a),math.cos(a);yy=y+hy*f
  if not adult:
   # The juvenile's skull flares smoothly to the natural lateral orbit
   # and tapers into a short trout nose. A real shallow concave socket
   # follows the side surface; its ink-dark rim surrounds the native optics.
   orbit=max(0,1-((z-48)/8)**2-((yy-50)/8)**2)*abs(u)**3
   x=wx*u-1.25*math.copysign(orbit,u)
   w,l,d=trout_pigment(s,t,a,True)[:3]
   black=.55*orbit
   return (x,yy,z),mix(w*(1-black),l*(1-black),d*(1-black))
  # The mature head has a real recessed lateral orbit seated in
  # its high brow and a dark orbital plane. The natural extended
  # upper snout retains the previous eye-owned front envelope.
  orbit=max(0,1-((z-52)/8)**2-((yy-50)/10)**2)*abs(u)**3
  x=wx*u-0.75*math.copysign(orbit,u)
  w,l,d=trout_pigment(s,t,a,True)[:3]
  black=.45*orbit
  return (x,yy,z),mix(w*(1-black),l*(1-black),d*(1-black))
 surface(s,'short trout muzzle and brow','head',36,40,sample)

def tail(s):
 ps=list(map(Vector,[(11,49,-19),(21,52,-36),(36,64,-49),(49,75,-52)]))
 def sample(t,a):
  p=bezier(ps,t);tangent=(bezier(ps,min(1,t+.005))-bezier(ps,max(0,t-.005))).normalized();across=tangent.cross(Vector((0,1,0))).normalized();normal=across.cross(tangent).normalized();r=(min(1,t*13)*min(1,(1-t)*10))**.5*(20-12*t);u,f=math.sin(a),math.cos(a);p+=across*r*u+normal*r*.93*f;return tuple(p),trout_pigment(s,t,a)
 surface(s,'curved raised caudal peduncle','tail',36,32,sample)

def fin(s,name,joint,cage,width,thick,normal,kind):
 # Actual curved rayed membrane; fine raised radial veins, broad base
 # attached to trunk, tapered terminal tips. Stages have distinct outlines.
 ps=list(map(Vector,cage));guide=Vector(normal).normalized()
 def sample(t,a):
  p=bezier(ps,t);tan=(bezier(ps,min(1,t+.005))-bezier(ps,max(0,t-.005))).normalized();across=tan.cross(guide).normalized();nn=across.cross(tan).normalized();u,f=math.cos(a),math.sin(a);wave=max(0,math.sin(math.pi*t))**(1.05 if kind=='dorsal' else .94)
  ridge=max(0,1-abs(math.sin((u*3.7+t*.6)*math.pi))*4);p+=across*width*wave*u*(1.02-.37*t)+nn*wave*(thick*.72*f*(1+.28*ridge)+1.8*u*u)
  rim=max(0,min(1,(abs(u)-.72)*4));pale=.82*rim if s=='rillbow' else .30*rim;light=(1-pale)*(.27+.61*rim+.15*ridge)
  if s=='torrout':
   # Gold outlined dark fins like the original backsprite, with
   # exposed angular ray tips rather than a uniformly pale leaf.
   rim=max(rim,.6*max(0,min(1,(t-.63)*3.5)))
   pale=.14*rim
   light=(1-pale)*(.12+.83*rim+.09*ridge*(1-rim))
   if kind=='dorsal' and name=='large rayed dorsal fin':
    p.z-=1.5*math.sin(math.pi*t)*(.5+.5*math.cos(5*a+2*t))
  return tuple(p),mix(pale,light,1-pale-light)
 surface(s,name,joint,32,28,sample)

def gill(s,side,adult):
 # A tapered closed opercular lid with a raised pale crescent and recessed
 # dark rear edge. Same native pectoral joint drives gill/fan movement.
 w=34 if adult else 27
 def sample(t,a):
  u,f=math.sin(a),math.cos(a);r=max(0,math.sin(math.pi*t))**.61;y=66-34*t;z=27+9*t+8*r*u;x=side*(w*.76+1.5*r+1.4*r*f-4*t*t)
  rim=max(0,min(1,(u-.55)*4));white=.72*max(0,min(1,(-u-.70)*5));light=(1-white)*(.24+.48*rim);return(x,y,z),mix(white,light,(1-white)*(1-light))
 surface(s,'tapered operculum '+str(side),'foot_left' if side<0 else 'foot_right',28,28,sample)
for s,adult in [('rillbow',False),('torrout',True)]:
 body(s,adult);muzzle(s,adult);tail(s)
 # Sharply swept upper and lower tail lobes, exact original upright source
 # trajectory as distinct from the horizontal spear-pike caudal silhouette.
 fin(s,'upper raised forked caudal lobe','tail_tip',[(45,68,-47),(50,82,-53),(59,98,-58),(63,104,-61)],17 if adult else 15,3.4,(.8,0,.6),'caudal')
 fin(s,'trailing forked caudal lobe','tail_tip',[(45,69,-48),(53,72,-56),(67,74,-68),(75,77,-74)],13 if adult else 11,3,(.8,.1,.6),'caudal')
 # True broad dorsal with tapered trailing edge, plus actual salmonid
 # adipose fin, both anchored on the raised saddle.
 fin(s,'large rayed dorsal fin','body',[(0,62,14),(1,82,8),(7,91,-17),(11,80,-33)],21 if adult else 17,3,(1,0,0),'dorsal')
 fin(s,'small adipose fin','tail',[(25,59,-37),(30,71,-40),(35,81,-45),(38,76,-48)],7,2.2,(1,0,0),'dorsal')
 for side,joint in [(-1,'foot_left'),(1,'foot_right')]:
  gill(s,side,adult)
  fin(s,'strong pectoral fighting fin '+str(side),joint,[(side*11,43,20),(side*28,39,12),(side*43,30,0),(side*50,25,-9)],14 if adult else 12,3.5,(0,.8,.45),'pectoral')
  fin(s,'pelvic fin '+str(side),'body',[(side*8,25,1),(side*19,20,-5),(side*28,14,-18),(side*31,13,-24)],10 if adult else 8,2.3,(0,.8,.6),'pelvic')
 fin(s,'rear anal fin','body',[(10,29,-22),(16,20,-30),(25,15,-37),(31,20,-44)],11 if adult else 9,2.4,(1,0,0),'anal')
scene['source']='Original raised-tail Northstar trout pair; authentic 2603 regional source';scene['native_rebuild']='tools/build-northstar-trout.py'
(out/'trout-family.json').write_text(json.dumps(dict(schema=1,parts=parts),separators=(',',':'))+'\n',encoding='utf8');bpy.ops.wm.save_as_mainfile(filepath=str((out/'trout-family.blend').resolve()),compress=True)
print('Native geometry',len(parts),sum(len(p['positions'])for p in parts),sum(len(p['indices'])//3 for p in parts))
if len(args)>1:
 preview=Path(args[1]);preview.mkdir(parents=True,exist_ok=True);scene.render.engine='CYCLES';scene.cycles.device='CPU';scene.cycles.samples=12;scene.render.threads_mode='FIXED';scene.render.threads=2;scene.render.resolution_x=640;scene.render.resolution_y=440;scene.render.resolution_percentage=100;scene.world.color=(.14,.14,.14);scene.view_settings.view_transform='Standard'
 def point_at(o,p):o.rotation_euler=(Vector(p)-o.location).to_track_quat('-Z','Y').to_euler()
 bpy.ops.object.camera_add(location=(2,-3,1.1));cam=bpy.context.object;scene.camera=cam;cam.data.type='ORTHO';cam.data.ortho_scale=1.95
 for pos,power,size in [((1.4,-2,3),165,2.5),((-1.7,-.3,1.5),95,2),((0,2.5,2.2),160,2)]:
  bpy.ops.object.light_add(type='AREA',location=pos);o=bpy.context.object;o.data.energy=power;o.data.shape='DISK';o.data.size=size;point_at(o,(0,0,.52))
 for species,col in groups.items():
  for key,c in groups.items():c.hide_render=key!=species
  for side,pos in [('front',(2.8,-2.9,1.3)),('rear',(2.8,2.9,1.3))]:
   cam.location=pos;point_at(cam,(.22,.04,.52));scene.render.filepath=str(preview/(species+'-'+side+'-authored.png'));bpy.ops.render.render(write_still=True)
