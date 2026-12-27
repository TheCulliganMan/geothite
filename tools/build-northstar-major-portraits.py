"""Original major-cast grooming meshes, native head bind coordinates."""
import bpy,bmesh,math,json,sys
from pathlib import Path
from mathutils import Vector
out=Path(sys.argv[sys.argv.index('--')+1]);out.mkdir(parents=True,exist_ok=True)
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
scene=bpy.context.scene
coll=bpy.data.collections.new('Northstar / signature anime portraits');scene.collection.children.link(coll)
parts=[]
roles={'hair':(.25,.10,.075,1),'hair-shadow':(.115,.035,.03,1),'hair-light':(.43,.15,.10,1),'silver':(.47,.55,.67,1),'gold':(.99,.67,.16,1)}
mat={}
for r,c in roles.items():
 m=bpy.data.materials.new(r);m.diffuse_color=c;m.use_nodes=True
 b=m.node_tree.nodes.get('Principled BSDF');b.inputs['Base Color'].default_value=c;b.inputs['Roughness'].default_value=.70 if r!='metal' else .37
 mat[r]=m
def bl(p):x,y,z=p;return(x,-z,y)
def nt(p):return[round(p.x,6),round(p.z,6),round(-p.y,6)]
def make(group,name,role,verts,faces,sub=1,tones=None):
 me=bpy.data.meshes.new(name);me.from_pydata([bl(v)for v in verts],[],faces);me.update()
 bm=bmesh.new();bm.from_mesh(me);bmesh.ops.recalc_face_normals(bm,faces=list(bm.faces));bm.to_mesh(me);bm.free()
 ob=bpy.data.objects.new(name,me);coll.objects.link(ob);me.materials.append(mat[role])
 ob['native_group']=group;ob['semantic_material']=role
 if tones is not None:
  assert len(tones)==len(me.vertices) and sub==0
  a=me.color_attributes.new(name='NativeHairTone',type='FLOAT_COLOR',domain='POINT')
  for i,tone in enumerate(tones):a.data[i].color=(tone,tone,tone,1)
 for p in me.polygons:p.use_smooth=True
 if sub:
  mod=ob.modifiers.new('Tailored sculpt smooth','SUBSURF');mod.levels=sub;mod.render_levels=sub
 bpy.context.view_layer.update();g=bpy.context.evaluated_depsgraph_get();ev=ob.evaluated_get(g)
 m=ev.to_mesh(preserve_all_data_layers=True,depsgraph=g);m.calc_loop_triangles()
 part=dict(group=group,name=name,role=role,positions=[nt(v.co)for v in m.vertices],normals=[nt(v.normal)for v in m.vertices],indices=[i for t in m.loop_triangles for i in t.vertices])
 if tones is not None:part['tone']=[round(float(v.color[0]),5)for v in m.color_attributes['NativeHairTone'].data]
 parts.append(part);ev.to_mesh_clear()
PI=math.pi
def clamp(x):return max(0,min(1,x))
def shell(group,name,role,rows,sides,sample,sub=0,tone=None):
 verts=[];faces=[];tones=[]
 for j in range(rows+1):
  for i in range(1 if j in (0,rows) else sides):
   t=j/rows;a=2*PI*i/sides;verts.append(sample(t,a))
   if tone is not None:tones.append(tone(t,a))
 def ring(j,i):return 1+(j-1)*sides+i%sides
 for i in range(sides):
  faces.append((0,ring(1,i),ring(1,i+1)))
  for j in range(1,rows-1):faces.append((ring(j,i),ring(j+1,i),ring(j+1,i+1),ring(j,i+1)))
  faces.append((ring(rows-1,i),len(verts)-1,ring(rows-1,i+1)))
 make(group,name,role,verts,faces,sub,tones if tone is not None else None)

