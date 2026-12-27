"""Original Hushbat–Deepulse–Noctector native Blender sculpt.
Derived from the approved 949b71be front/rear revisions, with closed folded
patagium and genuine scalloped flight membranes. Native pigment coverage and
joint labels only. Existing dynamic eyes, jaw, feet and wing clips are retained.
blender -b --threads 2 --python tools/build-northstar-bats.py -- OUT [PREVIEWS]
"""
import bpy,bmesh,math,json,sys
from pathlib import Path
from mathutils import Vector
args=sys.argv[sys.argv.index('--')+1:];out=Path(args[0]);out.mkdir(parents=True,exist_ok=True)
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
scene=bpy.context.scene;parts=[];groups={}
WORDS={'hushbat':[32767,31225,20680,0],'deepulse':[32767,28060,22665,0],'noctector':[32767,31063,21733,0]}
PAL={s:[tuple(round(((w>>(5*k))&31)*255/31)for k in range(3)) for w in ws]for s,ws in WORDS.items()}
for s in PAL:groups[s]=bpy.data.collections.new('Northstar / '+s);scene.collection.children.link(groups[s])
def xyz(p):x,y,z=p;return(x/100,-z/100,y/100)
def native(p):return[round(p.x*100,5),round(p.z*100,5),round(-p.y*100,5)]
def mix(w,l,d):n=max(1,w+l+d);return(w/n,l/n,d/n,1)
def pigment(s,c):return tuple(sum((c[j] if j<3 else max(0,1-sum(c[:3])))*PAL[s][j][k]/255 for j in range(4))for k in range(3))
def mat(s):
 m=bpy.data.materials.get(s)
 if m:return m
 m=bpy.data.materials.new(s);m.use_nodes=True;n=m.node_tree.nodes.new('ShaderNodeVertexColor');n.layer_name='ApprovedPalette';b=m.node_tree.nodes.get('Principled BSDF');b.inputs['Roughness'].default_value=.78;m.node_tree.links.new(n.outputs['Color'],b.inputs['Base Color']);return m

def surface(s,name,joint,rows,cols,sample,sub=1):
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
 ob=bpy.data.objects.new(name,me);groups[s].objects.link(ob);me.materials.append(mat(s));ob['native_joint']=joint;ob['native_species']=s;ob['native_part']=name;ob['source']='Original 949b71be regional bat art'
 for poly in me.polygons:poly.use_smooth=True
 if sub:
  mod=ob.modifiers.new('Hand sculpt / restrained surface smoothing','SUBSURF');mod.levels=sub;mod.render_levels=sub
 bpy.context.view_layer.update();g=bpy.context.evaluated_depsgraph_get();ev=ob.evaluated_get(g);m=ev.to_mesh(preserve_all_data_layers=True,depsgraph=g);m.calc_loop_triangles();a=m.color_attributes['NativePigmentWeights']
 parts.append(dict(species=s,name=name,joint=joint,positions=[native(v.co)for v in m.vertices],normals=[[round(v.normal.x,6),round(v.normal.z,6),round(-v.normal.y,6)]for v in m.vertices],pigments=[[round(max(0,min(1,a.data[i].color[k])),6)for k in range(3)]for i in range(len(m.vertices))],indices=[i for t in m.loop_triangles for i in t.vertices]));ev.to_mesh_clear()

def interpolate(data,t):
 u=t*(len(data)-1);j=min(len(data)-2,int(u));f=u-j;return [a+(b-a)*f for a,b in zip(data[j],data[j+1])]
def skin(s,name,joint,profile,kind):
 def sample(t,a):
  y,z,wx,d=interpolate(profile,t);u,f=math.sin(a),math.cos(a);x=wx*u;z+=d*f
  # Sculpt face cheek contours with a low muzzle, upper crown and darker
  # side facial mask; the exact existing expression controller supplies eyes.
  if kind=='head':
   if f>0:
    z+=2.8*max(0,1-((t-.25)/.20)**2)*max(0,1-((abs(u)-.32)/.38)**2)
    z-=1.8*max(0,1-((t-.58)/.20)**2)*max(0,1-((abs(u)-.53)/.29)**2)
   mask=max(0,min(1,(abs(u)-.46)*4))*max(0,min(1,(.78-t)*5))
   shade=mix(.20*max(0,f)*max(0,math.sin(t*math.pi))**4,.94*(1-mask),.90*mask)
  else:
   shade=mix(0,.22+.40*max(0,f)*max(0,1-abs(t-.65)*3),.78-.40*max(0,f)*max(0,1-abs(t-.65)*3))
  return (x,y,z),shade
 surface(s,name,joint,32,40,sample,0)

