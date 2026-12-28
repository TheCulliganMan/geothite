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
def clamp(v):return max(0,min(1,v))
def smooth(a,b,x):
 t=clamp((x-a)/(b-a));return t*t*(3-2*t)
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
 u=t*(len(rows)-1);j=min(len(rows)-2,int(u));f=u-j
 # C1 monotone Hermite cross-section profile: rounded shoulder/haunch
 # transitions, never the former abrupt planar block-to-block facets.
 out=[]
 for i,(a,b) in enumerate(zip(rows[j],rows[j+1])):
  prev=rows[max(0,j-1)][i];nxt=rows[min(len(rows)-1,j+2)][i]
  d=b-a;d0=a-prev;d1=nxt-b
  m0=2*d0*d/(d0+d) if d0*d>0 else d if j==0 else 0
  m1=2*d*d1/(d+d1) if d*d1>0 else d if j==len(rows)-2 else 0
  out.append((2*f**3-3*f*f+1)*a+(f**3-2*f*f+f)*m0+(-2*f**3+3*f*f)*b+(f**3-f*f)*m1)
 return out
def body(s,adult):
 rows=[(-51 if adult else -40,48,0,0),(-43 if adult else -32,49,14,14),(-29 if adult else -22,50,20 if adult else 18,19 if adult else 17),(-13,48,16 if adult else 15,16),(1,47,13 if adult else 14,14),(15,50,20 if adult else 17,20 if adult else 17),(28,53,19 if adult else 15,17),(40 if adult else 35,53,0,0)]
 def sample(t,a):
  z,y,w,h=interp(rows,t);u,f=math.sin(a),math.cos(a)
  # Preserve the real whitetail shoulder/haunch proportions and tuck the
  # flank up slightly under the belly instead of inflating a smooth barrel.
  tuck=math.exp(-((z+5)/16)**2)*max(0,-f)
  x=w*u*(1-.12*tuck);y+=h*f+(6.1 if adult else 3.3)*tuck
  # Defined advancing scapula and curved rump, softly recessed loin.
  shoulder_ridge=math.exp(-((z-19)/12)**2)*math.exp(-((f-.32)/.38)**2)
  rump=math.exp(-((z+31)/12)**2)*math.exp(-((f-.10)/.48)**2)
  x+=u*(1.35*shoulder_ridge+1.10*rump)
  y+=1.45*shoulder_ridge
  # Green fawn undercoat / purple adult ghost undercoat are indigenous
  # palette masks, aligned with the chest, lower flank and haunch. The
  # gently broken boundary follows the original pixel dither, not fur noise.
  fringe=.08*math.sin(.16*z+3*a)+.04*math.sin(.33*z-5*a)
  under=smooth(.04,.48,-f+fringe)
  haunch=smooth(-.10,.36,-f+fringe)*math.exp(-((z+30)/16)**2)
  shoulder=smooth(-.16,.38,-f+fringe)*math.exp(-((z-18)/14)**2)
  shade=clamp((.84 if adult else .73)*under+.31*haunch+.27*shoulder)
  if not adult:
   # Three distinct white spots on each high rump, with a short crisp
   # painted fringe, not diffuse white blobs smeared across the golden coat.
   dots=max(1-smooth(.77,1.15,((z-zz)/5.7)**2+((f-ff)/.215)**2)
            for zz,ff in [(-30,.62),(-18,.23),(-6,.46)])
   white=clamp(dots*smooth(.54,.78,abs(u)))
   return(x,y,z),mix(white,(1-white)*(1-shade),(1-white)*shade)
  pale=.08*smooth(.72,.98,-f)
  return(x,y,z),mix(pale,.98*(1-pale)*(1-shade),.98*(1-pale)*shade)
 surface(s,'continuous deer shoulder and barrel','body',40 if adult else 56,40 if adult else 48,sample)
def neck(s,adult):
 rows=[(42,18,0,0),(49,22,17 if adult else 14,14),(56,25,15 if adult else 12,12),(64,28,12 if adult else 10,10),(72,32,10 if adult else 8,9),(78,35,8 if adult else 6,7),(83,37,0,0)]
 def sample(t,a):
  y,z,w,d=interp(rows,t);u,f=math.sin(a),math.cos(a)
  # Defined throat/scruff undercoat reaching the jaw, broken along the
  # front flanks. Native white belongs to the muzzle, spots and tail, not
  # an invented broad cream bib.
  fringe=.10*math.sin(14*t+3*a)+.035*math.sin(25*t-5*a)
  bib=smooth(.12,.54,f+fringe)*smooth(.03,.21,t)
  dark=clamp((.91 if adult else .79)*bib)
  # Throat profile sweeps naturally forward; scruff has broad tapered fur
  # planes rather than a cylindrical neck connector.
  mane=(.65+.35*math.cos(5*a+7*t))*math.exp(-((t-.38)/.26)**2)
  ruffle=(1.8 if adult else .55)*mane*max(0,-f+.25)
  return(u*(w+ruffle),y,z+(d+ruffle)*f),mix(0,.97*(1-dark),.97*dark)
 surface(s,'arched deer throat and scruff','body',28,32,sample)
