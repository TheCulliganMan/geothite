"""Original editable Northstar pasque/crocus family: exact packed regional
2603 face and pigment identities. Closed cupped plant tissue, articulated
bonnet/crown petals, curled leaf hands and mantle. Native joint/pigment export.
blender -b --threads 2 --python tools/build-northstar-crocus.py -- OUT [PREVIEW]
"""
import bpy,bmesh,json,sys,math
from pathlib import Path
from mathutils import Vector
args=sys.argv[sys.argv.index('--')+1:];out=Path(args[0]);out.mkdir(parents=True,exist_ok=True)
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
scene=bpy.context.scene;parts=[];groups={}
WORDS={'pasquib':[32767,30393,18763,0],'thawbonnet':[32767,29271,18697,0],'vernacape':[32767,30228,18695,0]}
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
 ob=bpy.data.objects.new(name,me);groups[s].objects.link(ob);me.materials.append(mat(s));ob['native_joint']=joint;ob['native_species']=s;ob['native_part']=name;ob['source']='Original packed 2603 crocus front/rear'
 for poly in me.polygons:poly.use_smooth=True
 bpy.context.view_layer.update();g=bpy.context.evaluated_depsgraph_get();ev=ob.evaluated_get(g);m=ev.to_mesh(preserve_all_data_layers=True,depsgraph=g);m.calc_loop_triangles();a=m.color_attributes['NativePigmentWeights']
 parts.append(dict(species=s,name=name,joint=joint,positions=[native(v.co)for v in m.vertices],normals=[[round(v.normal.x,6),round(v.normal.z,6),round(-v.normal.y,6)]for v in m.vertices],pigments=[[round(max(0,min(1,a.data[i].color[k])),6)for k in range(3)]for i in range(len(m.vertices))],indices=[i for t in m.loop_triangles for i in t.vertices]));ev.to_mesh_clear()

def bezier(ps,t):
 p,q,r,s=ps;u=1-t;return u*u*u*p+3*u*u*t*q+3*u*t*t*r+t*t*t*s

def petal(s,name,joint,cage,width,depth,cup,kind,normal=(0,0,1),shape=.90):
 ps=list(map(Vector,cage));guide=Vector(normal).normalized()
 def sample(t,a):
  u,f=math.cos(a),math.sin(a);p=bezier(ps,t);tangent=(bezier(ps,min(1,t+.005))-bezier(ps,max(0,t-.005))).normalized();across=tangent.cross(guide).normalized();n=across.cross(tangent).normalized();wave=max(0,math.sin(math.pi*t))**shape
  # Cupped lips and fine axial rib on a real finite thickness petal.
  curl=cup*.72*(u*u-.55)*wave;vein=(1-max(0,min(1,abs(u)*9)))*max(0,math.sin(math.pi*t))
  p+=across*(width*wave*u*(1.16-.53*t if kind!="hood" else .62+.52*t))+n*(depth*.62*wave*f+curl+1.3*vein*wave)
  edge=max(0,min(1,(abs(u)-.76)*5));flutter=.06*math.sin(8*u+12*t)
  if kind=='snow':
   frost=max(0,min(1,(t-.72+flutter)*6.5));light=(1-frost)*(.55+.33*t)*(1-.22*edge);dark=max(0,1-frost-light);col=mix(frost,light,dark)
  elif kind=='hood':
   frost=max(0,min(1,(.25-abs(t-.12)+flutter)*3.5))*.67;light=max(.10,.88*(1-edge)*max(.3,f));col=mix(frost,light*(1-frost),max(0,1-frost-light*(1-frost)))
  elif kind=='mantle':
   frost=max(0,min(1,(.13-abs(u))*8))*max(0,min(1,(t-.12)*4));frost=max(frost,.60*edge*max(0,min(1,(t-.35)*3)))
   light=(1-frost)*(.12+.24*max(0,f));col=mix(frost,light,1-frost-light)
  elif kind=='root':col=mix(0,.25*max(0,f)+.15*vein,.80-.18*max(0,f))
  else:
   glow=.75*max(0,1-abs(t-.42)*2)*max(.20,f);col=mix(.15*edge*glow,.23+glow*.66,.74-glow*.55)
  if s=='vernacape':
   # The original adult has large angular frosted patches and distinct
   # white veins, not thin pinstripes lost in the distant native model.
   if kind=='snow':
    if name.startswith(('collar sepal','rear collar sepal')):
     col=mix(.96,.04,0)
    elif name=='pale bib blossom':
     frost=max(0,min(1,(t-.43+.12*abs(u))*11))
     col=mix(frost,(1-frost)*.62,(1-frost)*.38)
    else:
     # Irregular but bold snowcaps trace the lobes. Avoid glitter/noise.
     edge_zig=.06*(1-abs((u+.94)*2.5%2-1))
     frost=max(0,min(1,(t-.54+edge_zig+.06*u)*13))
     base=max(.2,.84-.45*max(0,.42-t)-.20*edge)
     col=mix(frost,(1-frost)*base,(1-frost)*(1-base))
   elif kind=='mantle':
    # A broad main vein forks into asymmetric frost-edge branches.
    center=.13*math.sin(5*t)+.07*math.sin(2*t)
    main=max(0,min(1,(.19-abs(u-center))*13))
    fork=.20+.50*max(0,t-.34)
    branch=max(0,min(1,(.106-abs(abs(u)-fork))*18))*max(0,min(1,(t-.30)*8))
    frost=max(main*max(0,min(1,(t-.08)*7)),branch)
    light=(1-frost)*(.23+.58*max(0,1-abs(u-center)*1.9))
    col=mix(frost,light,1-frost-light)
  return tuple(p),col
 # Adult lower-curvature broad petal surfaces need fewer longitudinal
 # rings to preserve the strict native avatar budget; juveniles untouched.
 rows,cols=(12,18) if name.startswith('rear collar sepal') else (28,26) if s=='vernacape' and kind=='mantle' else (32,28)
 surface(s,name,joint,rows,cols,sample)