for s,stage in [('hushbat',1),('deepulse',2),('noctector',3)]:
 resting=stage==1;adult=stage==3
 fur=[0,19,22,28][stage];head=[0,22,24,25][stage]
 skin(s,'continuous sleeping torso' if resting else 'continuous flight torso','body',[(7,-3,0,0),(15,-2,fur*.65,12),(29,-3,fur*.95,20),(43,-3,fur,23),(55,0,fur*.82,19),(64,5,fur*.5,12),(68,9,0,0)],'body')
 skin(s,'sculpted masked face','head',[(43,17,0,0),(49,19,head*.62,15),(56,15,head*.92,20),(66,12,head,21),(75,9,head*.8,17),(80,8,head*.47,11),(82,8,0,0)],'head')
 # Ruff: one coherent scalloped surface, not a pile of disconnected leaves.
 def ruff(t,a):
  u,f=math.sin(a),math.cos(a);r=math.sin(math.pi*t)**.46 if 0<t<1 else 0
  tufts=(.5+.5*math.cos(a*(7 if adult else 5)))**5
  h=16 if adult else 11 if stage==2 else 6
  y=58-21*t-(h*tufts*r if f>-.3 else 5*tufts*r)
  if adult:y+=15*max(0,-f)*r
  x=(fur+3)*r*u;z=9+(21 if adult else 17)*r*f
  rim=max(0,1-abs(t-.65)*6)*tufts
  return (x,y,z),mix(0,.32+.46*rim,.63-.4*rim)
 surface(s,'scalloped cave-fur neck ruff','body',26,44,ruff,0)
 if stage>1:
  # Distinct layered chest bib; Noctector has the long dark serrated ruff
  # of the approved adult, while Deepulse retains a shorter juvenile tier.
  def bib(t,a):
   u,f=math.sin(a),math.cos(a);r=max(0,math.sin(math.pi*t))**.55
   tooth=(.5+.5*math.cos(a*(6 if adult else 4)))**5
   y=46-(27 if adult else 17)*t-(7 if adult else 4)*tooth*r
   x=(fur+1)*r*u;z=10+(19 if adult else 16)*r*f
   shade=.25+.48*max(0,1-abs(t-.18)*5)*max(0,f)
   return (x,y,z),mix(0,shade,.95-shade)
  surface(s,'lower serrated cave mantle','body',28,40,bib,0)

 for side,ear in [(-1,'crest'),(1,'crest_right')]:
  # Raised rounded lance-shaped pinna, softly pointed upper edge, actual
  # front indentation and vivid inner pigment, dark rim visible from back.
  def pinna(t,a):
   u,f=math.sin(a),math.cos(a);r=max(0,math.sin(math.pi*t))**.7
   height=[0,23,28,29][stage];w=[0,10,11,12][stage]*r
   x=side*(14+12*t+w*u);y=72+height*t;z=10-4*t+6*r*f
   hollow=max(0,min(1,(f-.25)*2))*max(0,min(1,(.87-abs(u))*2))*r
   z-=3*hollow
   return (x,y,z),mix(0,.92*hollow,.88*(1-hollow))
  surface(s,'cupped tall pinna '+str(side),ear,28,32,pinna,0)
 for side,arm,tip in [(-1,'left','left_tip'),(1,'right','right_tip')]:
  if resting:
   # Hibernation wrap: two bent skins follow the body, not two rigid spherical
   # sleeves. Distinct proximal mantle arm and diagonal folded outer tip.
   def fold(t,a,outer):
    f,u=math.cos(a),math.sin(a);wave=max(0,math.sin(math.pi*t))**.72
    y=(62-48*t) if not outer else (56-40*t)
    if outer:
     x=side*(14-17*t+16*wave+8*wave*u);z=10+8*wave*f+10*t
    else:
     x=side*(11+15*wave+5*wave*u);z=-6+16*wave*f+5*t
    seam=max(0,1-abs(u-.26)*7)*wave if outer else max(0,1-abs(u+.42)*6)*wave
    shine=(.95 if outer else .72)*max(0,f)*max(0,1-abs(t-.32)*2.2)
    return (x,y,z),mix(.08*shine,.88*shine,.92-.65*shine-.65*seam)
   surface(s,'wrapped proximal wing '+str(side),arm,36,36,lambda t,a:fold(t,a,False),0)
   surface(s,'diagonal folded wing tip '+str(side),tip,36,36,lambda t,a:fold(t,a,True),0)
  else:
   # Wing perimeter follows 949b upright fan: high wrist and outer fingers,
   # two scalloped lower membranes. Width 77 and 104 unchanged from native.
   span=104 if adult else 77
   rows=[(12,32,59,-2),(24,29,70,-4),(36,18,85,-6),(48,31,98,-7),(58,13,91,-12),(70,28,101,-16),(83,16,90,-20),(95,30,85,-25),(span,62,78,-28)] if adult else [(12,33,59,-2),(22,28,74,-4),(32,18,78,-5),(42,30,91,-6),(52,15,86,-9),(62,29,92,-12),(71,39,79,-14),(77,62,74,-16)]
   def wing(t,a):
    x,lo,hi,zc=interpolate(rows,t);scale=1 if .04<t<.96 else max(0,min(t/.04,(1-t)/.04))
    f,u=math.sin(a),math.cos(a);mid=(hi+lo)/2; y=mid+(hi-lo)*.5*u*scale
    # Three real leading ridge channels ripple in the membrane thickness.
    phase=t*3.9 + (1-u)*.47;rib=max(0,1-abs(math.sin(phase*math.pi))*2.8)
    z=zc+(1.5+2.4*rib)*f*scale+4*scale*(1-u*u)
    rim=max(0,(abs(u)-.65)*3.2);tone=max(0,min(1,1-.90*rim-.93*rib))
    if adult:tone*=.78
    return (side*x,y,z),mix(.02*tone,.94*tone,.96*(1-tone))
   surface(s,'continuous scalloped flight patagium '+str(side),arm,60,44,wing,0)
   # Genuine bony leading arm ridge rooted inside the body, no detached stick.
   def ridge(t,a):
    r=max(0,math.sin(math.pi*t))**.64;u,f=math.sin(a),math.cos(a)
    x=side*(15+(span*.52-15)*t);y=50+(35 if adult else 31)*t+4*r*u;z=-3-7*t+4*r*f
    return(x,y,z),mix(0,.50+.40*max(0,f),.50-.4*max(0,f))
   surface(s,'leading shoulder wrist '+str(side),arm,24,24,ridge,0)