def head(s,adult):
 rows=[(24,76,0,0),(31,78,12.8 if adult else 15,14),(39,77,16.2 if adult else 18,15),(47,75,14.9 if adult else 14.5,12.4),(54,71,10.3 if adult else 10.8,9.0),(62 if adult else 60,69,6.1 if adult else 6.8,5.3),(65 if adult else 63,69,0,0)]
 def sample(t,a):
  z,y,w,h=interp(rows,t);u,f=math.sin(a),math.cos(a)
  # Fine tapered deer muzzle, subtle cheek plane, lower white lip only.
  cheek=2.1*math.exp(-((t-.53)/.22)**2)*abs(u)*max(0,-f+.35)
  x=u*(w+cheek);white=smooth(.16,.60,-f)*smooth(.48,.83,t)
  fringe=.09*math.sin(14*t+2*a)
  jaw=smooth(.10,.50,-f+fringe)*smooth(.12,.41,t)*(1-smooth(.72,.96,t))
  brow=smooth(.36,.70,f)*smooth(.44,.66,abs(u))*math.exp(-((t-.54)/.22)**2)
  dark=clamp((.83 if adult else .64)*jaw+(.72 if adult else .42)*brow)
  return(x,y+h*f,z),mix(white,.97*(1-white)*(1-dark),.96*(1-white)*dark)
 surface(s,'tapered cervid face and muzzle','head',32,32,sample)
def bezier(ps,t):p,q,r,s=ps;u=1-t;return u*u*u*p+3*u*u*t*q+3*u*t*t*r+t*t*t*s
def sweep(s,name,joint,path,width,depth,kind,normal=(0,0,1)):
 ps=list(map(Vector,path));guide=Vector(normal).normalized()
 def sample(t,a):
  u,f=math.sin(a),math.cos(a);p=bezier(ps,t);tan=(bezier(ps,min(1,t+.003))-bezier(ps,max(0,t-.003))).normalized();across=tan.cross(guide).normalized();n=across.cross(tan).normalized();r=max(0,math.sin(math.pi*t))**.70
  if kind in ('antler','bud'):
   r=(min(1,t*18)*min(1,(1-t)*12))**.56*(1-.70*t);grooves=1+.09*(math.cos(5*a+4*t))**3;p+=across*(width*r*u*grooves)+n*(depth*r*f*grooves)
   if kind=='antler':
    # Ghost shed bone retains its white identity; the original violet
    # four-ink root and inner-rim accent follows the raised ridges.
    root=(1-smooth(.04,.43,t))*.53
    inner=smooth(.02,.78,-f+.10*math.sin(11*t+3*a))*.64
    violet=clamp(root+inner*(1-root))
    col=mix(.96*(1-violet),.06*violet,.94*violet)
   else:col=mix(0,.13,.82)
  elif kind=='ear':
   cup=max(0,f)*smooth(.10,.72,1-abs(u))*r
   ear_r=r*(1.29-.69*t)
   p+=across*(width*ear_r*u)+n*(depth*r*f-3.8*cup-.9*r*math.cos(2*a))
   inside=clamp(1.60*cup+.3*max(0,1-abs(u*4))*r)
   col=mix(0,.96*(1-inside),.95*inside)
  else:
   # The adult white tuft has a lightly broken edge and rounded
   # longitudinal ribs, but remains a single native brush-owned tail.
   flare=(1+.18*math.cos(3*a)*math.sin(math.pi*t)) if s=='shedstag' and kind=='tail' else 1
   p+=across*(width*r*u*flare)+n*(depth*r*f*flare)
   tint=.09*smooth(.05,.68,-f)
   if kind=='tether':
    # Tethers exist for the native physical bearing handoff. Use the
    # ghost coat inks rather than a bright chalk-white physical rod,
    # so the pale detached shed beams keep their floating visual identity.
    spectral=smooth(.20,.84,t)
    col=mix(.07*spectral,.65-.39*spectral,.30+.34*spectral)
   else:col=mix(.94-tint,.06,tint)
  return tuple(p),col
 surface(s,name,joint,16 if kind=='tether' else 26 if kind=='antler' else 24,12 if kind=='tether' else 24,sample)
