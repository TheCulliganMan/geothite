"""Original Northstar Cartick and Haulgeist editable ore hopper spirits."""
import bpy,bmesh,json,sys,math
from pathlib import Path
from mathutils import Vector
args=sys.argv[sys.argv.index('--')+1:];out=Path(args[0]);out.mkdir(parents=True,exist_ok=True)
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
scene=bpy.context.scene;parts=[];groups={}
WORDS={'cartick':[32767,15123,13577,0],'haulgeist':[32767,29238,12615,0]}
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
 ob=bpy.data.objects.new(name,me);groups[s].objects.link(ob);me.materials.append(mat(s));ob['native_joint']=joint;ob['native_species']=s;ob['native_part']=name;ob['source']='Original packed 2603 Cartick/Haulgeist front/rear'
 for poly in me.polygons:poly.use_smooth=not ("rough ore crystal" in name)
 bpy.context.view_layer.update();g=bpy.context.evaluated_depsgraph_get();ev=ob.evaluated_get(g);m=ev.to_mesh(preserve_all_data_layers=True,depsgraph=g);m.calc_loop_triangles();a=m.color_attributes['NativePigmentWeights']
 parts.append(dict(species=s,name=name,joint=joint,positions=[native(v.co)for v in m.vertices],normals=[[round(v.normal.x,6),round(v.normal.z,6),round(-v.normal.y,6)]for v in m.vertices],pigments=[[round(max(0,min(1,a.data[i].color[k])),6)for k in range(3)]for i in range(len(m.vertices))],indices=[i for t in m.loop_triangles for i in t.vertices]));ev.to_mesh_clear()

def interp(rows,t):
 u=t*(len(rows)-1);j=min(len(rows)-2,int(u));f=u-j;return[x+(v-x)*f for x,v in zip(rows[j],rows[j+1])]
def bezier(ps,t):p,q,r,s=ps;u=1-t;return u*u*u*p+3*u*u*t*q+3*u*t*t*r+t*t*t*s



def pw(x,e):return math.copysign(abs(x)**e,x)
def dark(t,u,f):return mix(.025*max(0,f),.06,.915)
def light(t,u,f):return mix(.12*max(0,f),.84,.04)
def tube(s,name,joint,path,radius,paint,normal=(0,0,1),rows=22,cols=22,flat=1):
 ps=list(map(Vector,path));guide=Vector(normal).normalized()
 def sample(t,a):
  p=bezier(ps,t);tan=(bezier(ps,min(1,t+.006))-bezier(ps,max(0,t-.006))).normalized();v=tan.cross(guide).normalized();n=v.cross(tan).normalized();r=(min(1,t*12)*min(1,(1-t)*12))**.53*radius(t);u,f=math.cos(a),math.sin(a);p+=v*r*u+n*r*f*flat
  return tuple(p),paint(t,u,f)
 surface(s,name,joint,rows,cols,sample)
def shell(s,name,joint,rows,coat,rows_n=24,cols=28,power=.55):
 def sample(t,a):
  x,y,z,wx,wz=interp(rows,t);u,f=pw(math.cos(a),power),pw(math.sin(a),power)
  return (x+wx*u,y,z+wz*f),coat(t,u,f)
 surface(s,name,joint,rows_n,cols,sample)
def hopper(s,ghost):
 # A true closed, concave, open-top mine ore hopper, shaped as one skin
 # folding from exterior wall over rolled rim and back into the interior.
 profile=[(0,18),(.69,18),(.77,23),(.78,26),(.79,28),(.88,38),(.95,49),(1,51),(1,56),(.92,58),(.86,56),(.78,39),(0,38)]
 def sample(t,a):
  r,y=interp(profile,t);u,f=pw(math.cos(a),.33),pw(math.sin(a),.33);x=(46 if ghost else 39)*r*u;z=32*r*f
  band=max(0,min(1,(.10-abs(t-.61))*13));base=max(0,min(1,(.05-abs(t-.25))*18))
  crack=max(0,1-abs(math.sin(a*5+y*.15))*6)*max(0,min(1,(.48-abs(t-.40))*4)) if ghost else 0
  glow=max(band,base,.9*crack)
  if t>.77:glow*=.32
  return(x,y,z),mix(.045*max(0,f)*band,glow*.94,(1-glow)*(.79 if t>.77 else .96))
 surface(s,'open deep rolled-rim rectangular ore hopper','body',44,44,sample)
 # Raised corner struts and rolled actual rear bumper accent source.
 for side in (-1,1):
  for z in (-27,26):
   tube(s,'integral beveled chassis reinforcement '+str(side)+' '+str(z),'body',[(side*25,22,z),(side*27,29,z),(side*30,42,z),(side*33,50,z)],lambda t:3.6,light,normal=(0,1,0),rows=18,cols=18,flat=.7)
 shell(s,'angular head face casting behind native gaze','head',[(0,28,25,0,0),(0,34,25,17,6),(0,43,25,21,8),(0,53,25,18,7),(0,58,25,0,0)],dark,22,26)
