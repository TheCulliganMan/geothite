"""Original Minnesota electric river dragons, exact 2603 identity.
Original aquatic paddles, swept gold crest, white throat, coiled live tail.
No unrelated instruments or artificial accessories. Blender -- OUT [PREVIEW].
"""
import bpy,bmesh,json,sys,math
from pathlib import Path
from mathutils import Vector
args=sys.argv[sys.argv.index('--')+1:];out=Path(args[0]);out.mkdir(parents=True,exist_ok=True)
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
scene=bpy.context.scene;parts=[];groups={}
WORDS={'riffbit':[32767,10013,21860,0],'dynarill':[32767,7900,24005,0],'cascavolt':[32767,13082,20771,0]}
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
 ob=bpy.data.objects.new(name,me);groups[s].objects.link(ob);me.materials.append(mat(s));ob['native_joint']=joint;ob['native_species']=s;ob['native_part']=name;ob['source']='Original packed 2603 Riffbit/Dynarill/Cascavolt front/rear'
 for poly in me.polygons:poly.use_smooth=True
 bpy.context.view_layer.update();g=bpy.context.evaluated_depsgraph_get();ev=ob.evaluated_get(g);m=ev.to_mesh(preserve_all_data_layers=True,depsgraph=g);m.calc_loop_triangles();a=m.color_attributes['NativePigmentWeights']
 parts.append(dict(species=s,name=name,joint=joint,positions=[native(v.co)for v in m.vertices],normals=[[round(v.normal.x,6),round(v.normal.z,6),round(-v.normal.y,6)]for v in m.vertices],pigments=[[round(max(0,min(1,a.data[i].color[k])),6)for k in range(3)]for i in range(len(m.vertices))],indices=[i for t in m.loop_triangles for i in t.vertices]));ev.to_mesh_clear()

def interp(rows,t):
 u=t*(len(rows)-1);j=min(len(rows)-2,int(u));f=u-j;return[x+(v-x)*f for x,v in zip(rows[j],rows[j+1])]
def bezier(ps,t):p,q,r,s=ps;u=1-t;return u*u*u*p+3*u*u*t*q+3*u*t*t*r+t*t*t*s

def body(s,stage,y):
 w=30 if stage==1 else 27 if stage==2 else 31
 # Juvenile compact crouch, middle tall narrow throat, mature broad shoulder
 # and continuous upright neck. Not disconnected spheres.
 rows=[(6,-4,0,0),(16,-5,w*.75,23),(29,-6,w,29),(42,-5,w*.94,25),(50,0,w*.70,20)]
 if stage==1:rows += [(54,9,0,0)]
 else:rows += [(y-22,6,w*(.57 if stage==3 else .48),19 if stage==3 else 17),(y-11,13,w*(.53 if stage==3 else .40),17 if stage==3 else 14),(y+1,18,0,0)]
 def sample(t,a):
  yy,z,wx,d=interp(rows,t);u,f=math.sin(a),math.cos(a)
  white=max(0,min(1,(f-.47)*3.1))*max(0,min(1,(yy-(24 if stage==1 else 48))*.085));line=max(0,1-abs(abs(u)-(.50+.19*math.sin(t*math.pi*5)))*3.8)*max(0,min(1,(f+.27)*3));band=max(0,1-abs(math.sin((yy*.13+.75*abs(u))*math.pi))*2.8)*max(0,min(1,(f+.2)*2))*max(0,min(1,(51-yy)*.1));gold=(1-white)*max(line*.93,band*(.92 if stage==3 else .72))
  if stage==3:
   # Broad angular electric chest plates and a dark, lightning-patterned
   # throat, matching the mature sprite rather than a pale mascot neck.
   wedge=math.copysign(abs(u)**.75,u);face=math.copysign(abs(f)**.77,f)
   gold=0.
   for height in (29,45,64,81):
    zig=height+8*(1-abs((abs(u)*2.6)%2-1))
    gold=max(gold,max(0,min(1,(6.7-abs(yy-zig))/2.6))*max(0,min(1,(f+.48)*2.8)))
   spine=max(0,1-abs(abs(u)-(.64+.10*math.sin(yy*.19)))*5.4)
   gold=max(gold,.95*spine*max(0,min(1,(f+.35)*2.6)))
   white=.22*max(0,min(1,(f-.88)*8))*max(0,min(1,(yy-72)/14))
   gold=(1-white)*.98*gold
   return(wx*wedge,yy,z+d*face),mix(white,gold,1-white-gold)
  return(wx*u,yy,z+d*f),mix(white,gold,1-white-gold)
 surface(s,'continuous crouched body' if stage==1 else 'continuous upright dragon torso','body',32,34,sample)