scene['source']='Original Hushbat folded sleeping wrap, Deepulse cave wings, Noctector tall ruff and wide scalloped flight wings';scene['native_rebuild']='tools/build-northstar-bats.py'
(out/'bat-family.json').write_text(json.dumps(dict(schema=1,parts=parts),separators=(',',':'))+'\n',encoding='utf8');bpy.ops.wm.save_as_mainfile(filepath=str((out/'bat-family.blend').resolve()),compress=True)
print('Authored geometry parts',len(parts),'vertices',sum(len(p['positions'])for p in parts),'triangles',sum(len(p['indices'])//3 for p in parts))
if len(args)>1:
 preview=Path(args[1]);preview.mkdir(parents=True,exist_ok=True);scene.render.engine='CYCLES';scene.cycles.device='CPU';scene.cycles.samples=12;scene.render.threads_mode='FIXED';scene.render.threads=2;scene.render.resolution_x=512;scene.render.resolution_y=512;scene.render.resolution_percentage=100;scene.world.color=(.12,.12,.12);scene.view_settings.view_transform='Standard'
 def point_at(o,p):o.rotation_euler=(Vector(p)-o.location).to_track_quat('-Z','Y').to_euler()
 bpy.ops.object.camera_add(location=(1.4,-3,1.2));cam=bpy.context.object;scene.camera=cam;cam.data.type='ORTHO'
 for pos,power,size in [((1.3,-2,3),160,2.5),((-1.7,-.3,1.5),95,2),((0,2.5,2.2),165,2)]:
  bpy.ops.object.light_add(type='AREA',location=pos);o=bpy.context.object;o.data.energy=power;o.data.shape='DISK';o.data.size=size;point_at(o,(0,0,.48))
 for species,col in groups.items():
  for key,c in groups.items():c.hide_render=key!=species
  cam.data.ortho_scale=1.2 if species=='hushbat' else 1.96 if species=='deepulse' else 2.48
  for side,pos in [('front',(1.0,-3,1.25)),('rear',(1.0,3,1.25))]:
   cam.location=pos;point_at(cam,(0,0,.53));scene.render.filepath=str(preview/(species+'-'+side+'-authored.png'));bpy.ops.render.render(write_still=True)