def stem(s,name,joint,profile,mask=False):
 def sample(t,a):
  u=t*(len(profile)-1);j=min(len(profile)-2,int(u));q=u-j;y,z,w,d=[x+(v-x)*q for x,v in zip(profile[j],profile[j+1])];xx=w*math.sin(a);zz=z+d*math.cos(a)
  if mask:
   # The approved face is a black seed-core; the native white gaze marks are
   # intentionally rendered by its existing animation controller after import.
   col=mix(0,0,0) if math.cos(a)>.10 else mix(0,.15,.75)
  else:col=mix(0,.48*max(0,math.cos(a)),.92-.4*max(0,math.cos(a)))
  return (xx,y,zz),col
 surface(s,name,joint,28,32,sample)

for s,stage in [('pasquib',1),('thawbonnet',2),('vernacape',3)]:
 w=[0,14,16,17][stage]
 stem(s,'living tapered stem','body',[(2,0,0,0),(9,0,6,7),(18,0,w*.8,13),(26 if stage==1 else 35,0,w,15),(35 if stage==1 else 47,0,w*.81,12),(43 if stage==1 else 55,1,0,0)])
 stem(s,'dark expressive seed core','head',[(41,1,0,0),(47,2,8 if stage==1 else 10,11),(56,2,13 if stage==1 else 18,19),(65,0,15 if stage==1 else 20,20),(73,-1,12 if stage==1 else 17,15),(80,-3,7 if stage==1 else 9,8),(83,-4,0,0)],True)
 for side,arm,tip,crest,foot in [(-1,'left','left_tip','crest','foot_left'),(1,'right','right_tip','crest_right','foot_right')]:
  # Root feet remain actual skinned local contacts and a continuous stem.
  petal(s,'curled stem foot '+str(side),foot,[(side*2,22,0),(side*5,12,1),(side*10,4,7),(side*18,0,9)],7,3,1.5,'root',(0,1,0))
  if stage==1:
   # Two opposing front petals wrap the seed core in the tight juvenile bud;
   # actual rear petals join at the living stem, leaving only the slim face slit.
   petal(s,'closed outer bud petal '+str(side),arm,[(side*2,23,5),(side*20,36,16),(side*28,58,11),(side*30,77,-2)],17,4,7,'lilac')
   petal(s,'rear enclosing bud petal '+str(side),crest,[(0,24,-8),(side*19,45,-23),(side*26,66,-18),(side*16,85,-9)],16,4,5,'lilac',(0,0,-1))
  elif stage==2:
   # The bonnet grows into broad downward sweeping, snow-fringed folded lobes.
   petal(s,'draped pointed bonnet side '+str(side),crest,[(side*2,96,-9),(side*15,82,3),(side*30,70,10),(side*41,50,12)],18,4,4,'hood')
   petal(s,'rear bonnet fold '+str(side),crest,[(side*2,91,-8),(side*18,77,-22),(side*31,64,-19),(side*33,50,-5)],17,4,4,'hood',(0,0,-1))
   petal(s,'drooping juvenile leaf arm '+str(side),arm,[(side*6,46,1),(side*23,44,6),(side*29,33,9),(side*23,21,13)],11,3,4,'lilac')
   petal(s,'small rear sepal '+str(side),'body',[(0,22,-4),(side*10,24,-12),(side*19,28,-14),(side*23,34,-12)],9,3,3,'lilac',(0,0,-1))
  else:
   # Five broad flowering crown petals, adult remains visibly a wildflower,
   # not an abstract cone wearing a generic cape.
   petal(s,'open crown outer petal '+str(side),crest,[(side*4,57,-9),(side*29,66,-8),(side*44,84,-7),(side*42,88,4)],19,4,6,'snow')
   petal(s,'open crown inner petal '+str(side),crest,[(side*4,60,-10),(side*18,80,-13),(side*26,97,-5),(side*21,104,0)],17,4,6,'snow')
   # Longer layered mantle from its collar: each leaf's white ice vein curls
   # through the actual tissue on both faces, never a painted flat sprite.
   for i,end in enumerate([(side*62,12,-12),(side*45,7,-24),(side*27,3,-35)]):
    petal(s,'vernacular mantle leaf '+str(side)+' '+str(i),tip,[(side*5,48,-4-5*i),(side*(17+i*3),39,-12-7*i),(side*(40-7*i),19,-9-10*i),end],17-2*i,3.6,7,'mantle',(side*.14,.18,-1))
   petal(s,'swept expressive leaf hand '+str(side),arm,[(side*7,47,4),(side*26,49,6),(side*36,38,13),(side*49,34,16)],12,3.4,5,'mantle',(0,.25,1))
 # Signature central snowy pointed petal common to each stage. Adult crown
 # opens farther back so the dark face and white eye signals stay readable.
 petal(s,'central snow-tipped wildflower crown','crest',[(0,59,-16),(0,75,-21),(0,91,-7),(0,109 if stage<3 else 111,-4)],18 if stage<3 else 20,4,5,'snow',(0,0,-1))
 if stage>1:
  petal(s,'pale bib blossom','body',[(0,43,10),(0,40,19),(0,27,22),(0,12 if stage==2 else 11,15)],12 if stage==2 else 14,3,4,'snow')
  # White collar scallops at the crown-to-mantle transition.
  for side in (-1,1):petal(s,'collar sepal '+str(side),'body',[(0,48,5),(side*9,47,19),(side*18,45,16),(side*24,46,11)],8,2.5,3,'snow',(0,1,0))
  if stage==3:
   # Two small closed rear sepals join the existing front collar to form
   # the continuous white frost collar clearly illustrated on the backsprite.
   for side in (-1,1):
    petal(s,'rear collar sepal '+str(side),'body',[(side*3,48,-9),(side*10,47,-17),(side*17,45,-18),(side*24,46,-9)],7,2.7,3,'snow',(0,1,0))