def leg(s,adult,side,joint,z,hind):
 rows=[(52,side*11,z,0,0),(46,side*12,z,9 if hind else 7,9 if hind else 8),(39,side*13,z-2 if hind else z+2,8 if hind else 5.6,7 if hind else 5.9),(31,side*13.5,z-8 if hind else z+3,5 if hind else 3.7,6 if hind else 4.1),(23,side*14,z-11 if hind else z-2,3.2,4.2),(17,side*15,z-8 if hind else z-4,2.7,3.5),(12,side*15,z-4,2.7,3.0),(5,side*15,z-4,3,4),(3,side*15,z-4,0,0)]
 def sample(t,a):
  y,x,z,w,d=interp(rows,t);u,f=math.sin(a),math.cos(a)
  # Distinct upper coat and green/violet lower stocking, with the
  # anatomical hock profile retained and a small natural inner-leg shade.
  fringe=.025*math.sin(10*a+18*t)
  shade=smooth(.50,.81,t+fringe)
  inner=smooth(.14,.72,-side*u)*smooth(.06,.36,t)*(1-smooth(.56,.86,t))
  dark=clamp(.94*shade+(.29 if adult else .21)*inner)
  return(x+w*u,y,z+d*f),mix(0,.97*(1-dark),.98*dark)
 surface(s,'articulated deer leg '+joint,joint,24,24,sample)
 for toe in (-1,1):
  def hoof(t,a):
   r=min(1,max(0,min(t,1-t)*8))
   u,f=math.sin(a),math.cos(a);u=math.copysign(abs(u)**.66,u);f=math.copysign(abs(f)**.69,f)
   x=side*15+toe*(2.4+.38*f)+2.45*r*u*(1-.10*t)
   y=7.2*t;zz=z-4+2+1.4*(1-t)+5.3*r*f*(1-.12*t)
   edge=.16*smooth(.46,.92,f)*smooth(.1,.6,t)
   stocking=.26*smooth(.60,.91,t)
   return(x,y,zz),mix(0,0,.10+stocking+edge)
  surface(s,'cloven hoof '+joint+' '+str(toe),joint,12,18,hoof)
for s,adult in [('velvawn',False),('shedstag',True)]:
 body(s,adult);neck(s,adult);head(s,adult);back=-34 if adult else -23
 sweep(s,'raised white tail','brush',[(0,49,back-6),(0,54,back-15),(0,66,back-22),(0,74 if adult else 65,back-26)],13 if adult else 8,5 if adult else 4.7,'tail',(0,1,0))
 for side,front,hind in [(-1,'foot_left','hind_left'),(1,'foot_right','hind_right')]:
  leg(s,adult,side,front,20,False);leg(s,adult,side,hind,back,True)
  ear_joint='head' if adult else ('crest' if side<0 else 'crest_right')
  sweep(s,'cupped deer ear '+str(side),ear_joint,[(side*8,79,35),(side*19,84,29),(side*28,97,28),(side*34,104 if not adult else 102,34)],13 if not adult else 12.6,4.4,'ear')
  sweep(s,'velvet growing bud '+str(side),'head',[(side*6,85,34),(side*7,91,33),(side*9,96,32),(side*9,99,32)],4 if not adult else 2.5,3,'bud')
  if adult:
   # Original Grass/Ghost identity: floating shed antlers beside shoulders.
   # A thin spectral root follows the native head parent and reaches the actual crest hinge.
   sweep(s,'spectral shed-antler tether '+str(side),'head',[(side*8,73,34),(side*13,64,32),(side*18,49,25),(side*31,45,21)],1.35,.8,'tether')
   joint='crest' if side<0 else 'crest_right';mirror=lambda p:(side*p[0],p[1],p[2]+18);beam=[(28,41,3),(43,60,2),(69,68,0),(52,99,-4)]
   sweep(s,'shed guardian antler main beam '+str(side),joint,list(map(mirror,beam)),6.0,4.1,'antler')
   for k,path in enumerate([[(35,52,3),(31,59,5),(31,70,4),(28,76,3)],[(44,60,2),(40,66,5),(38,77,7),(37,83,7)],[(53,68,0),(52,78,1),(45,83,1),(43,91,0)],[(60,78,-1),(65,88,-1),(65,93,-3),(62,101,-5)]]):
    path[0]=tuple(bezier(list(map(Vector,beam)),[.20,.37,.57,.74][k]))
    sweep(s,'shed branching brow tine '+str(side)+' '+str(k+1),joint,list(map(mirror,path)),4.2 if k==0 else 3.6,2.7,'antler')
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