def head(s,stage,y):
 rows=[(4,y+4,0,0),(14,y+4,21,17),(27,y+1,26,20),(39,y-2,19 if stage==3 else 21,12),(51,y-5,11 if stage==3 else 15,6.4 if stage==3 else 8),(58,y-8,0,0)]
 def sample(t,a):
  z,yy,w,h=interp(rows,t);u,f=math.sin(a),math.cos(a);white=max(0,min(1,(-f-.12)*3))*max(0,min(1,(t-.38)*4));flash=max(0,1-abs(f-.38-.33*math.sin(t*math.pi*2))*5)*max(0,1-abs(t-.55)*2)
  if stage==3:
   wedge=math.copysign(abs(u)**.58,u);facet=math.copysign(abs(f)**.62,f)
   # Dark adult face, gold angular brow ridge and narrow pale lower
   # keratin lip. The same eye line sits inside the angular profile.
   pattern=max(0,min(1,(.22-abs(f-.52-.20*math.sin(2*math.pi*t)))/.085))*max(0,min(1,(t-.15)/.12))*max(0,min(1,(.85-t)/.12))
   cheek=max(0,min(1,(.18-abs(abs(u)-.79))/.075))*max(0,min(1,(t-.24)/.14))*max(0,min(1,(.79-t)/.13))
   white=.48*max(0,min(1,(-f-.72)*5))*max(0,min(1,(t-.40)*4))
   gold=(1-white)*.96*max(pattern,cheek)
   return(w*wedge*.99769567,yy+h*facet,z),mix(white,gold,1-white-gold)
  return(w*u,yy+h*f,z),mix(white,(1-white)*.91*flash,(1-white)*(1-.91*flash))
 surface(s,'crested river dragon muzzle','head',30,30,sample)

def tissue(s,name,joint,path,w,d,kind,normal=(0,0,1),rows=26,cols=24):
 ps=list(map(Vector,path));guide=Vector(normal).normalized()
 def sample(t,a):
  u,f=math.sin(a),math.cos(a);p=bezier(ps,t);tan=(bezier(ps,min(1,t+.004))-bezier(ps,max(0,t-.004))).normalized();across=tan.cross(guide).normalized();n=across.cross(tan).normalized();r=max(0,math.sin(math.pi*t))**(.72 if kind=='paddle' else 1.20 if kind in ('crest','plate') else .90)
  if kind=='arm':r=(min(1,t*12)*min(1,(1-t)*10))**.60*(1-.22*t)
  if s=='cascavolt' and kind in ('crest','plate'):
   # Adult conductive blades stand broad at their living root and
   # taper sharply backwards. Their angular faces are not round leaves.
   r=max(0,math.sin(math.pi*t))**.82
   u=math.copysign(abs(u)**.74,u);f=math.copysign(abs(f)**.77,f)
  if s=='cascavolt' and kind=='paddle':
   u=math.copysign(abs(u)**.78,u);f=math.copysign(abs(f)**.78,f)
  p+=across*(w*r*u*(.93-.42*t if kind in ('crest','plate') else 1.07-.25*t))+n*(d*r*f*(.72 if kind in ('crest','plate') else 1)+2.2*r*u*u)
  if s=='cascavolt' and name=='central swept lightning crown' and p.y>140:
   p.y=140+(p.y-140)*.99485877
  if s=='cascavolt' and kind=='paddle':
   # Preserve the exact prior outer paddle envelope after shaping the
   # web and seating its genuine root in the forelimb.
   p.x-=math.copysign(.10206*max(0,min(1,(abs(p.x)-57)/5.7)),p.x)
   p.z-=.17042*max(0,min(1,(p.z-57)/3))
  if kind=='crest' or kind=='plate':
   white=.30*max(0,1-abs(u)*8)*max(0,min(1,(t-.28)*3));edge=max(0,min(1,(abs(u)-.77)*5));gold=(1-white)*(.96-.74*edge)*max(.55,.85+.15*f);col=mix(white,gold,1-white-gold)
   if s=='cascavolt':
    # Saturated gold conductive faces separated by dark rim and root.
    gold=(1-white)*(.97-.88*max(0,min(1,(abs(u)-.77)*6.4)))*max(0,min(1,(t+.12)*3.9))
    col=mix(white,gold,1-white-gold)
  elif kind=='paddle':
   gold=max(0,min(1,(f+.30)*2.2));stripe=max(0,1-abs(u-.25)*7)*max(0,1-abs(t-.48)*2);gold*=1-.75*stripe;col=mix(.12*max(0,1-abs(u)*7),gold*.9,1-gold*.9)
   if s=='cascavolt':
    gold=.96*max(0,min(1,(f+.35)*2.8))*max(0,min(1,(.91-abs(u))*6))
    col=mix(0,gold,1-gold)
  else:
   stripe=max(0,1-abs(t-.52+.16*u)*4.6)*max(0,min(1,(f+.30)*2));gold=.18*max(0,f)+(.78 if s=='cascavolt' else .53)*stripe;col=mix(0,gold,1-gold)
  return tuple(p),col
 surface(s,name,joint,rows,cols,sample)