def ore(s,c,radii,joint='body'):
 name='rough ore crystal '+str(c)
 def sample(t,a):
  u,f=math.cos(a),math.sin(a);r=math.sin(math.pi*t)**.38;facet=1+.13*math.cos(5*a+t*2);x=c[0]+r*radii[0]*u*facet;y=c[1]+radii[1]*(2*t-1);z=c[2]+r*radii[2]*f*facet
  patch=max(0,min(1,(math.cos(a*3+t*11)-.15)*3))*max(0,min(1,(t-.14)*3))
  return(x,y,z),mix(.06*max(0,f)*patch,.85*patch,.90*(1-patch))
 surface(s,name,joint,12,14,sample)
def wheel(s,side,joint,z):
 # Native wheel axis X, deep slate tire and green metal rolled rim/hub.
 def sample(t,a):
  x=side*(25+22*t);rr=13*math.sin(math.pi*t)**.30;u,f=math.cos(a),math.sin(a)
  ring=max(0,min(1,(.14-abs(t-.75))*11));hub=max(0,min(1,(t-.86)*10));glow=max(ring,.75*hub)
  return(x,13+rr*u,z+rr*f),mix(.04*max(0,u),glow*.92,.94*(1-glow))
 surface(s,'rolled tire and luminous rim '+str(side)+' '+str(z),joint,26,28,sample)
 tube(s,'angle seated axle brace '+str(side)+' '+str(z),joint,[(side*24,42,z/2),(side*27,32,z*.8),(side*30,20,z),(side*32,13,z)],lambda t:7.6,dark,normal=(0,0,1),rows=20,cols=22)
def ghostfoot(s,side,joint,z):
 # Source Haulgeist lower spirals, skinned to same wheel foot joints:
 # retains movement ownership but the haunted wheel becomes a living curl.
 def sample(t,a):
  angle=-.72*math.pi+1.52*math.pi*t;radius=12-6*t
  x=side*(31+5*math.cos(angle));y=13+radius*math.sin(angle);zz=z+radius*math.cos(angle);r=math.sin(math.pi*t)**.45*(8-5*t);glow=max(0,min(1,(t-.20)*3))
  return(x+r*math.cos(a),y+r*.48*math.sin(a),zz+r*.65*math.sin(a)),mix(.13*glow,.81*glow,.90*(1-glow))
 surface(s,'spectral curled wheel spirit '+str(side)+' '+str(z),joint,24,22,sample)
 tube(s,'connected haunted axle vapor '+str(side)+' '+str(z),joint,[(side*24,42,z/2),(side*27,31,z*.8),(side*29,20,z),(side*31,13,z)],lambda t:8-3*t,dark,normal=(0,0,1),rows=18,cols=18)