scene['source']='Original Northstar snowy pasque flower bud, drooping bonnet and broad adult crown and mantle';scene['native_rebuild']='tools/build-northstar-crocus.py'
(out/'crocus-family.json').write_text(json.dumps(dict(schema=1,parts=parts),separators=(',',':'))+'\n',encoding='utf8');bpy.ops.wm.save_as_mainfile(filepath=str((out/'crocus-family.blend').resolve()),compress=True)
print('Parts',len(parts),'vertices',sum(len(p['positions'])for p in parts),'triangles',sum(len(p['indices'])//3 for p in parts))
if len(args)>1:
 preview=Path(args[1]);preview.mkdir(parents=True,exist_ok=True);scene.render.engine='CYCLES';scene.cycles.device='CPU';scene.cycles.samples=12;scene.render.threads_mode='FIXED';scene.render.threads=2;scene.render.resolution_x=512;scene.render.resolution_y=512;scene.render.resolution_percentage=100;scene.world.color=(.14,.14,.14);scene.view_settings.view_transform='Standard'
 def point_at(o,p):o.rotation_euler=(Vector(p)-o.location).to_track_quat('-Z','Y').to_euler()
 bpy.ops.object.camera_add(location=(1,-3,1.1));cam=bpy.context.object;scene.camera=cam;cam.data.type='ORTHO'
 for pos,power,size in [((1.4,-2,3),170,2.5),((-1.7,-.3,1.5),100,2),((0,2.5,2.2),170,2)]:
  bpy.ops.object.light_add(type='AREA',location=pos);o=bpy.context.object;o.data.energy=power;o.data.shape='DISK';o.data.size=size;point_at(o,(0,0,.48))
 for species,col in groups.items():
  for key,c in groups.items():c.hide_render=key!=species
  cam.data.ortho_scale=1.32 if species!='vernacape' else 1.58
  for side,pos in [('front',(.55,-3,1.12)),('rear',(.55,3,1.12))]:
   cam.location=pos;point_at(cam,(0,0,.53));scene.render.filepath=str(preview/(species+'-'+side+'-authored.png'));bpy.ops.render.render(write_still=True)