def coilpos(t):
 a=t*4.45-1.29;return Vector((45+(41-19*t)*math.sin(a),45-22*math.cos(a),-19-8*t-13*math.sin(math.pi*t)))
def coil(s,stage):
 def sample(t,a):
  p=coilpos(t);tan=(coilpos(min(1,t+.003))-coilpos(max(0,t-.003))).normalized();across=tan.cross(Vector((0,0,1))).normalized();n=across.cross(tan).normalized();r=(min(1,t*12)*min(1,(1-t)*14))**.60*(12-2*t);u,f=math.sin(a),math.cos(a);p+=across*r*u+n*r*f
  bands=max(0,min(1,(math.cos(t*math.tau*(stage+1)+.25*f)-.14)*3));gold=.90*bands;white=.13*max(0,-f)*(1-bands);return tuple(p),mix(white,gold,1-gold-white)
 surface(s,'continuous live curled tail','brush',56,32,sample)
 # Distinct stage-dependent gold electrical scutes are seated directly on
 # the curled tail's real tissue, not floating mechanical decorations.
 for k,t in enumerate([.42,.74] if stage==1 else [.23,.45,.68] if stage==2 else [.19,.39,.59,.79]):
  p=coilpos(t);out=Vector((p.x-45,p.y-45,0)).normalized();q=p+out*3;tip=p+out*(23 if stage==3 else 20)+Vector((0,5,-2));mid=q+(tip-q)*.5
  tissue(s,'curled tail gold scute '+str(k+1),'brush',[tuple(q),tuple(mid+Vector((0,-5,0))),tuple(mid+Vector((0,5,0))),tuple(tip)],12 if stage<3 else 14,4,'plate',normal=(0,0,1),rows=24,cols=20)
 # The tail endpoint retains the organic hooked gold tip.
 p=coilpos(1);tissue(s,'terminal curled tail blade','brush',[tuple(coilpos(.88)),tuple(p+Vector((-2,6,0))),tuple(p+Vector((-9,8,2))),tuple(p+Vector((-17,1,3)))],10,4,'plate',rows=24,cols=20)

def feet(s,stage,side,joint):
 # Exact existing contact footprint. Broad webbed amphibian feet with three
 # separately shaped toes. Native gait moves the entire real foot skin.
 rows=[(3,side*26,10,0,0),(7,side*26,9,14,20),(17,side*23,-3,14,18),(26,side*20,-5,12,15),(34,side*16,-5,0,0)]
 def sample(t,a):
  y,x,z,w,d=interp(rows,t);u,f=math.sin(a),math.cos(a);gold=max(0,min(1,(.64-t)*2.8));return(x+w*u,y,z+d*f),mix(0,gold,1-gold)
 surface(s,'webbed grounded foot '+str(side),joint,24,28,sample)
 for i in (-1,0,1):
  xx=side*26+i*8;zz=24-2*abs(i)
  def toe(t,a):
   u,f=math.sin(a),math.cos(a);r=max(0,math.sin(math.pi*t))**.61;return(xx+4.6*r*u,10*t,zz+10*r*f),mix(0,.90,.10)
  surface(s,'webbed toe '+str(side)+' '+str(i),joint,10,16,toe)

