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
   if s=='noctector':
    # Adult's alert head projects in front of the deep neck ruff.
    # Keep the native crown height and silhouette; lift only the
    # cheek/forehead surfaces, not the head scale or attachment.
    z+=5.4*max(0,math.sin(math.pi*t))**.75
   if f>0:
    z+=2.8*max(0,1-((t-.25)/.20)**2)*max(0,1-((abs(u)-.32)/.38)**2)
    z-=1.8*max(0,1-((t-.58)/.20)**2)*max(0,1-((abs(u)-.53)/.29)**2)
   mask=max(0,min(1,(abs(u)-.46)*4))*max(0,min(1,(.78-t)*5))
   if s=='noctector':
    # Bright adult face and upper rear cap, indigo cheek edge. White
    # tint remains a modest natural glint rather than a pasted eye.
    crown=max(0,1-abs(t-.73)*5)
    face=max(0,f)*max(0,math.sin(t*math.pi))
    shade=mix(.10*face+.08*crown,.80-.48*mask+.09*crown,.15+.45*mask)
   else:
    shade=mix(.20*max(0,f)*max(0,math.sin(t*math.pi))**4,.94*(1-mask),.90*mask)
  else:
   if s=='noctector':
    belly=.54*max(0,f)*max(0,1-abs(t-.65)*3)
    shoulder=.12*max(0,-f)*max(0,1-abs(t-.78)*4)
    shade=mix(.035*belly,.29+belly+shoulder,.69-belly-shoulder)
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
  tufts=(.5+.5*math.cos(a*(7 if adult else 5)+.18*math.sin(3*a)))**7
  h=18 if adult else 12 if stage==2 else 7
  y=58-21*t-(h*tufts*r*(.86+.14*math.cos(3*a)) if f>-.3 else 5*tufts*r)
  if adult:y+=15*max(0,-f)*r
  x=(fur+3)*r*u;z=9+(21 if adult else 17)*r*f+2.8*tufts*r*max(0,f)
  rim=max(0,1-abs(t-.48)*5)*tufts
  tip=max(0,1-abs(t-.74)*7)*tufts
  if adult:
   # Preserve the two serrated ruff tiers, but give the crown-facing
   # fold enough contrast to read from the player's actual rear view.
   highlight=max(0,1-abs(t-.35)*3.5)*r
   return (x,y,z),mix(.09*highlight,.48+.35*rim+.10*highlight-.20*tip,.45-.26*rim-.08*highlight+.19*tip)
  return (x,y,z),mix(.075*rim,.31+.48*rim-.19*tip,.63-.40*rim+.18*tip)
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
   u,f=math.sin(a),math.cos(a);r=max(0,math.sin(math.pi*t))**.70
   # Broad concave pinna with a tapered upper tip, not an oval rabbit ear.
   # Keep its original base and height while broadening the lower bowl.
   height=[0,23,28,29][stage];w=[0,11,12,13][stage]*r*(1.25-.62*t)
   x=side*(14+12*t+w*u);y=72+height*t
   if resting:
    # Broad pointed cave-bat pinnae, leaned backward over the shroud,
    # not a pair of long upright rabbit ears. Keep crown tip height.
    w=12.6*max(0,math.sin(math.pi*t))**.43*(1.54-.99*t)
    x=side*(14+9*t+w*u)
    if x*side>29.9:x=side*(29.9+(x*side-29.9)*.12)
   hollow=max(0,min(1,(f-.22)*2.2))*max(0,min(1,(.74-abs(u))*3))*r
   z=10-(10 if resting else 4)*t+6*r*f-5.6*hollow
   inner=max(0,min(1,2.1*hollow))
   outer=(.34 if adult else .16)*max(0,-f)*r
   return (x,y,z),mix((.10 if adult else .035)*inner,.84*inner+outer,.93*(1-inner)-outer)
  surface(s,'cupped tall pinna '+str(side),ear,28,32,pinna,0)
 for side,arm,tip in [(-1,'left','left_tip'),(1,'right','right_tip')]:
  if resting:
   # Hibernation wrap: two bent skins follow the body, not two rigid spherical
   # sleeves. Distinct proximal mantle arm and diagonal folded outer tip.
   def fold(t,a,outer):
    f,u=math.cos(a),math.sin(a);wave=max(0,math.sin(math.pi*t))**.72
    y=(62-48*t) if not outer else (56-40*t)
    # The juvenile sleeps inside its actual wing wrap. Sweep the upper
    # thumb fold up and over the side of its cheek while the proximal
    # membrane rises into the rear mantle. Rest roots stay unchanged.
    y+=(10 if not outer else (29 if side<0 else 24))*wave*(1-t)
    # The wrap is a thin bowed membrane with an actual fold lip and a
    # narrow diagonal thumb seam. Do not inflate the wing like a capsule.
    seam_u=.24+.22*math.sin(t*2.3) if outer else -.46+.17*math.sin(t*3.2)
    seam=max(0,1-abs(u-seam_u)*8)*wave
    camber=4.6*wave*(1-u*u)
    if outer:
     x=side*(14-(19 if side<0 else 15)*t+15*wave+9.0*wave*u)
     z=10+10*t+camber+(2.0 if side<0 else -.3)*wave+(3.2+.9*seam)*wave*f+4.8*wave*(1-t)
    else:
     # The backward-facing fold curls over the real posterior flank
     # toward the body centre. Preserve maximum lateral wing width,
     # but avoid a completely bare back between two side sleeves.
     x=side*(11+9.3*wave+11.9*wave*u)
     z=-6+5*t+camber+(7.2+1.3*seam)*wave*f-19.6*wave*(1+.13*(1-u*u))
     if z<-6:z=-6+(z+6)*20/22.83766
    edge=max(0,min(1,(abs(u)-.60)*2.8))
    shine=(.88 if outer else .56)*max(0,f)*max(0,1-abs(t-.35)*2.1)
    rib=max(0,1-abs(u-(.18+.32*math.sin(4*t)))*6)*wave
    rear_rib=.68*max(0,-f)*max(0,1-abs(u+.40-.62*math.sin(2.4*t))*6.5)*wave
    tone=max(0,min(1,(.14+shine+.22*rib+rear_rib)*(1-.88*edge)*(1-.92*seam)))
    ink=.28*edge*edge+.18*seam
    return (x,y,z),mix(.06*tone*(1-ink),.93*tone*(1-ink),.97*(1-tone)*(1-ink))
   surface(s,'wrapped proximal wing '+str(side),arm,36,36,lambda t,a:fold(t,a,False),0)
   surface(s,'diagonal folded wing tip '+str(side),tip,36,36,lambda t,a:fold(t,a,True),0)
  else:
   # Wing perimeter follows 949b upright fan: high wrist and outer fingers,
   # two scalloped lower membranes. Width 77 and 104 unchanged from native.
   span=104 if adult else 77
   rows=[(12,32,59,-2),(24,30,66,-4),(36,20,84,-6),(54,31,101,-10),(65,14,96,-12),(77,33,92,-14),(89,17,85,-16),(98,32,74,-18),(span,30,30,-20)] if adult else [(12,33,59,-2),(22,28,75,-4),(32,19,85,-5),(42,30,91,-6),(52,16,86,-9),(62,29,92,-12),(71,25,79,-15),(span,42,42,-19)]
   # Digit seams radiate from the true wrist to the sculpted low finger
   # tips, rather than forming evenly spaced parallel stripes.
   wrist=(span*.52,85 if adult else 81)
   fingers=[rows[i] for i in (2,4,6,len(rows)-1)]
   rays=[]
   for px,py,_,_ in fingers:
    dx=px-wrist[0];dy=py-wrist[1];length=math.hypot(dx,dy);rays.append((dx/length,dy/length,length))
   def wing(t,a):
    q=t*(len(rows)-1);j=min(len(rows)-2,int(q));f=q-j;e=f*f*(3-2*f)
    p0,p1=rows[j],rows[j+1]
    x=p0[0]+(p1[0]-p0[0])*f
    lo,hi,zc=[p0[k]+(p1[k]-p0[k])*e for k in (1,2,3)]
    scale=1 if .04<t<.96 else max(0,min(t/.04,(1-t)/.04))
    f,u=math.sin(a),math.cos(a);mid=(hi+lo)/2; y=mid+(hi-lo)*.5*u*scale
    # Thin flexible patagium: curved diverging finger ribs fan away from
    # the upraised wrist, framing each softly scalloped membrane bay.
    # No parallel flat accordion slabs or inflated air-filled panels.
    dx,dy=x-wrist[0],y-wrist[1]
    distances=[];ribs=[]
    for rx,ry,length in rays:
     along=dx*rx+dy*ry
     distance=abs(dx*ry-dy*rx)
     gate=max(0,min(1,along/7,(length+5-along)/5))
     distances.append(distance+(1-gate)*14)
     ribs.append(math.exp(-(distance/(1.15 if adult else .9))**2)*gate)
    rib=max(ribs);broad=max(0,min(1,min(distances)/9))
    edge=max(0,min(1,(abs(u)-.58)*2.5))
    thickness=(.85+1.65*rib)*(1-.48*edge)
    billow=(2.6+1.2*t)*(1-u*u)*(1-.44*rib)
    z=zc+scale*(thickness*f+billow)
    panel=(.68+.27*broad) if adult else (.68+.25*broad)
    tone=max(0,min(1,panel*(1-.88*edge)*(1-.85*rib)))
    ink=.15*edge*edge+.10*rib
    # Raised rim and digit ridges read indigo; bright membrane bays
    # receive a small highlight across both physical sides, not an
    # emissive overlay. Preserve the original four-ink palette.
    glint=(.14 if adult else .08)*tone*max(0,1-abs(u)*1.7)*broad
    return (side*x,y,z),mix(glint,.97*tone*(1-ink),.94*(1-tone)*(1-ink))
   surface(s,'continuous scalloped flight patagium '+str(side),arm,60,44,wing,0)
   # Genuine bony leading arm ridge rooted inside the body, no detached stick.
   def ridge(t,a):
    r=max(0,math.sin(math.pi*t))**.64;u,f=math.sin(a),math.cos(a)
    x=side*(15+(span*.52-15)*t);y=50+(35 if adult else 31)*t+4*r*u;z=-3-7*t+4*r*f
    return(x,y,z),mix(0,.50+.40*max(0,f),.50-.4*max(0,f))
   surface(s,'leading shoulder wrist '+str(side),arm,24,24,ridge,0)
scene['source']='Original Hushbat folded sleeping wrap, Deepulse cave wings, Noctector tall ruff and wide scalloped flight wings';scene['native_rebuild']='tools/build-northstar-bats.py'
sys.path.insert(0,str(Path(__file__).resolve().parent))
from deepulse_shape import apply_deepulse_shape
apply_deepulse_shape(parts)
# Exact exported juvenile bat anatomy in the editable Blender preview.
deepulse_parts={p['name']:p for p in parts if p['species']=='deepulse'}
for ob in groups['deepulse'].objects:
 p=deepulse_parts[ob['native_part']]
 assert len(ob.data.vertices)==len(p['positions'])
 for i,(v,w) in enumerate(zip(p['positions'],p['pigments'])):
  ob.data.vertices[i].co=xyz(v)
  ob.data.color_attributes['NativePigmentWeights'].data[i].color=(*w,1)
  rgb=pigment('deepulse',w)
  ob.data.color_attributes['ApprovedPalette'].data[i].color=tuple(x/12.92 if x<=.04045 else ((x+.055)/1.055)**2.4 for x in rgb)+(1,)
 ob.data.update()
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