def cap(group,front,back,radius,top):
 # Fit the exterior to the actual native Face rows instead of a free
 # ellipsoid. The prior ellipsoid tapered far too quickly and exposed a
 # huge skull patch between the named actors' bangs and nape.
 envelope=[(2.90,.48,.49,.025),(3.060,.565,.535,.008),
           (3.173,.590,.525,.001),(3.314,.545,.496,-.006),
           (3.478,.500,.456,-.011),(3.601,.363,.350,-.015),
           (3.669,.151,.168,-.015)]
 count,sweep,volume,nape,scallop={'reed':(8,5.1,.065,.050,.11),'voss':(12,-3.2,.025,.16,.040),'ivy':(9,-6.6,.046,.020,.050)}[group]
 def rear_flow(a,q):
  rear=clamp((.18-math.cos(a))/.99)
  phase=count*a+sweep*q+.35*math.sin(3*a+.5)
  return rear,(.5+.5*math.cos(phase))**2.6,(.5+.5*math.cos(phase+.8))**5
 def tone(t,a):
  q=clamp((t-.20)/.80);rear,strand,ribbon=rear_flow(a,q)
  return 1+rear*math.sin(PI*q)**.63*(-.12+.16*strand+.075*ribbon)-rear*.10*(1-q)**7
 # Smooth radius-squared support interpolation follows the native skull
 # without the obvious horizontal terraces in the previous rear turntable.
 # Monotone Hermite slopes keep each span inside its authored support rows.
 rows=[(2.84,.445,.465,.036),*envelope,(top,0.,0.,-.015)]
 def support(column):
  ys=[r[0] for r in rows];xs=[r[column]**2 if column<3 else r[column] for r in rows]
  slopes=[(xs[i+1]-xs[i])/(ys[i+1]-ys[i]) for i in range(len(rows)-1)]
  ds=[slopes[0]]
  for i in range(1,len(rows)-1):
   a,b=slopes[i-1],slopes[i];ds.append(0. if a*b<=0. else 2*a*b/(a+b))
  ds.append(slopes[-1]);return xs,ds
 columns=[support(i)for i in range(1,4)]
 def profile(y):
  for i in range(len(rows)-1):
   if y<=rows[i+1][0]:break
  h=rows[i+1][0]-rows[i][0];t=clamp((y-rows[i][0])/h);t2=t*t;t3=t2*t
  vals=[(2*t3-3*t2+1)*xs[i]+(t3-2*t2+t)*h*ds[i]+(-2*t3+3*t2)*xs[i+1]+(t3-t2)*h*ds[i+1]for xs,ds in columns]
  return(math.sqrt(max(0,vals[0])),math.sqrt(max(0,vals[1])),vals[2])
 def signed_pow(x,p):return math.copysign(abs(x)**p,x)
 def surface(t,a):
  u=math.sin(a);f=math.cos(a)
  frontness=clamp((f+.15)/1.15)
  if group=='reed': edge=.043*math.sin(5*a+.40)+.035*math.cos(3*a-1.1)
  elif group=='voss': edge=.10*(abs(u)**2)*frontness-.038*math.cos(3*a)*frontness
  else: edge=.075*math.cos(2*a+.40)*frontness
  rear,strand,_=rear_flow(a,0)
  # The clipped Voss cut graduates down at the nape while his severe
  # high forehead stays intact; Reed and Ivy retain their loose/gathered cuts.
  edge-=rear*(nape*(.25+.75*abs(f))+scallop*strand)
  hairline=max(2.86,back+(front-back)*frontness+edge)
  if t<.20:
   q=t/.20;height=3.19+(hairline-3.19)*q;rr=q
   w,d,z=profile(hairline)
   return((w+.018)*rr*signed_pow(u,.9),height,z+(d+.018)*rr*signed_pow(f,.9))
  q=(t-.20)/.80
  height=hairline+(top-hairline)*q
  w,d,z=profile(height)
  taper=math.sqrt(clamp((top-height)/.075))
  ridge=(.5+.5*math.cos((7 if group=='ivy' else 10)*a+7*q))**6
  # Close crop has modest relief, the pulled-up Ivy style has broader
  # combed ribbons. A genuine fitted layer remains beneath all locks.
  rear,strand,_=rear_flow(a,q)
  relief=(.018+.017*clamp(q/.08)+.015*ridge*(1-.7*rear)+max(0,radius-.56)*.35+rear*volume*math.sin(PI*q)**.56*(.22+1.03*strand))*taper
  return((w+relief)*signed_pow(u,.9),height,z+(d+relief)*signed_pow(f,.9))
 shell(group,'continuous sculpted scalp','hair',52,64,surface,0,tone)

def lock(group,name,role,pts,width,depth,roll=.4):
 # Parallel-transported elliptical sections keep the sculpt tangent
 # continuous around a bend. No axis-switch dents or twisted spikes.
 v=Vector
 p0,p1,p2,p3=map(v,pts)
 frames=[]
 for j in range(25):
  t=j/24
  p=(1-t)**3*p0+3*t*(1-t)**2*p1+3*t*t*(1-t)*p2+t**3*p3
  tangent=(3*(1-t)**2*(p1-p0)+6*t*(1-t)*(p2-p1)+3*t*t*(p3-p2)).normalized()
  if j==0:
   lateral=tangent.cross(v((0,0,1))).normalized()
   if lateral.length<.5:lateral=tangent.cross(v((0,1,0))).normalized()
  else:
   lateral=prev.rotation_difference(tangent)@lateral
   lateral=(lateral-tangent*lateral.dot(tangent)).normalized()
  normal=lateral.cross(tangent).normalized()
  frames.append((p,lateral.copy(),normal));prev=tangent
 def evaluate(t,a):
  p,lateral,normal=frames[round(t*24)]
  rr=max(0,math.sin(PI*t))**.63*(1.14-.31*t)
  rib=(.5+.5*math.cos(3*a+roll*t))**8
  return tuple(p+rr*(lateral*math.cos(a)*width*(1+.022*rib)+normal*math.sin(a)*depth*(1+.04*rib)))
 shell(group,name,role,24,20,evaluate,0)