for s,stage in [('riffbit',1),('dynarill',2),('cascavolt',3)]:
 y=[0,47,76,96][stage];body(s,stage,y);head(s,stage,y);coil(s,stage)
 for side,arm,foot,crest in [(-1,'left','foot_left','crest'),(1,'right','foot_right','crest_right')]:
  feet(s,stage,side,foot)
  root=(side*13,38+stage*4,11)
  tissue(s,'strong river-runner upper arm '+str(side),arm,[root,(side*20,38+stage*3,16),(side*31,31,24),(side*39,28,30)],10 if stage==1 else 12,8,'arm',normal=(0,1,0),rows=24,cols=24)
  if stage==2:
   # Source middle stage wields three webbed pointed digits, not a weapon.
   for j in (-1,0,1):
    tissue(s,'three-pronged webbed hand '+str(side)+' '+str(j),arm,[(side*34,33,29),(side*(40+j*8),27,37),(side*(48+j*9),21,42-j*6),(side*(49+j*12),15,46-j*11)],8.5,4,'paddle',normal=(0,1,0),rows=24,cols=20)
  else:
   # Large paddle hands distinguish curled juvenile and broad apex dragon.
   tissue(s,'broad grounded paddle hand '+str(side),arm,[(side*(30 if stage==3 else 33),33 if stage==3 else 31,26 if stage==3 else 29),(side*42,28,39),(side*(50 if stage==3 else 47),17,49),(side*(57 if stage==3 else 51),15,57)],20 if stage==3 else 16,7,'paddle',normal=(0,1,0),rows=28,cols=28)
  # Swept gold organic head crown. Existing Crest pivots coincide with the
  # physical root; juvenile has a shorter integrated crest.
  joint='head' if stage==1 else crest
  tissue(s,'swept gold crest prong '+str(side),joint,[(side*5,y+(7 if stage==3 else 10),24),(side*12,y+(24 if stage==3 else 20),17 if stage==3 else 19),(side*(23 if stage==3 else 18),y+(34 if stage==3 else 30 if stage>1 else 22),-11 if stage==3 else -5),(side*(27 if stage==3 else 21),y+(37 if stage>1 else 17),-32 if stage==3 else -25)],9 if stage<3 else 12,4.5,'crest',rows=28,cols=24)
  if stage>1:
   tissue(s,'outer crown ridge '+str(side),crest,[(side*7,y+10,21),(side*16,y+17,10),(side*29,y+21,-10),(side*37,y+23,-28 if stage==3 else -22)],8,3.5,'crest',rows=24,cols=20)
 # Central swept peak visible in every native sprite. Adulthood taller and
 # visually three-pronged, crest height remains canonical native 149.
 tissue(s,'central swept lightning crown','head' if stage==1 else 'crest',[(0,y+(8 if stage==3 else 13),21),(0,y+(29 if stage==3 else 23),8 if stage==3 else 16),(0,y+(48 if stage==3 else 26),-13 if stage==3 else -4),(0,149 if stage==3 else y+(25 if stage==1 else 34),-29 if stage==3 else -16)],11 if stage==3 else 9,5,'crest',rows=28,cols=24)
 if stage>1:
  for j in range(stage):
   h=47+j*14;tissue(s,'dorsal gold dragon scute '+str(j),'body',[(0,h-9,5+j*3),(0,h+4,-7),(0,h+10,-20),(0,h+14,-29+j*5)],9,4,'plate',normal=(1,0,0),rows=24,cols=20)
scene['source']='Original 2603 electric river dragon trio, actual Gold/blue/cream family silhouette';scene['native_rebuild']='tools/build-northstar-riff.py'
(out/'riff-family.json').write_text(json.dumps(dict(schema=1,parts=parts),separators=(',',':'))+'\n',encoding='utf8');bpy.ops.wm.save_as_mainfile(filepath=str((out/'riff-family.blend').resolve()),compress=True)
print('Native geometry',len(parts),sum(len(p['positions'])for p in parts),sum(len(p['indices'])//3 for p in parts))
if len(args)>1:
 preview=Path(args[1]);preview.mkdir(parents=True,exist_ok=True);scene.render.engine='CYCLES';scene.cycles.device='CPU';scene.cycles.samples=12;scene.render.threads_mode='FIXED';scene.render.threads=2;scene.render.resolution_x=512;scene.render.resolution_y=512;scene.render.resolution_percentage=100;scene.world.color=(.14,.14,.14);scene.view_settings.view_transform='Standard'
 def point_at(o,p):o.rotation_euler=(Vector(p)-o.location).to_track_quat('-Z','Y').to_euler()
 bpy.ops.object.camera_add(location=(1.8,-3,1.2));cam=bpy.context.object;scene.camera=cam;cam.data.type='ORTHO'
 for pos,power,size in [((1.4,-2,3),165,2.5),((-1.7,-.3,1.5),95,2),((0,2.5,2.2),160,2)]:
  bpy.ops.object.light_add(type='AREA',location=pos);o=bpy.context.object;o.data.energy=power;o.data.shape='DISK';o.data.size=size;point_at(o,(0,0,.65))
 for species,col in groups.items():
  for key,c in groups.items():c.hide_render=key!=species
  cam.data.ortho_scale=1.82 if species=='riffbit' else 1.85 if species=='dynarill' else 2.05
  for side,pos in [('front',(1.4,-3,1.2)),('rear',(1.4,3,1.2))]:
   cam.location=pos;point_at(cam,(.15,0,.45 if species=='riffbit' else .65 if species=='dynarill' else .78));scene.render.filepath=str(preview/(species+'-'+side+'-authored.png'));bpy.ops.render.render(write_still=True)
