"""Twelve original everyday cast grooms in native bind coordinates."""
import bpy,bmesh,math,json,sys
from pathlib import Path
from mathutils import Vector
out=Path(sys.argv[sys.argv.index('--')+1]);out.mkdir(parents=True,exist_ok=True)
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
scene=bpy.context.scene
coll=bpy.data.collections.new('Northstar / twelve everyday cast grooms');scene.collection.children.link(coll)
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

# Individual rear crown direction and nape cut, not a recoloured helmet.
# count, curve, rear relief, nape fall, scallop, curl amplitude
REAR_GROOM={
 'boy-copper':(7,-4.7,.055,.045,.105,.02),
 'boy-moss':(11,2.6,.039,.015,.065,.12),
 'boy-sky':(6,-3.4,.071,.045,.085,.00),
 'boy-maroon':(8,5.4,.058,.047,.085,.24),
 'boy-teal':(7,6.8,.067,.075,.125,.12),
 'boy-sand':(8,-4.2,.044,.045,.075,.08),
 'scientist-gray':(10,2.9,.028,.012,.045,.00),
 'scientist-teal':(9,-7.7,.047,.025,.048,.05),
 'nurse-blue':(7,2.9,.050,.038,.08,.05),
 'nurse-deep':(12,-2.9,.036,.012,.067,.58),
 'gentleman-bronze':(9,3.3,.034,.012,.045,.02),
 'ranger-deep':(11,-3.7,.037,.014,.06,.42),
}
def cap(group,front,back,radius,top,part=0.0,texture=.01,temple=.0):
 # Use the actual native skull envelope at each height. An arbitrary
 # elliptical cap used to taper into the native skull halfway up the
 # back, causing the same bald patches caught on named cast turntables.
 envelope=[(2.90,.49,.49,.025),(3.060,.575,.535,.008),
           (3.173,.570,.535,.001),(3.314,.545,.515,-.006),
           (3.478,.500,.456,-.011),(3.601,.363,.350,-.015),
           (3.669,.151,.168,-.015)]
 top=max(top,3.72)
 count,sweep,volume,nape,scallop,curl=REAR_GROOM[group]
 def rear_flow(a,q):
  rear=clamp((.20-math.cos(a))/.99)
  phase=count*a+sweep*q+.38*math.sin(a*3+part)+curl*math.sin(13*q+3*a)
  strand=(.5+.5*math.cos(phase))**2.4
  ribbon=(.5+.5*math.cos(phase+.88))**5
  return rear,strand,ribbon
 def tone(t,a):
  q=clamp((t-.20)/.80);rear,strand,ribbon=rear_flow(a,q)
  fade=math.sin(PI*q)**.63
  return 1+rear*fade*(-.12+.16*strand+.075*ribbon)-rear*.12*(1-q)**7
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
 def sp(x):return math.copysign(abs(x)**.9,x)
 def surface(t,a):
  u=math.sin(a);f=math.cos(a)
  frontness=clamp((f+.15)/1.15)
  edge=(.037*math.sin(4*a+part)+.029*math.cos(2*a-part))*frontness+temple*abs(u)**2*frontness
  rear,strand,_=rear_flow(a,0)
  # Taper individual back locks into an irregular collar, retaining each
  # cut's basic length and the original face-bearing front hairline.
  edge-=rear*(nape*(.3+.7*abs(f)) + scallop*strand*(.56+.44*math.sin(a*3+part)**2))
  hairline=max(2.86,back+(front-back)*frontness+edge)
  if t<.20:
   q=t/.20;height=3.19+(hairline-3.19)*q
   w,d,z=profile(hairline)
   return((w+.018)*q*sp(u),height,z+(d+.018)*q*sp(f))
  q=(t-.20)/.80;height=hairline+(top-hairline)*q
  w,d,z=profile(height);taper=math.sqrt(clamp((top-height)/.075))
  ridge=(.5+.5*math.cos(11*a+7*q+part))**7
  rear,strand,ribbon=rear_flow(a,q)
  rise=math.sin(PI*q)**.56
  # Longitudinal lock surfaces are part of the same closed scalp shell;
  # the form meets the actual skull without disconnected tufts or seams.
  relief=(.018+.016*clamp(q/.08)+texture*ridge*(1-rear*.7)+max(0,radius-.56)*.35+rear*volume*rise*(.22+1.03*strand))*taper
  return((w+relief)*sp(u),height,z+(d+relief)*sp(f))
 shell(group,'continuous styled scalp','hair',44,64,surface,0,tone)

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