# Reed's sculpted windswept asymmetric red shag has a distinct broad
# quiff, central loose curl and shorter turned-up side locks.
cap('reed',3.37,2.99,.59,3.80)
# Broad locks follow the scalp surface, with only a few expressive
# tips at the hairline; this reads as a coherent tousled hairstyle.
for i,(a,b,c,d,w) in enumerate([
 ((-.32,3.61,-.12),(-.53,3.84,.10),(-.50,3.70,.37),(-.58,3.36,.25),.16),
 ((-.20,3.71,-.06),(-.20,3.88,.26),(-.39,3.70,.48),(-.42,3.40,.42),.18),
 ((.08,3.72,-.08),(.11,3.87,.28),(-.12,3.61,.53),(-.05,3.30,.50),.18),
 ((.24,3.67,-.09),(.39,3.81,.20),(.37,3.71,.42),(.53,3.40,.34),.17),
 ((.32,3.62,-.18),(.58,3.72,-.03),(.61,3.53,.19),(.56,3.23,.16),.15),
 ((-.42,3.55,-.17),(-.63,3.60,-.04),(-.63,3.43,.14),(-.55,3.16,.13),.14),
 ((.41,3.51,-.24),(.62,3.57,-.30),(.61,3.30,-.23),(.56,3.17,-.06),.13),
 ((-.30,3.57,-.30),(-.50,3.65,-.45),(-.51,3.40,-.40),(-.52,3.27,-.30),.15),
 ((.04,3.64,-.39),(.12,3.81,-.48),(.29,3.63,-.54),(.41,3.43,-.42),.17),
]):
 lock('reed','windswept red lock '+str(i),'hair-light' if i in (1,4) else 'hair',[a,b,c,d],w*.88,.060)
# Current approved Voss: clipped severe crop with high forehead and short
# temple stubble. Remove the superseded tall swept silver wave. All pieces
# remain attached to HEAD exactly as the existing named-cast groom.
cap('voss',3.48,3.15,.553,3.710)
for i in range(5):
 x=-.35+i*.145
 lock('voss','close comb grain '+str(i),'hair-light' if i==1 else 'hair',
 [(x,3.51,.30),(x-.005,3.60,.365),(min(.35,x+.10),3.665,.08),(min(.31,x+.09),3.55,-.31)],.064,.022)
lock('voss','short muted crown part','hair-light',[(-.34,3.49,.24),(-.32,3.59,.35),(-.12,3.68,.13),(.05,3.61,-.25)],.025,.016)
for side in [-1,1]:
 lock('voss','cropped temple','hair-shadow',[(side*.44,3.47,.13),(side*.51,3.38,.10),(side*.52,3.29,.02),(side*.49,3.17,.02)],.045,.024)
# Ivy: broad chestnut swept bangs, coiled high knot and actual gold pin.
cap('ivy',3.36,2.94,.558,3.72)
for s in [-1,1]:
 for i in range(3):
  lock('ivy','side-swept chestnut lock','hair-light' if i==1 else 'hair',
  [(s*.08,3.62,.365),(s*.34,3.62+.04*i,.44),(s*.53,3.42-.04*i,.33),(s*(.48+.03*i),3.07-.03*i,.11)],.12,.075)
# gathered knot: closed bun with repeated sculpted ridges (no spheres)
def bun(t,a):
 u=math.sin(a);f=math.cos(a);rr=max(0,math.sin(PI*t))**.62
 ridge=(.5+.5*math.cos(6*a+8*t))**8
 return(rr*(.27+.022*ridge)*u,3.48+.48*t+.036*ridge*rr,-.31+rr*(.245+.018*ridge)*f)
shell('ivy','twisted high bun','hair',32,36,bun,0)
lock('ivy','bun wrapped coil','hair-light',[(.17,3.55,-.49),(-.20,3.58,-.56),(-.34,3.82,-.25),(.02,3.88,-.06)],.12,.06)
lock('ivy','slender golden pin','gold',[(.11,3.57,-.15),(.25,3.64,-.15),(.34,3.70,-.14),(.42,3.77,-.12)],.027,.026)
def pin(t,a):
 r=max(0,math.sin(PI*t))**.56
 return(.42+.055*r*math.cos(a),3.73+.09*t,-.12+.055*r*math.sin(a))
shell('ivy','gold pin head','gold',12,16,pin,0)

# Save the editable geometry first. Studio proof is an isolated authoring
# view with clearly designated neutral head-shaped fitting forms.
(out/'major-portraits.json').write_text(json.dumps(dict(schema=1,parts=parts),separators=(',',':'))+'\n',encoding='utf8')
bpy.ops.wm.save_as_mainfile(filepath=str((out/'major-portraits.blend').resolve()),compress=True)
print('parts',len(parts),'vertices',sum(len(p['positions'])for p in parts),'triangles',sum(len(p['indices'])//3 for p in parts))