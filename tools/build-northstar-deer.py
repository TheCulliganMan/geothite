"""Original native white-tailed deer family: authentic 2603 regional artwork.
Blender -- OUT [PREVIEW]. Native skin joints and original palette coverage.
Shedstag retains floating branching phantom antlers, bound through narrow spectral tethers.
"""
import bpy,bmesh,json,sys,math
from pathlib import Path
from mathutils import Vector
args=sys.argv[sys.argv.index('--')+1:];out=Path(args[0]);out.mkdir(parents=True,exist_ok=True)
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
scene=bpy.context.scene;parts=[];groups={}
WORDS={'velvawn':[32767,11897,7689,0],'shedstag':[32767,18063,15626,0]}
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
 ob=bpy.data.objects.new(name,me);groups[s].objects.link(ob);me.materials.append(mat(s));ob['native_joint']=joint;ob['native_species']=s;ob['native_part']=name;ob['source']='Original packed 2603 Velvawn/Shedstag front/rear'
 for poly in me.polygons:poly.use_smooth=True
 bpy.context.view_layer.update();g=bpy.context.evaluated_depsgraph_get();ev=ob.evaluated_get(g);m=ev.to_mesh(preserve_all_data_layers=True,depsgraph=g);m.calc_loop_triangles();a=m.color_attributes['NativePigmentWeights']
 parts.append(dict(species=s,name=name,joint=joint,positions=[native(v.co)for v in m.vertices],normals=[[round(v.normal.x,6),round(v.normal.z,6),round(-v.normal.y,6)]for v in m.vertices],pigments=[[round(max(0,min(1,a.data[i].color[k])),6)for k in range(3)]for i in range(len(m.vertices))],indices=[i for t in m.loop_triangles for i in t.vertices]));ev.to_mesh_clear()

def interp(rows,t):
 u=t*(len(rows)-1);j=min(len(rows)-2,int(u));f=u-j;return[x+(v-x)*f for x,v in zip(rows[j],rows[j+1])]
def body(s,adult):
 rows=[(-51 if adult else -40,48,0,0),(-42 if adult else -32,48,14,14),(-26 if adult else -22,49,21 if adult else 18,17),(-5,46,17 if adult else 16,15),(15,48,22 if adult else 18,18),(28,51,19 if adult else 15,16),(40 if adult else 35,50,0,0)]
 def sample(t,a):
  z,y,w,h=interp(rows,t);u,f=math.sin(a),math.cos(a);x=w*u;y+=h*f;pale=max(0,min(1,(-f-.58)*3))
  if not adult:
   dots=max(max(0,1-((z-zz)/6.0)**2-((f-ff)/.23)**2) for zz,ff in [(-26,.36),(-12,.52),(1,.30)])
   pale=max(pale,min(1,dots*1.50)*max(0,1-((abs(u)-.9)/.24)**2));return(x,y,z),mix(pale,1-pale,0)
  dark=max(0,min(1,(abs(u)-.65)*2))*max(0,min(1,(-f+.2)*3))*.3;return(x,y,z),mix(pale,(1-pale)*(1-dark),(1-pale)*dark)
 surface(s,'continuous deer shoulder and barrel','body',40,40,sample)
def neck(s,adult):
 rows=[(43,18,0,0),(49,22,15,13),(57,25,13,11),(65,29,11,9),(74,33,9,8),(80,35,0,0)]
 def sample(t,a):
  y,z,w,d=interp(rows,t);u,f=math.sin(a),math.cos(a);cream=max(0,min(1,(f-.60)*3.5))*max(0,1-abs(t-.48)*2);dark=0 if not adult else max(0,min(1,(f-.16)*2.7))*max(0,1-abs(t-.42)*2)*.58
  return(u*w,y,z+d*f),mix(cream,(1-cream)*(1-dark),(1-cream)*dark)
 surface(s,'arched deer throat and scruff','body',28,32,sample)