for s,ghost in [('cartick',False),('haulgeist',True)]:
 hopper(s,ghost)
 if not ghost:
  # Genuine uneven green/slate ore in the deep cargo cavity.
  for c,r in [((-15,52,0),(15,10,15)),((13,54,-7),(17,13,16)),((3,61,8),(15,17,14)),((-20,57,-13),(9,11,9))]:ore(s,c,r)
  ore(s,(0,64,-4),(14,17,13),'crest')
  # Two original curling green mineral stalks and bright tips.
  for side,joint in [(-1,'crest_left'),(1,'crest_right')]:
   tube(s,'living mineral stalk '+str(side),joint,[(side*14,53,3),(side*21,65,-2),(side*30,78,-6),(side*27,85,-6)],lambda t:5.5-2*t,light,normal=(0,0,1),rows=26,cols=24)
   tube(s,'curling mineral signal sprout '+str(side),joint,[(side*27,82,-6),(side*29,87,-6),(side*34,92,-7),(side*38,90,-5)],lambda t:4.6-1.6*t,light,normal=(0,0,1),rows=18,cols=18)
 else:
  # Five organically joined lilac spectral tongues rising from the ore
  # hopper, preserving actual separate crest-side animation.
  for i in range(-2,3):
   joint='crest_right' if i>0 else 'crest_left';h=63-10*abs(i)
   def wisp(t,a):
    u,f=math.cos(a),math.sin(a);r=math.sin(math.pi*t)**.58*(16-8*t);wave=(7+1.0*abs(i))*math.sin(t*(8+.30*i)+i*.43);x=i*(13+5*t)+wave;y=47+h*t;z=5-21*t*t
    core=max(0,min(1,(f-.43-.22*t)*2));darkness=max(.75*t*t,.57*max(0,min(1,(math.sin(t*12+u*3+i*.7)-.40)*2.8)))
    return(x+r*u,y,z+r*f),mix(.30*core,(1-darkness)*(.95-.30*core),darkness*.9)
   surface(s,'living curled spectral ore plume '+str(i),joint,26,24,wisp)
  for side in (-1,1):
   tube(s,'branching rear spirit seam upper '+str(side),'body',[(side*23,53,-29),(side*16,47,-32),(side*9,42,-32),(side*15,36,-31)],lambda t:3.3,light,normal=(1,0,0),rows=18,cols=18,flat=.5)
   tube(s,'branching rear spirit seam lower '+str(side),'body',[(side*15,36,-31),(side*12,32,-30),(side*7,29,-29),(side*4,26,-27)],lambda t:2.5*(1-.6*t),light,normal=(1,0,0),rows=16,cols=16,flat=.5)
 for side in (-1,1):
  arm='arm_left' if side<0 else 'arm_right';tip='tip_left' if side<0 else 'tip_right';foot='foot_left' if side<0 else 'foot_right';hind='hind_left' if side<0 else 'hind_right'
  for z,j in [(19,foot),(-19,hind)]:
   if ghost:ghostfoot(s,side,j,z)
   else:wheel(s,side,j,z)
  if not ghost:
   tube(s,'small articulated ore cart arm '+str(side),arm,[(side*29,47,0),(side*33,40,3),(side*35,35,5),(side*37,31,6)],lambda t:8.2,light,normal=(0,0,1),rows=22,cols=22,flat=.83)
   shell(s,'small clenched rail gauntlet '+str(side),tip,[(side*35,23,6,0,0),(side*37,26,6,7,8),(side*37,31,6,9,10),(side*36,37,6,6,6),(side*35,39,6,0,0)],dark,20,22)
  else:
   tube(s,'great curved haunted arm '+str(side),arm,[(side*27,51,0),(side*38,55,2),(side*52,43,6),(side*57,35,8)],lambda t:12-3*t,dark,normal=(0,0,1),rows=28,cols=26,flat=.83)
   tube(s,'large articulated crescent claw palm '+str(side),tip,[(side*50,44,6),(side*60,37,10),(side*61,27,15),(side*55,23,15)],lambda t:10-2*t,light,normal=(0,0,1),rows=24,cols=24,flat=.78)
   for i in (-1,0,1):
    tube(s,'curved spectral claw digit '+str(side)+' '+str(i),tip,[(side*(55+i*4),35,11),(side*(58+i*5),25,15),(side*(57+i*5),16,22),(side*(48+i*9),9+i*i*3,30)],lambda t:5.2*(1-.60*t),dark if i!=0 else light,normal=(0,1,0),rows=18,cols=18,flat=.8)
scene['source']='Original Cartick living ore hopper and Haulgeist spectral minecart';scene['native_rebuild']='tools/build-northstar-cart.py'
(out/'cart-family.json').write_text(json.dumps(dict(schema=1,parts=parts),separators=(',',':'))+'\n',encoding='utf8');bpy.ops.wm.save_as_mainfile(filepath=str((out/'cart-family.blend').resolve()),compress=True)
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
   cam.location=pos;point_at(cam,(0,0,.53));scene.render.filepath=str(preview/(species+'-'+side+'-authored.png'));bpy.ops.render.render(write_still=True)