# Schoolboy roster: preserve existing six shades and garments, distinguish
# actual hair styling and head silhouette instead of six identical shag wigs.
# Profile variation stays unrelated to the live selected skin pigment.
def fringe(group,direction,spread,high,front_tip,weights=(.14,.15,.13),color='hair'):
 for i in range(3):
  k=i-1;s=direction
  a=(s*(-.25+.16*i),high-.10,-.20)
  b=(s*(-.12+.13*i),high+.05,.20)
  c=(s*(.12+.10*i),high-.12,.46)
  d=(s*(.05+spread*i),front_tip+.033*k,.46-.042*i)
  lock(group,'swept forelock '+str(i),'hair-light' if i==1 else color,[a,b,c,d],weights[i],.055)
def temples(group,length=.25,spread=.52):
 for s in (-1,1):
  lock(group,'soft side hair','hair-shadow',[(s*.42,3.49,-.13),(s*.54,3.43,0),(s*spread,3.26,.17),(s*.50,3.18-length*.20,.06)],.088,.054)
cap('boy-copper',3.34,3.00,.575,3.76,.3,.022)
fringe('boy-copper',-1,.16,3.77,3.29);temples('boy-copper')
# A short compact crop still has an irregular shag fringe; it is not bald.
cap('boy-moss',3.34,3.04,.558,3.72,1.42,.027)
for i in range(4):
 x=-.32+.21*i
 lock('boy-moss','short textured forelock','hair-light' if i==1 else 'hair',[(x,3.61,-.16),(x-.04,3.75,.19),(x+.06,3.50,.48),(x+.04,3.32+.04*(i%2),.46)],.112,.049)
temples('boy-moss',.16)
# Blond sky variant high loose quiff, brushed upward then back.
cap('boy-sky',3.39,3.02,.569,3.78,-.6,.019)
for i in range(3):
 x=-.25+.18*i
 lock('boy-sky','raised quiff sweep','hair-light' if i==1 else 'hair',[(x,3.43,.43),(x+.12,3.84,.30),(x+.22,3.92,-.02),(x+.25,3.72,-.36)],.148,.069)
temples('boy-sky',.12)
# Maroon has soft rounded loose waves across a close scalp.
cap('boy-maroon',3.31,3.02,.575,3.73,.8,.017)
for i in range(4):
 x=-.33+.2*i
 lock('boy-maroon','loose curved wave','hair' if i%2 else 'hair-light',[(x-.05,3.63,-.08),(x-.11,3.78,.24),(x+.13,3.51,.49),(x+.04,3.29+.025*i,.45)],.126,.068)
temples('boy-maroon',.19)
# Teal independent asymmetrical longer side-parted shag.
cap('boy-teal',3.39,2.97,.59,3.77,-1.5,.026)
fringe('boy-teal',1,.17,3.78,3.25,(.16,.16,.14));temples('boy-teal',.42,.57)
for s in (-1,1):
 lock('boy-teal','nape side sweep','hair',[(s*.29,3.51,-.32),(s*.55,3.58,-.43),(s*.57,3.20,-.39),(s*.42,3.08,-.34)],.113,.063)
# Sand's relaxed lightly parted hair with a small center tuft.
cap('boy-sand',3.35,2.99,.57,3.74,.1,.016)
for s in (-1,1):
 for i in range(2):
  lock('boy-sand','short parted side wave','hair-light' if i==0 else 'hair',[(s*.03,3.69,-.10),(s*(.20+.07*i),3.82,.15),(s*(.44+.03*i),3.53,.41),(s*(.34+.10*i),3.31,.38)],.126,.060)
temples('boy-sand',.21)

# Two actual researchers. Gray wardrobed researcher is receding at the
# temples with an asymmetric swept silver rim, not another youthful face.
cap('scientist-gray',3.57,3.01,.553,3.69,.3,.012,.10)
for s in (-1,1):
 for i in range(2):
  lock('scientist-gray','silver side sweep','hair-light' if i==0 else 'hair-shadow',
  [(s*(.3+.07*i),3.55,-.27),(s*.51,3.67,-.13),(s*.56,3.39,.13),(s*.46,3.19,.15)],.099,.052)