def head(s,adult):
 rows=[(24,75,0,0),(31,76,14 if adult else 16,16),(39,75,18 if adult else 19,17),(49,72,14,12),(57,68,9,7),(62,68,0,0)]
 def sample(t,a):
  z,y,w,h=interp(rows,t);u,f=math.sin(a),math.cos(a);white=max(0,min(1,(-f-.18)*3))*max(0,min(1,(t-.38)*4));stripe=max(0,min(1,1-6*abs(u)))*max(0,f)*max(0,1-2*abs(t-.52))
  if adult:return(u*w,y+h*f,z),mix(white,.95*(1-white)*(1-.73*stripe),.92*(1-white)*.73*stripe)
  return(u*w,y+h*f,z),mix(max(white,.6*stripe),1-max(white,.6*stripe),0)
 surface(s,'tapered cervid face and muzzle','head',32,32,sample)
def bezier(ps,t):p,q,r,s=ps;u=1-t;return u*u*u*p+3*u*u*t*q+3*u*t*t*r+t*t*t*s
def sweep(s,name,joint,path,width,depth,kind,normal=(0,0,1)):
 ps=list(map(Vector,path));guide=Vector(normal).normalized()
 def sample(t,a):
  u,f=math.sin(a),math.cos(a);p=bezier(ps,t);tan=(bezier(ps,min(1,t+.003))-bezier(ps,max(0,t-.003))).normalized();across=tan.cross(guide).normalized();n=across.cross(tan).normalized();r=max(0,math.sin(math.pi*t))**.70
  if kind in ('antler','bud'):
   r=(min(1,t*18)*min(1,(1-t)*12))**.56*(1-.70*t);grooves=1+.09*(math.cos(5*a+4*t))**3;p+=across*(width*r*u*grooves)+n*(depth*r*f*grooves);col=mix(.95 if kind=='antler' else 0,0 if kind=='antler' else .13,.05 if kind=='antler' else .82)
  elif kind=='ear':
   cup=max(0,f)*max(0,1-abs(u)*1.1)*r;p+=across*(width*r*u)+n*(depth*r*f-2.6*cup);col=mix(0,.95*(1-cup),.96*cup)
  else:p+=across*(width*r*u)+n*(depth*r*f);col=mix(.92,.08,0)
  return tuple(p),col
 surface(s,name,joint,16 if kind=='tether' else 26 if kind=='antler' else 24,12 if kind=='tether' else 24,sample)
def leg(s,adult,side,joint,z,hind):
 rows=[(46,side*12,z,0,0),(42,side*13,z,8 if hind else 6,8 if hind else 7),(35,side*13,z-2 if hind else z+1,7 if hind else 5,6),(27,side*14,z-8 if hind else z-1,4,5),(19,side*15,z-9 if hind else z-3,3,4),(12,side*15,z-4,3,3),(5,side*15,z-4,3,4),(3,side*15,z-4,0,0)]
 def sample(t,a):
  y,x,z,w,d=interp(rows,t);shade=max(0,min(1,(t-.58)*5));dark=.84 if adult else shade*.93;return(x+w*math.sin(a),y,z+d*math.cos(a)),mix(0,1-dark,dark)
 surface(s,'articulated deer leg '+joint,joint,24,24,sample)
 for toe in (-1,1):
  def hoof(t,a):
   r=min(1,max(0,min(t,1-t)*13));u,f=math.sin(a),math.cos(a);x=side*15+toe*(2.4+.45*f)+2.5*r*u;y=7.2*t;zz=z-4+2+5.3*r*f;return(x,y,zz),mix(0,0,.78 if not adult else .12)
  surface(s,'cloven hoof '+joint+' '+str(toe),joint,12,18,hoof)
for s,adult in [('velvawn',False),('shedstag',True)]:
 body(s,adult);neck(s,adult);head(s,adult);back=-34 if adult else -23
 sweep(s,'raised white tail','brush',[(0,49,back-6),(0,54,back-15),(0,66,back-22),(0,74 if adult else 65,back-26)],8 if adult else 7,5,'tail',(0,1,0))
 for side,front,hind in [(-1,'foot_left','hind_left'),(1,'foot_right','hind_right')]:
  leg(s,adult,side,front,20,False);leg(s,adult,side,hind,back,True)
  sweep(s,'cupped deer ear '+str(side),'head',[(side*8,78,34),(side*19,85,29),(side*30,95,29),(side*34,104 if not adult else 102,34)],11 if not adult else 10,5,'ear')
  sweep(s,'velvet growing bud '+str(side),'head',[(side*6,85,34),(side*7,91,33),(side*9,96,32),(side*9,99,32)],4 if not adult else 2.5,3,'bud')
  if adult:
   # Original Grass/Ghost identity: floating shed antlers beside shoulders.
   # A thin spectral root follows the native head parent and reaches the actual crest hinge.
   sweep(s,'spectral shed-antler tether '+str(side),'head',[(side*8,73,31),(side*13,64,23),(side*18,48,7),(side*31,45,3)],2.0,1.3,'tether')
   joint='crest' if side<0 else 'crest_right';mirror=lambda p:(side*p[0],p[1],p[2]);beam=[(28,41,3),(43,62,2),(69,65,0),(52,99,-4)]
   sweep(s,'shed guardian antler main beam '+str(side),joint,list(map(mirror,beam)),5.3,4.5,'antler')
   for k,path in enumerate([[(35,52,3),(31,59,5),(31,70,4),(28,76,3)],[(44,60,2),(40,66,5),(38,77,7),(37,83,7)],[(53,68,0),(52,78,1),(45,83,1),(43,91,0)],[(60,78,-1),(65,88,-1),(65,93,-3),(62,101,-5)]]):
    path[0]=tuple(bezier(list(map(Vector,beam)),[.20,.37,.57,.74][k]))
    sweep(s,'shed branching brow tine '+str(side)+' '+str(k+1),joint,list(map(mirror,path)),3.7 if k==0 else 3.3,2.8,'antler')
scene['source']='Original Velvawn juvenile and Shedstag ghost shed antlers';scene['native_rebuild']='tools/build-northstar-deer.py'
(out/'deer-family.json').write_text(json.dumps(dict(schema=1,parts=parts),separators=(',',':'))+'\n',encoding='utf8');bpy.ops.wm.save_as_mainfile(filepath=str((out/'deer-family.blend').resolve()),compress=True)
print('Native geometry',len(parts),sum(len(p['positions'])for p in parts),sum(len(p['indices'])//3 for p in parts))
if len(args)>1:
 preview=Path(args[1]);preview.mkdir(parents=True,exist_ok=True);scene.render.engine='CYCLES';scene.cycles.device='CPU';scene.cycles.samples=12;scene.render.threads_mode='FIXED';scene.render.threads=2;scene.render.resolution_x=512;scene.render.resolution_y=512;scene.render.resolution_percentage=100;scene.world.color=(.14,.14,.14);scene.view_settings.view_transform='Standard'
 def point_at(o,p):o.rotation_euler=(Vector(p)-o.location).to_track_quat('-Z','Y').to_euler()
 bpy.ops.object.camera_add(location=(2,-3,1.1));cam=bpy.context.object;scene.camera=cam;cam.data.type='ORTHO'
 for pos,power,size in [((1.4,-2,3),165,2.5),((-1.7,-.3,1.5),95,2),((0,2.5,2.2),160,2)]:
  bpy.ops.object.light_add(type='AREA',location=pos);o=bpy.context.object;o.data.energy=power;o.data.shape='DISK';o.data.size=size;point_at(o,(0,0,.52))
 for species,col in groups.items():
  for key,c in groups.items():c.hide_render=key!=species
  cam.data.ortho_scale=1.5 if species=='velvawn' else 1.8
  for side,pos in [('front',(1.9,-3,1.2)),('rear',(1.9,3,1.2))]:
   cam.location=pos;point_at(cam,(0,0,.55));scene.render.filepath=str(preview/(species+'-'+side+'-authored.png'));bpy.ops.render.render(write_still=True)