# Authored teal researcher's braids: each is a real intertwined set of
# sculpted strands hanging from the nape. Distinct smooth brow silhouette.
cap('scientist-teal',3.39,2.96,.56,3.73,-.8,.016)
fringe('scientist-teal',1,.12,3.71,3.37,(.13,.14,.11))
def braid(group,side,length=.62):
 # Build three continuous flowing overlapping strand tubes. Native
 # head-owner preserves all jaw and turning animations.
 for k in range(3):
  phase=k*math.tau/3
  def sample(t,a):
   u=math.cos(a);f=math.sin(a);r=max(0,math.sin(PI*t))**.45
   angle=phase+6*PI*t
   x=side*(.40+.12*t+.047*math.cos(angle))
   y=3.12-length*t
   z=-.34+.10*t+.037*math.sin(angle)
   return(x+r*.066*u,y,z+r*.064*f)
  shell(group,'interwoven hanging braid','hair-light' if k==0 else 'hair',36,20,sample,0)
for s in (-1,1):braid('scientist-teal',s,.74)

# Nursing variant blue's actual practical rounded jaw-length bob.
cap('nurse-blue',3.40,2.91,.586,3.74,.62,.012)
for s in (-1,1):
 for i in range(2):
  lock('nurse-blue','rounded jaw-length bob','hair-light' if i==0 else 'hair',
   [(s*.15,3.61,.23),(s*.52,3.65,.18),(s*.63,3.22,.29),(s*.53,2.82,.16)],.15,.092)
for s in (-1,1):
 lock('nurse-blue','low round nape curve','hair-shadow',[(s*.25,3.52,-.38),(s*.52,3.36,-.47),(s*.59,2.93,-.40),(s*.49,2.84,-.22)],.143,.07)

def puff(group,side,y0,x0,rad,high,back):
 def sample(t,a):
  u=math.cos(a);f=math.sin(a);r=max(0,math.sin(PI*t))**.58
  # Soft sculpts catch broad highlights along individual grouped curls;
  # no loose particle hair or over-detailed repetitive snowball scalp.
  lobes=math.sin(7*a+3*PI*t)*math.sin(5*a-4*PI*t)
  detail=1+.10*lobes*(.5+.5*math.sin(PI*t))
  return(side*x0+r*rad*u*detail,y0+high*(2*t-1)+r*.028*lobes,back+r*rad*f*detail)
 shell(group,'natural rounded gathered hair','hair',30,36,sample,0)
cap('nurse-deep',3.40,3.04,.554,3.71,.9,.024)
for s in (-1,1):
 puff('nurse-deep',s,3.36,.53,.185,.22,-.25)

# Bronze formal gentleman's mature softly receding side wave.
cap('gentleman-bronze',3.47,3.02,.55,3.73,-.34,.014,.045)
for i in range(4):
 x=-.32+.17*i
 lock('gentleman-bronze','formal brushed side wave','hair-light' if i==0 else 'hair',[(x,3.47,.35),(x-.02,3.69,.36),(x+.12,3.72,.04),(min(.38,x+.12),3.50,-.38)],.105,.048)
temples('gentleman-bronze',.18)
# Hatless deep ranger uses two broad, swept back tied puffs kept lower
# than the nurse's; authentic outdoor silhouette and role palette.
cap('ranger-deep',3.42,3.0,.559,3.74,-.5,.024)
for s in (-1,1):
 puff('ranger-deep',s,3.19,.50,.218,.25,-.40)
 lock('ranger-deep','swept temple strand','hair-shadow',[(s*.15,3.59,.32),(s*.46,3.57,.28),(s*.52,3.31,.18),(s*.46,3.20,.02)],.105,.052)
scene['source']='Native design-specific original everyday hair sculptures, role-palette runtime binding'
(out/'everyday-portraits.json').write_text(json.dumps(dict(schema=1,parts=parts),separators=(',',':'))+'\n',encoding='utf8')
bpy.ops.wm.save_as_mainfile(filepath=str((out/'everyday-portraits.blend').resolve()),compress=True)
print('parts',len(parts),'vertices',sum(len(p['positions'])for p in parts))