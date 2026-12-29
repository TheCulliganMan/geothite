"""Blender 4.5. Pass bungalow|store|lodge <glb> <preview.png> <blend> after --.

The local +Y axis runs north from the threshold at (3, 0). Each house fits
its native 8 by 8 drawing, including the eaves and projecting sills.
"""
import bpy,math,sys
from pathlib import Path
from mathutils import Vector

kind,output,preview,blend=sys.argv[sys.argv.index('--')+1:]
assert kind in ('bungalow','store','lodge')
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
for m in list(bpy.data.materials):bpy.data.materials.remove(m)
scene=bpy.context.scene
model=bpy.data.collections.new(kind.upper()+' | native 8x8');scene.collection.children.link(model)
stage=bpy.data.collections.new('Studio | excluded from model');scene.collection.children.link(stage)
def mat(name,c,metal=0,rough=.5,em=0):
 m=bpy.data.materials.new(name);m.diffuse_color=(*c,1);m.use_nodes=True
 p=m.node_tree.nodes.get('Principled BSDF');p.inputs['Base Color'].default_value=(*c,1)
 p.inputs['Metallic'].default_value=metal;p.inputs['Roughness'].default_value=rough
 if em:p.inputs['Emission Color'].default_value=(*c,1);p.inputs['Emission Strength'].default_value=em
 return m
M={}
for k,c,m,r,e in [
 ('limestone ivory',(.73,.70,.59),0,.71,0),('limestone shadow',(.45,.43,.33),0,.77,0),
 ('plinth basalt',(.14,.18,.20),.05,.65,0),('anodized navy',(.03,.095,.15),.65,.27,0),
 ('brushed stainless',(.48,.55,.56),.87,.26,0),('copper enamel',(.045,.30,.25),.48,.34,0),
 ('copper lighter',(.085,.39,.32),.55,.32,0),('glass blue',(.028,.135,.19),.38,.13,0),
 ('glass skylight',(.045,.19,.27),.41,.15,0),('glass skylight pale',(.13,.31,.37),.35,.13,0),
 ('glass bright',(.09,.27,.34),.29,.16,0),('glass shaded',(.018,.075,.102),.36,.15,0),
 ('rubber gasket',(.018,.024,.026),0,.84,0),('roof mineral',(.12,.15,.16),.02,.86,0),
 ('perforated louver',(.23,.28,.29),.67,.44,0),('letter enamel',(.88,.91,.86),.05,.37,0),
 ('light warm',(.96,.73,.36),.03,.32,2.6),('light cool',(.70,.87,.89),.05,.26,1.5),
 ('brass accent',(.78,.44,.13),.68,.27,0),('cleanroom steel',(.52,.60,.60),.35,.36,0),
 ('cleanroom porcelain',(.78,.81,.77),.1,.52,0),('safety teal',(.024,.43,.36),.08,.48,0),
 ('industrial siding',(.26,.34,.38),.48,.51,0),('circuit blue',(.04,.22,.36),.48,.26,0),
 ('brick terra',(.46,.18,.095),0,.75,0),('brick rose',(.58,.25,.14),0,.78,0),('brick umber',(.34,.13,.085),0,.79,0),
 ('mortar',(.59,.51,.39),0,.9,0),('roof slate',(.12,.20,.22),.1,.62,0),
 ('roof clay',(.34,.105,.052),0,.71,0),('roof copper',(.075,.26,.23),.48,.45,0),
 ('oak warm',(.30,.17,.075),0,.55,0),('woodcream',(.81,.73,.52),0,.62,0),
 ('spruce paint',(.065,.22,.16),0,.58,0),('sandstone',(.65,.48,.29),0,.84,0),
 ('ironwork',(.075,.082,.076),.7,.32,0),('plant leaf',(.11,.29,.09),0,.78,0),
 ('plant second',(.23,.41,.11),0,.74,0),('soil',(.15,.09,.045),0,.92,0),
 ('roof fired red',(.48,.092,.043),0,.72,0),('roof sienna',(.40,.068,.033),0,.78,0),
 ('roof terracotta',(.51,.128,.058),0,.73,0),('roof underfelt',(.125,.032,.021),0,.90,0),
 ('honey oak',(.56,.23,.057),0,.53,0),('chestnut',(.177,.055,.023),0,.65,0),
 ('prairie gold',(.97,.52,.048),0,.58,0),('wild rose',(.89,.072,.105),0,.62,0),
 ('plant shade',(.023,.146,.067),0,.8,0),('cream enamel',(.94,.86,.64),0,.42,0),
 ]:
 M[k]=mat(k,c,m,r,e)
def move(o,c=model):
 for old in list(o.users_collection):old.objects.unlink(o)
 c.objects.link(o)
def finish(o,material,r=0):
 o.data.materials.append(M[material])
 if r:
  b=o.modifiers.new('Machined radius','BEVEL');b.width=r;b.segments=2 if r>.022 else 1
  n=o.modifiers.new('Weighted normals','WEIGHTED_NORMAL');n.keep_sharp=True;n.weight=50
  bpy.context.view_layer.objects.active=o
  for mod in list(o.modifiers):bpy.ops.object.modifier_apply(modifier=mod.name)
 move(o);return o
# Shared mesh primitives: repeated glazing sills, mullions and panels
# use linked Blender data and a single glTF mesh, not hundreds of copies.
CACHE={}
def box(name,x0,x1,y0,y1,z0,z1,material,r=.022):
 p=((x0+x1)/2,(y0+y1)/2,(z0+z1)/2)
 dim=tuple(round(v,5) for v in (x1-x0,y1-y0,z1-z0))
 assert min(dim)>0,(name,dim)
 r=round(min(r,min(dim)*.24),5);key=(dim,material,r)
 if key in CACHE:
  o=bpy.data.objects.new(name,CACHE[key]);o.location=p;model.objects.link(o);return o
 bpy.ops.mesh.primitive_cube_add(size=1,location=p)
 o=bpy.context.object;o.name=name;o.dimensions=dim
 bpy.ops.object.transform_apply(location=False,rotation=False,scale=True);finish(o,material,r);CACHE[key]=o.data
 return o
def cyl(name,r,h,p,material,verts=20,rot=None,rim=.012):
 key=(round(r,5),round(h,5),material,verts,round(rim,5))
 if key in CACHE:
  o=bpy.data.objects.new(name,CACHE[key]);o.location=p;model.objects.link(o)
 else:
  bpy.ops.mesh.primitive_cylinder_add(vertices=verts,radius=r,depth=h,location=p)
  o=bpy.context.object;o.name=name;finish(o,material,rim);CACHE[key]=o.data
 if rot:o.rotation_euler=rot
 return o
def beam(name,a,b,r,material):
 a,b=Vector(a),Vector(b);v=b-a
 o=cyl(name,r,v.length,(a+b)*.5,material,12,rim=0)
 o.rotation_mode='QUATERNION';o.rotation_quaternion=v.to_track_quat('Z','Y');return o
def surface(name,vertices,faces,material):
 data=bpy.data.meshes.new(name);data.from_pydata(vertices,[],faces);data.update()
 o=bpy.data.objects.new(name,data);model.objects.link(o);o.data.materials.append(M[material]);return o
def timber(name,a,b,width,height,material,r=0):
 # Local X follows the beam. Preserve a square section at the rake.
 a,b=Vector(a),Vector(b)
 d=b-a
 o=box(name,-d.length/2,d.length/2,-width/2,width/2,-height/2,height/2,material,r)
 o.location=(a+b)*.5
 o.rotation_euler=(0,-math.atan2(d.z,math.hypot(d.x,d.y)),math.atan2(d.y,d.x))
 return o
def window(a,b,lo,hi,y,idx,transom=True):
 box('Recessed window frame',a,b,y,y+.16,lo,hi,'anodized navy')
 box('Glazing rubber gasket',a+.045,b-.045,y-.025,y+.02,lo+.045,hi-.045,'rubber gasket',.009)
 mid=(a+b)/2;h=lo+(hi-lo)*.69
 for j,(l,r) in enumerate([(a+.066,mid-.033),(mid+.033,b-.066)]):
  if transom:
   box('Insulated pane',l,r,y-.046,y-.016,lo+.065,h-.034,'glass blue' if (idx+j)%3 else 'glass shaded',.006)
   box('Reflective transom',l,r,y-.047,y-.016,h+.034,hi-.065,'glass bright',.006)
  else:box('Cleanroom glazing',l,r,y-.047,y-.016,lo+.065,hi-.065,'glass blue' if (idx+j)%3 else 'glass bright',.006)
  box('Narrow reflection',l+.075,l+.095,y-.051,y-.046,lo+.12,(h if transom else hi)-.11,'circuit blue',0)
 box('Satin mullion',mid-.025,mid+.025,y-.077,y+.015,lo+.035,hi-.035,'brushed stainless',.007)
 if transom:box('Transom rail',a+.052,b-.052,y-.081,y+.015,h-.026,h+.026,'brushed stainless',.007)
 box('Recessed sill',a-.035,b+.035,y-.13,y+.08,lo-.07,lo-.012,'cleanroom steel',.018)
def gable(a,b,front,back,eave,ridge,roof,wall):
 mid=(a+b)/2
 for y,face in [(front,False),(back,True)]:
  v=[(a,y,eave),(b,y,eave),(mid,y,ridge)]
  surface('Gable end',v,[(0,1,2)] if not face else [(2,1,0)],wall)
 for x0,x1,z0,z1 in [(a,mid,eave,ridge),(mid,b,ridge,eave)]:
  v=[(x0,front,z0),(x1,front,z1),(x1,back,z1),(x0,back,z0),(x0,front,z0-.1),(x1,front,z1-.1),(x1,back,z1-.1),(x0,back,z0-.1)]
  surface('Solid pitched roof deck',v,[(0,1,2,3),(7,6,5,4),(0,4,5,1),(1,5,6,2),(2,6,7,3),(3,7,4,0)],roof)
  # Seams run down the pitch from the ridge to the drip edge.
  for j in range(1,13):
   y=front+(back-front)*j/13
   timber('Folded standing seam',(x0,y,z0+.023),(x1,y,z1+.023),.038,.060,roof)
  for y in [front,back]:
   timber('Rake fascia',(x0,y,z0-.066),(x1,y,z1-.066),.123,.18,'woodcream',.012)
   timber('Rake drip cap',(x0,y,z0+.03),(x1,y,z1+.03),.142,.043,roof)
 for x in [a,b]:
  box('Eaves return',x-.052,x+.052,front,back,eave-.18,eave+.02,'oak warm',.012)
 beam('Ridge cap',(mid,front,ridge+.045),(mid,back,ridge+.045),.09,roof)
def base():
 box('Solid fieldstone footing',.035,7.965,.035,7.965,.0,.16,'sandstone')
def steps(c=3):
 for i in range(3):
  box('Welcoming stone threshold step',c-.83,c+.83,.06+i*.14,1.23,.16 if i==0 else .12+i*.12,.24+i*.12,'sandstone',.015)
def entry(y=1.01):
 c=3
 box('Recessed entry door frame',c-.76,c+.76,y,y+.22,.38,2.43,'oak warm')
 box('Real solid wooden entry',c-.64,c+.64,y-.09,y+.04,.42,2.33,'spruce paint')
 box('Glass door upper light',c-.52,c+.52,y-.12,y-.06,1.41,2.20,'glass bright')
 for u in [c-.19,c+.19]:box('Vertical light sash',u-.022,u+.022,y-.14,y-.07,1.43,2.20,'woodcream',.008)
 for z in [1.67,1.96]:box('Horizontal divided light',c-.52,c+.52,y-.14,y-.07,z-.025,z+.025,'woodcream',.008)
 for a,b in [(c-.50,c-.065),(c+.065,c+.50)]:
  box('Raised door panel',a,b,y-.11,y-.085,.58,1.32,'oak warm',.015)
 cyl('Brass lock set',.058,.08,(c+.48,y-.16,1.17),'brass accent',16,(math.pi/2,0,0))
 for x in [c-.75,c+.75]:box('Entry jamb',x-.047,x+.047,y-.15,y+.13,.40,2.42,'woodcream')
 box('Trim door lintel',c-.81,c+.81,y-.16,y+.17,2.34,2.48,'woodcream')
 steps(c)
def clapboard_house():
 # Lap the boards over the next one down, with the leading edge proud
 # of the backing at every corner.
 box('Hewn stone footing',.23,7.77,1.12,7.77,.15,.48,'limestone shadow')
 box('Warm plaster backing',.28,7.72,1.19,7.69,.46,3.27,'limestone ivory',0)
 for x in [.29,7.71]:
  for y in [1.16,7.73]:
   box('Painted corner stile',x-.097,x+.097,y-.096,y+.096,.36,3.22,'cream enamel',.011)
 for i in range(11):
  z=.46+i*.25
  for axis,side,run in [(0,1.20,(.30,7.70)),(0,7.68,(.30,7.70)),
                        (1,.29,(1.15,7.74)),(1,7.71,(1.15,7.74))]:
   sign=1 if side>4 else -1
   edge=side+sign*.060
   v=[(u,d,h) if axis==0 else (d,u,h) for u in run
      for d,h in [(side,z),(edge,z),(side+sign*.018,z+.252)]]
   faces=[(0,3,4,1),(1,4,5,2)]
   if (axis==0)==(sign>0):faces=[tuple(reversed(f)) for f in faces]
   surface('Bevel lap siding',v,faces,'woodcream')
 for x in [.19,7.81]:
  sign=1 if x>4 else -1
  for y in [2.81,5.94]:
   def trim(name,lo,hi,z0,z1,depth,paint):
    a=x+sign*depth
    box(name,min(a,x-sign*.10),max(a,x-sign*.10),y+lo,y+hi,z0,z1,paint,0)
   trim('Side casing',-.71,.71,.99,2.63,.007,'spruce paint')
   trim('Side sash',-.61,.61,1.08,2.55,.035,'glass blue')
   trim('Side sill',-.76,.76,.96,1.05,.11,'oak warm')
   trim('Sash meeting rail',-.64,.64,2.06,2.12,.073,'woodcream')
   trim('Casement stile',-.03,.03,1.06,2.56,.065,'woodcream')
 for x in [1.62,6.38]:
  box('Rear jamb',x-.84,x+.84,7.63,7.79,1.10,2.57,'spruce paint')
  box('Rear casement',x-.76,x+.76,7.79,7.82,1.18,2.48,'glass blue',0)
  box('Rear sill',x-.88,x+.88,7.78,7.92,1.05,1.14,'oak warm',.012)
  box('Rear sash',x-.038,x+.038,7.81,7.87,1.15,2.49,'cream enamel',0)
  box('Rear transom',x-.77,x+.77,7.81,7.86,2.02,2.09,'cream enamel',0)
 for x in [.26,7.74]:
  v=[(x,.94,3.15),(x,7.88,3.15),(x,4.41,5.54)]
  surface('Attic end wall',v,[(0,1,2) if x>4 else (2,1,0)],'woodcream')
  for i in range(5):
   w=.61-.068*i
   box('Louver',x-.055,x+.055,4.41-w,4.41+w,3.84+i*.14,3.92+i*.14,'spruce paint',0)

def clay_pitch(name,corners,rows,seed):
 # Four points run along the eave, then back along the ridge. A dormer
 # pitch ends in a valley, so the courses lengthen toward its peak.
 a,b,c,d=map(Vector,corners)
 if (b-a).cross(d-a).z<0:a,b,c,d=b,a,d,c
 up=Vector((0,0,1))
 surface(name+' deck',[a,b,c,d]+[p-up*.13 for p in (a,b,c,d)],
         [(0,1,2,3),(7,6,5,4),(0,4,5,1),(1,5,6,2),(2,6,7,3),(3,7,4,0)],'roof underfelt')
 # The deck closes the underside. Group the tiles by pigment to avoid a
 # separate node per shingle. Clip the final tile to the sloping valley.
 tiles={paint:([],[]) for paint in ['roof fired red','roof sienna','roof terracotta','roof clay']}
 along=(b-a).normalized()
 origin=min(p.dot(along) for p in (a,b,c,d))
 for row in range(rows):
  l,r=a.lerp(d,row/rows),b.lerp(c,row/rows)
  p,q=a.lerp(d,(row+1)/rows),b.lerp(c,(row+1)/rows)
  def span(left,right,u):
   width=(right-left).length
   lo=min(width,max(0,u-left.dot(along)))
   hi=max(0,min(width,u+.55-left.dot(along)))
   return left+along*lo,left+along*hi
  for j in range(-1,math.ceil(max((r-l).length,(q-p).length)/.56)+1):
   u=origin+(j+.5*(row%2))*.56
   x,y=span(l,r,u)
   w,z=span(p,q,u)
   if (y-x).length<.006 and (z-w).length<.006:continue
   variant=(j*17+row*7+j*row*3+seed)%13
   paint=('roof sienna' if variant<2 else 'roof terracotta' if variant<5
          else 'roof clay' if variant==5 else 'roof fired red')
   v,f=tiles[paint]
   k=len(v)
   lip=.051+.004*(variant%3)
   v.extend([x+up*lip,y+up*lip,z+up*.009,w+up*.009,x,y])
   if (x-y).length>.005:
    f.extend([(k,k+4,k+5,k+1),(k,k+1,k+2)])
   if (w-z).length>.005:f.append((k,k+2,k+3))
   f.extend([(k+1,k+5,k+2),(k+4,k,k+3)])
 for paint,(v,f) in tiles.items():
  if f:surface(name+' overlapping clay tiles',v,f,paint)

def house_roofs():
 for y in [.94,7.88]:
  clay_pitch('Main',[(.09,y,3.17),(7.91,y,3.17),(7.91,4.41,5.56),(.09,4.41,5.56)],10,4)
  for x in [.12,7.88]:
   timber('Painted bargeboard',(x,y,3.125),(x,4.41,5.515),.132,.212,'cream enamel',.012)
  box('Drip fascia',.10,7.90,y-.05,y+.05,2.98,3.16,'chestnut',.01)
 beam('Capped ridge',(.065,4.41,5.585),(7.935,4.41,5.585),.115,'roof clay')
 # Cross gable over the front door and smaller, glazed sleeping dormer.
 def valley(h):return .94+(h-3.17)*3.47/2.39
 for center,half,front,eave,peak,count in [(3.,2.61,.53,3.27,5.46,8),(6.64,1.06,1.06,4.06,4.97,4)]:
  face=front+.20
  wall='woodcream' if center==3 else 'spruce paint'
  box('Dormer apron',center-half+.15,center+half-.15,face,valley(eave)+.04,
      3.00,eave-.038,wall,0)
  surface('Projecting gable',[(center-half,face,eave-.058),(center+half,face,eave-.058),
          (center,face,peak-.058)],[(0,1,2)],wall)
  for sign in [-1,1]:
   x=center+sign*half
   clay_pitch('Cross gable',[(x,front,eave),(x,valley(eave)+.04,eave),
               (center,valley(peak)+.04,peak),(center,front,peak)],count,sign)
   timber('Gable rake',(x,front,eave-.075),(center,front,peak-.075),.128,.19,'cream enamel',.012)
   timber('Copper drip',(x,front-.024,eave+.027),(center,front-.024,peak+.027),.15,.047,'roof clay')
   beam('Valley flashing',(x,valley(eave),eave+.052),(center,valley(peak),peak+.052),.047,'copper enamel')
  beam('Glazed ridge tile',(center,front-.06,peak+.035),(center,valley(peak),peak+.035),.089,'roof clay')
 box('Gable tie beam',.45,5.55,.59,.90,2.98,3.18,'chestnut')
 box('Painted apron molding',.47,5.53,.535,.62,3.11,3.19,'cream enamel',.012)
 for x in [.64,1.68,4.32,5.36]:
  timber('Projecting corbel',(x,1.16,2.65),(x,.66,3.07),.112,.116,'oak warm',.01)
 window(5.87,7.41,3.53,4.035,1.19,3,False)
 box('Loft header',5.8,7.48,1.095,1.25,4.02,4.11,'cream enamel',.01)
 for x in [6.24,7.04]:
  box('Loft sash',x-.023,x+.023,1.10,1.2,3.58,4.02,'woodcream',0)
 # Mortared chimney goes through the north slope. Brick caps shelter a pair of flues.
 box('Chimney core',6.16,6.85,5.61,6.20,3.24,5.89,'mortar',0)
 for j in range(7):
  h=4.48+j*.20
  box('Kiln brick course',6.138,6.872,5.588,6.222,h,h+.178,'brick terra' if j%3 else 'brick umber',.009)
 box('Chimney crown',6.05,6.96,5.50,6.31,5.86,6.01,'limestone ivory')
 for x in [6.32,6.69]:
  cyl('Clay chimney pot',.141,.29,(x,5.91,6.14),'brick terra',10,rim=0)
  cyl('Flared pot collar',.17,.09,(x,5.91,6.29),'brick rose',10,rim=0)
  cyl('Flue opening',.116,.015,(x,5.91,6.335),'rubber gasket',10,rim=0)

def sunburst():
 # The sun on the Winona drawing is a brass rosette above the door.
 for i in range(12):
  a=i*math.pi/6
  s,c=math.sin(a),math.cos(a)
  def ray(u,v,depth):return (3+u*c-v*s,depth,4.06+u*s+v*c)
  radius=.72 if i%3==0 else .56
  surface('Raised gilt ray',[ray(.25,0,.67),ray(.38,-.084,.72),ray(radius,0,.73),
          ray(.38,.084,.72),ray(.37,0,.587)],[(0,1,4),(1,2,4),(2,3,4),(3,0,4),(3,2,1,0)],'honey oak')
 for r,y,paint in [(.34,.69,'chestnut'),(.301,.629,'brass accent'),(.237,.571,'cream enamel'),
                   (.17,.532,'spruce paint'),(.095,.493,'prairie gold')]:
  cyl('Sun medallion',r,.097,(3,y,4.06),paint,20,(math.pi/2,0,0),0)
 for sign in [-1,1]:
  timber('Gable strut',(3+sign*.65,.684,3.14),(3+sign*1.32,.684,4.19),.11,.095,'oak warm')
  for dx in [1.49,1.72,1.95]:
   x=3+sign*dx
   box('Gable fretwork',x-.029,x+.029,.667,.76,3.17,5.27-dx*.84,'honey oak',0)

def garden_box(a,b,count):
 # Shaded clusters behind alternating flowers. Each cupped petal and
 # folded leaf has a real underside when seen from the pavement.
 box('Window box',a,b,.405,.98,.36,.73,'spruce paint',.015)
 for x in [a+.12,b-.12]:
  box('Cedar foot',x-.083,x+.083,.47,1.18,.16,.42,'oak warm',.008)
 for h in [.39,.70]:
  box('Cedar binding',a-.03,b+.03,.367,.995,h,h+.058,'honey oak',.009)
 box('Dark soil',a+.04,b-.04,.426,.948,.751,.77,'soil',0)
 for i in range(count):
  x=a+(b-a)*(i+.5)/count
  y=.66+.067*math.sin(5*i)
  z=.99+.078*math.cos(4*i)
  for j in range(6):
   angle=math.tau*j/6+.67*i
   tip=Vector((math.cos(angle)*.255,math.sin(angle)*.289,.16+.066*math.sin(2*j+i)))
   origin=Vector((x,y,.754))
   mid=origin+tip*.62
   wing=Vector((-tip.y,tip.x,0))*.34
   surface('Folded foliage',[origin,mid+wing,origin+tip,mid-wing,mid+Vector((0,0,.10))],
           [(1,0,4),(2,1,4),(3,2,4),(0,3,4),(0,1,2),(0,2,3)],
           ['plant shade','plant leaf','plant second'][(j*5+i)%3])
  center=Vector((x,y-.042,z))
  normal=Vector((.24*math.sin(i),-.70,.72)).normalized()
  u=normal.cross(Vector((0,0,1))).normalized()
  v=normal.cross(u)
  verts=[center,center-normal*.069]
  faces=[]
  for j in range(10):
   angle=math.tau*j/10+i
   r=.132 if j%2 else .066
   verts.append(center+(u*math.cos(angle)+v*math.sin(angle))*r+normal*r*.31)
   k=j+2
   n=(j+1)%10+2
   faces.extend([(0,k,n),(1,n,k)])
  surface('Prairie bloom',verts,faces,['wild rose','prairie gold','cream enamel'][i%3])
  bud=cyl('Pollen',.049,.055,center+normal*.022,'prairie gold' if i%3!=1 else 'chestnut',7,rim=0)
  bud.rotation_mode='QUATERNION';bud.rotation_quaternion=normal.to_track_quat('Z','Y')
  timber('Stalk',(x,y,.75),center,.027,.029,'plant leaf')

def bungalow():
 base()
 clapboard_house()
 house_roofs()
 sunburst()
 # A timber portico stays clear of both cells at the original threshold.
 steps()
 box('Door jamb',2.16,3.84,.957,1.22,.38,2.63,'chestnut')
 box('Honey oak door',2.33,3.67,.909,1.01,.47,2.53,'honey oak')
 for x in [2.67,3.33]:
  for low,high in [(.60,1.17),(1.27,1.53)]:
   box('Raised field',x-.25,x+.25,.863,.922,low,high,'oak warm',.015)
   box('Panel bevel',x-.207,x+.207,.853,.869,low+.05,high-.05,'honey oak',.012)
 box('Fanlight',2.43,3.57,.874,.94,1.70,2.415,'glass bright',.007)
 for x in [2.72,3.28]:
  box('Upper light bars',x-.02,x+.02,.841,.92,1.66,2.44,'cream enamel',0)
 box('Upper light rail',2.39,3.61,.837,.92,2.099,2.14,'cream enamel',0)
 box('Escutcheon',3.51,3.63,.806,.91,1.20,1.52,'chestnut',.01)
 cyl('Brass knob',.074,.12,(3.57,.779,1.41),'brass accent',12,(math.pi/2,0,0))
 box('Canopy',1.77,4.23,.174,1.22,2.65,2.80,'copper enamel')
 box('Apron',1.81,4.19,.146,.39,2.51,2.72,'spruce paint')
 box('Brass drip',1.75,4.25,.118,.23,2.714,2.788,'brass accent',.013)
 for x in [1.88,4.12]:
  box('Limestone plinth',x-.187,x+.187,.16,.61,.16,.71,'sandstone')
  box('Capstone',x-.20,x+.20,.138,.63,.67,.775,'limestone ivory')
  box('Column',x-.11,x+.11,.248,.483,.76,2.64,'spruce paint',.015)
  for h in [.81,2.40]:
   box('Gilt collar',x-.141,x+.141,.219,.52,h,h+.059,'brass accent',.008)
  box('Capital',x-.177,x+.177,.20,.55,2.45,2.57,'woodcream',.012)
  timber('Bracket',(x,.39,2.085),(x,.99,2.63),.12,.108,'spruce paint')
  box('Lamp housing',x-.114,x+.114,.076,.291,1.67,1.988,'ironwork',.01)
  box('Amber glass',x-.089,x+.089,.049,.082,1.713,1.941,'light warm',.008)
  box('Lamp crown',x-.142,x+.142,.037,.301,1.96,2.035,'copper enamel',.012)
 for a,b in [(.461,1.567),(4.51,7.49)]:
  window(a,b,1.08,2.62,1.027,1)
  box('Carved lintel',a-.07,b+.07,.864,1.165,2.576,2.71,'spruce paint',.012)
  for x in [a,b]:
   box('Sash jamb',x-.045,x+.045,.890,1.151,1.005,2.65,'spruce paint',.01)
  for i in range(1,6,2):
   x=a+(b-a)*i/6
   box('Leaded light',x-.019,x+.019,.938,.998,2.14,2.58,'brass accent',0)
 garden_box(.29,1.54,4)
 garden_box(4.54,7.62,10)

def store():
 base()
 box('Street shop masonry body',.24,7.76,.86,7.74,.15,4.37,'brick umber',0)
 box('Dressed foundation',.15,7.85,.77,7.83,.14,.36,'limestone shadow',.014)

 # Walk the four walls counterclockwise. Depth is positive out from the wall.
 def point(wall,u,d,z):
  x,y=((u,.86-d),(7.76+d,u),(8-u,7.74+d),(.24-d,8.60-u))[wall]
  return (x,y,z)
 def trim(wall,name,a,b,d0,d1,lo,hi,material):
  x,y,_=point(wall,a,d0,lo);xx,yy,_=point(wall,b,d1,hi)
  return box(name,min(x,xx),max(x,xx),min(y,yy),max(y,yy),lo,hi,material,0)
 for wall in range(4):
  # The core closes the back of every brick. Four sloping edges meet the
  # recessed joints, with one mesh per wall and no buried rear triangles.
  left,right=(.86,7.74) if wall%2 else (.24,7.76)
  pitch=(right-left)/(11 if wall%2 else 12)
  vertices=[];faces=[];colors=[]
  for row in range(8 if wall==0 else 0,14):
   z=.32+.28*row
   for j in range(-1,12):
    start=left+(j+.5*(row%2))*pitch
    a=max(left,start)+.008;b=min(right,start+pitch)-.008
    if b-a<.08:continue
    seed=(row*7+j*11+wall*5+row*j*3)%17
    depth=.028+.003*(seed%4)
    k=len(vertices)
    for d,t in [(-.006,0),(depth,.013)]:
     for u,h in [(a+t,z+t),(b-t,z+t),(b-t,z+.265-t),(a+t,z+.265-t)]:
      vertices.append(point(wall,u,d,h))
    faces.append((k+4,k+5,k+6,k+7))
    for n in range(4):
     m=(n+1)%4
     faces.append((k+n,k+m,k+4+m,k+4+n))
    colors.extend([1 if seed<3 else 2 if seed==12 else 0]*5)
  bond=surface('Running bond | kiln variation',vertices,faces,'brick terra')
  for material in ['brick rose','brick umber']:bond.data.materials.append(M[material])
  for face,color in zip(bond.data.polygons,colors):face.material_index=color
  if wall==0:continue
  trim(wall,'String course',left,right,-.01,.086,2.61,2.72,'sandstone')
  for i,c in enumerate([1.72,4.30,6.88] if wall%2 else [1.40,4.,6.60]):
   for lo,hi in [(.83,2.13),(2.97,4.01)]:
    trim(wall,'Return sash casing',c-.54,c+.54,.012,.09,lo,hi,'woodcream')
    trim(wall,'Return glazing',c-.47,c+.47,.078,.108,lo+.07,hi-.07,
         'glass shaded' if (wall+i)%3==0 else 'glass blue')
    trim(wall,'Meeting rail',c-.49,c+.49,.096,.128,hi-.43,hi-.38,'spruce paint')
    trim(wall,'Sash bar',c-.022,c+.022,.093,.119,lo+.05,hi-.05,'woodcream')
    trim(wall,'Cut stone lintel',c-.63,c+.63,.014,.152,hi-.01,hi+.12,'sandstone')
    trim(wall,'Slab sill',c-.60,c+.60,.01,.166,lo-.09,lo+.01,'limestone ivory')
 for x in [.53,7.47]:
  cyl('Rear copper downpipe',.056,4.24,(x,7.867,2.42),'copper enamel',10,rim=0)
  for z in [.54,2.65,4.28]:
   box('Downpipe strap',x-.08,x+.08,7.73,7.94,z,z+.05,'ironwork',0)
  box('Rainwater hopper',x-.15,x+.15,7.70,7.96,4.43,4.69,'roof copper',.012)

 # Closed extrusions from a counterclockwise elevation.
 def relief(name,path,front,back,material):
  n=len(path)
  vertices=[(x,y,z) for y in (front,back) for x,z in path]
  faces=[tuple(range(n)),tuple(reversed(range(n,2*n)))]
  for i in range(n):
   j=(i+1)%n
   faces.append((i,i+n,j+n,j))
  return surface(name,vertices,faces,material)

 # Leave the native Mankato pennant a solid central pier. Its suspension
 # bar spans x 3.90..4.70 and embeds into the pier at depth .66.
 box('Pennant pier',3.91,4.69,.62,.92,2.59,4.33,'brick terra',.016)
 box('Pennant pier capital',3.86,4.74,.55,.90,4.10,4.27,'sandstone',.016)
 box('Continuous limestone sill course',.13,7.87,.603,.95,2.74,2.87,'sandstone',.012)
 for i,c in enumerate([1.10,2.95,5.36,6.96]):
  def arch(theta,r,h):
   return (c+r*math.cos(theta),3.68+h*math.sin(theta))
  crown=[arch(j*math.pi/12,.548,.385) for j in range(13)]
  relief('Arched oak frame',[(c-.548,2.91),(c+.548,2.91)]+crown,.694,.90,'oak warm')
  relief('Fanlight',[arch(j*math.pi/12,.486,.316) for j in range(13)],.665,.71,'glass bright')
  for j in range(9):
   a=j*math.pi/9+.012;b=(j+1)*math.pi/9-.012
   h=.57 if j==4 else .51
   stone=[arch(a,.52,.36),arch(a,.69,h),arch(b,.69,h),arch(b,.52,.36)]
   relief('Dressed arch stone',stone,.559 if j==4 else .602,.88,
          'limestone ivory' if j==4 else 'sandstone')
  for j in [-1,1]:
   x=c+j*.508
   box('Stone arch springer',x-.061,x+.061,.627,.88,2.91,3.70,'sandstone',0)
   x=c+j*.228
   box('Upper sash glass',x-.205,x+.205,.653,.70,2.98,3.64,
       'glass blue' if (i+j)%3 else 'glass shaded',0)
  box('Upper central muntin',c-.024,c+.024,.618,.706,2.94,4.02,'woodcream',0)
  box('Fanlight rail',c-.535,c+.535,.609,.705,3.637,3.70,'woodcream',0)
  box('Projecting window sill',c-.63,c+.63,.49,.86,2.86,2.94,'limestone ivory',.013)

 # Two projecting display bays flank the working door at x=3.
 box('Paneled storefront backing',.22,7.78,.655,.92,.15,2.73,'spruce paint',0)
 for a,b in [(.43,1.89),(4.11,5.76),(5.98,7.57)]:
  window(a,b,.58,2.29,.515,2,True)
  # Shallow, covered display with wrapped parcels. Keep the glazed upper
  # sash visible. The parcel rail sits wholly behind the front columns.
  box('Display shelf',a+.02,b-.02,.196,.49,.582,.665,'honey oak',.009)
  box('Brass shelf rail',a+.02,b-.02,.185,.223,.648,.72,'brass accent',.007)
  for j in range(4):
   x=a+(b-a)*(j+.5)/4
   index=(j+int(a*3))%4
   w=[.138,.127,.142,.153][index]
   h=[.975,1.128,.889,1.038][index]
   paint=['honey oak','circuit blue','wild rose','spruce paint'][index]
   box('Wrapped parcel',x-w,x+w,.231,.437,.664,h,paint,.008)
   box('Parcel lid',x-w-.01,x+w+.01,.219,.448,h-.058,h+.017,paint,0)
   box('Cotton tape',x-.023,x+.023,.21,.451,.668,h+.021,'cream enamel',0)
   box('Parcel seal',x-w+.045,x+w-.045,.197,.229,h-.16,h-.107,'prairie gold',0)
  box('Oak stall riser',a,b,.486,.70,.19,.54,'oak warm',.012)
  for x in [a+.25*(b-a),a+.75*(b-a)]:
   w=(b-a)*.213
   box('Raised shop panel',x-w,x+w,.46,.51,.24,.47,'spruce paint',.01)
 steps()
 box('Shop entry casing',2.18,3.82,.495,.69,.41,2.403,'woodcream',.012)
 box('Shop entry',2.27,3.73,.422,.56,.465,2.33,'spruce paint')
 for x in [2.685,3.315]:
  box('Door glazing',x-.274,x+.274,.38,.434,.914,2.238,'glass blue',.009)
  box('Kick plate',x-.274,x+.274,.383,.43,.559,.819,'brass accent',.01)
  box('Upper sash rail',x-.285,x+.285,.36,.44,1.872,1.925,'woodcream',0)
  box('Fanlight stile',x-.02,x+.02,.351,.44,1.916,2.251,'woodcream',0)
 for z in [1.201,1.64]:
  cyl('Pull standoff',.042,.15,(3.622,.315,z),'brass accent',8,(math.pi/2,0,0),0)
 cyl('Polished pull',.035,.50,(3.622,.243,1.425),'brass accent',10,rim=0)
 for x in [.32,2.01,3.99,5.87,7.68]:
  box('Cast iron shop column',x-.082,x+.082,.396,.78,.15,2.44,'spruce paint',.012)
  box('Gilded flute',x-.023,x+.023,.375,.412,.51,2.09,'brass accent',0)
  box('Column foot',x-.107,x+.107,.356,.73,.14,.44,'plinth basalt',.014)
  box('Column capital',x-.105,x+.105,.366,.74,2.23,2.40,'brass accent',.012)
 box('Storefront fascia',.17,7.83,.452,.93,2.37,2.71,'spruce paint',.014)
 box('Gilt fascia molding',.18,7.82,.408,.49,2.64,2.69,'brass accent',.007)
 # The renderer places the actual illustrated emblem at y=.14, z=2.43..2.77.
 box('Brass shop plaque',2.49,3.51,.185,.57,2.345,2.855,'brass accent',.018)
 box('Inset enamel for native emblem',2.56,3.44,.159,.23,2.393,2.807,'spruce paint',.009)

 def canvas(a,b,stripes):
  # One shared, closed skin rolls over the rail and back underneath. Four
  # spans in each stripe describe a sewn scallop without internal end caps.
  vertices=[];faces=[];colors=[]
  for j in range(4*stripes+1):
   x=a+(b-a)*j/(4*stripes)
   hem=2.116-.109*math.sin((j%4)*math.pi/4)
   profile=[(.53,2.586),(.31,2.503),(.14,2.357),(.062,2.235),(.051,hem),
            (.081,hem),(.092,2.221),(.164,2.336),(.325,2.475),(.53,2.55)]
   k=len(vertices);n=len(profile)
   vertices.extend((x,y,z) for y,z in profile)
   if j==0:
    faces.append(tuple(reversed(range(n))));colors.append(0)
    continue
   for i in range(n):
    m=(i+1)%n
    faces.append((k-n+i,k-n+m,k+m,k+i))
    colors.append(((j-1)//4)%2)
  faces.append(tuple(range(k,k+n)));colors.append(0)
  shade=surface('Scalloped canvas | rolled hem',vertices,faces,'spruce paint')
  shade.data.materials.append(M['woodcream'])
  for face,color in zip(shade.data.polygons,colors):face.material_index=color
  cyl('Awning crossbar',.031,b-a+.04,((a+b)/2,.111,2.216),'ironwork',10,(0,math.pi/2,0),0)
  for x in [a+.066,b-.066]:
   beam('Folding awning brace',(x,.445,1.84),(x,.111,2.216),.023,'ironwork')
 canvas(.25,2.078,5)
 canvas(3.922,7.75,9)

 # Pressed cornice with dentils, a stepped parapet and a copper roof lantern.
 box('Stone wall cap',.124,7.876,.644,7.837,4.198,4.356,'sandstone',.016)
 box('Cornice shadow',.19,7.81,.543,.89,4.23,4.451,'brick umber',0)
 for j in range(20):
  x=.39+j*.38
  box('Limestone dentil',x-.091,x+.091,.441,.614,4.263,4.456,'limestone ivory',0)
 box('Pressed copper crown',.09,7.91,.361,.98,4.432,4.543,'roof copper',.019)
 box('Roof membrane',.23,7.77,.809,7.79,4.33,4.43,'roof mineral',0)
 for x in [.225,7.775]:
  box('Parapet return',x-.10,x+.10,.78,7.82,4.341,4.755,'brick terra',0)
  box('Return coping',x-.145,x+.145,.69,7.87,4.732,4.847,'sandstone',.013)
 box('Alley parapet',.292,7.708,7.57,7.81,4.322,4.751,'brick terra',0)
 box('Alley coping',.25,7.75,7.54,7.86,4.731,4.854,'sandstone',.012)
 box('Front parapet',.14,7.86,.59,1.03,4.344,4.789,'brick terra',.01)
 for a,b,h in [(.081,2.007,4.78),(1.97,6.03,5.014),(5.993,7.919,4.78)]:
  if h>5:box('Stepped crest',a,b,.539,1.086,4.624,h,'brick rose',.017)
  box('Projecting crest coping',a-.04,b+.04,.478,1.132,h-.013,h+.10,'sandstone',.016)
 box('Raised keystone',3.73,4.27,.475,1.11,4.589,5.16,'sandstone',.015)
 box('Keystone cap',3.66,4.34,.42,1.15,5.138,5.231,'limestone ivory',.013)
 for y in [1.83,3.46,5.09,6.72]:
  box('Membrane expansion seam',.31,7.69,y,y+.038,4.415,4.453,'ironwork',0)
 box('Daylight lantern curb',2.48,5.52,2.83,5.63,4.408,4.631,'limestone shadow',.017)
 relief('Copper lantern',[ (2.56,4.60),(5.44,4.60),(5.44,4.71),(4,5.25),(2.56,4.71)],
        2.91,5.55,'roof copper')
 for side in [-1,1]:
  x=4+side*.72
  for j in range(5):
   y=2.975+j*.51
   pane=box('Inclined skylight',x-.716,x+.716,y,y+.455,4.961,5.019,
            'glass skylight' if j%3==0 else 'glass skylight pale',.009)
   pane.rotation_euler.y=side*math.atan(.54/1.44)
 box('Lantern ridge',3.942,4.058,2.88,5.58,5.203,5.303,'copper lighter',.016)
 for x,y in [(1.24,6.31),(6.74,2.07)]:
  box('Vent flashing',x-.267,x+.267,y-.267,y+.267,4.405,4.491,'roof copper',0)
  cyl('Copper exhaust',.12,.57,(x,y,4.731),'copper enamel',12,rim=0)
  cyl('Exhaust rain cap',.20,.08,(x,y,5.04),'roof copper',12,rim=.009)
def lodge():
 base()
 def brace(name,y,x0,z0,x1,z1,width,depth,material='oak warm'):
  timber(name,(x0,y,z0),(x1,y,z1),depth,width,material)

 # Stagger by half a log at each saddle-notched corner. The lighter
 # core shows only through the joints between the round logs.
 box('Lodge stone foundation',.18,7.82,1.13,7.78,.15,.56,'limestone shadow')
 box('Lime chinking',.26,7.74,1.22,7.68,.52,3.30,'sandstone',0)
 for row in range(8):
  z=.65+row*.34
  for y in (1.30,7.60):
   cyl('Cross-wall cedar log',.16,7.78,(4,y,z),'oak warm',8,(0,math.pi/2,0),0)
  for x in (.35,7.65):
   cyl('Long-wall cedar log',.16,6.82,(x,4.47,z+.17),'oak warm',8,(math.pi/2,0,0),0)
   cyl('Sawn log end',.143,.026,(x,1.055,z+.17),'sandstone',8,(math.pi/2,0,0),0)
 for x in (.32,7.68):
  box('Bearing plate under rafters',x-.12,x+.12,.32,7.79,3.04,3.34,'oak warm',0)
 gable(.14,7.86,.36,7.80,3.34,5.78,'roof slate','spruce paint')

 # Carry the main roof out over the porch. The three threshold treads
 # centred on x=3 rise between separate left and right decks.
 box('Covered porch soffit',.22,7.78,.33,1.45,3.22,3.34,'oak warm',0)
 box('Porch tie beam',.19,7.81,.18,.56,3.01,3.33,'oak warm')
 box('Copper drip edge',.18,7.82,.14,.27,3.28,3.38,'roof copper',0)
 entry(1.07)
 for a,b in ((.24,2.19),(3.81,7.76)):
  box('Porch stone bearing',a,b,.16,1.30,.15,.36,'limestone shadow',0)
  box('Porch deck nosing',a,b,.085,1.29,.35,.43,'oak warm',.012)
 for x,d in ((.51,1),(1.96,-1),(4.04,1),(7.49,-1)):
  box('Fieldstone pier',x-.17,x+.17,.15,.55,.42,.81,'sandstone',.016)
  box('Post shoe',x-.13,x+.13,.21,.49,.80,.90,'ironwork',0)
  box('Hewn porch upright',x-.104,x+.104,.24,.46,.86,3.06,'oak warm',0)
  box('Tie beam saddle',x-.16,x+.16,.19,.51,2.88,3.05,'woodcream',0)
  brace('Knee brace',.35,x,2.35,x+.59*d,3.06,.14,.16,'woodcream')
  cyl('Through bolt',.05,.043,(x,.17,2.96),'brass accent',8,(math.pi/2,0,0),0)
 for a,b in ((.51,1.96),(4.04,5.765),(5.765,7.49)):
  brace('Crossed railing',.31,a,.76,b,1.22,.075,.074)
  brace('Crossed railing',.38,a,1.22,b,.76,.075,.074)
  box('Handrail',a,b,.24,.46,1.19,1.28,'woodcream',0)
 box('Rail centre post',5.70,5.83,.27,.43,.42,1.24,'oak warm',0)
 for a,b in ((.69,1.76),(4.31,5.70),(5.83,7.22)):
  window(a,b,1.36,2.68,1.055,1,False)
 for x in (2.34,3.66):
  cyl('Lantern suspension rod',.021,.39,(x,.35,2.84),'ironwork',8,rim=0)
  box('Lantern cap',x-.156,x+.156,.20,.50,2.61,2.70,'ironwork',0)
  box('Amber porch glass',x-.109,x+.109,.24,.46,2.36,2.62,'light warm',.012)
  box('Lantern brass foot',x-.13,x+.13,.22,.48,2.30,2.37,'brass accent',0)

 # Five-sided loft light between two principal rafters.
 outline=[(2.40,3.48),(5.60,3.48),(5.60,4.32),(4,5.33),(2.40,4.32)]
 sides=[(i,i+5,(i+1)%5+5,(i+1)%5) for i in range(5)]
 surface('Loft picture glass',[(x,y,z) for y in (.29,.40) for x,z in outline],
         [(0,1,2,3,4),(9,8,7,6,5)]+sides,'glass bright')
 box('Loft sill',2.26,5.74,.15,.41,3.34,3.54,'woodcream',0)
 for x in (2.40,3.20,4.,4.80,5.60):
  half=.073 if x in (2.40,4.,5.60) else .033
  box('Loft window post',x-half,x+half,.19,.36,3.49,5.34-.63*abs(x-4),'oak warm',0)
 box('Loft transom rail',2.40,5.60,.18,.32,4.11,4.18,'oak warm',0)
 for sign in (-1,1):
  brace('Principal rafter',.255,4,5.37,4+sign*3.18,3.36,.135,.19,'woodcream')
  brace('Truss strut',.29,4+sign*1.60,3.34,4+sign*2.29,3.95,.13,.16)
  brace('Rear gable brace',7.84,4,3.36,4+sign*2.11,4.25,.13,.14)
 box('Rear tie beam',.23,7.77,7.61,7.88,3.11,3.40,'oak warm',0)
 box('Rear king post',3.91,4.09,7.75,7.92,3.35,5.67,'oak warm',0)

 # The casings run back into the logs on the returns and garden elevation.
 def opening(name,side,a,b,c,d,lo,hi,material):
  x0,x1=(8-b,8-a) if side else (a,b)
  box(name,x0,x1,c,d,lo,hi,material,0)
 for side in (0,1):
  for y in (2.93,5.95):
   opening('Side window casing',side,.155,.34,y-.75,y+.75,1.08,2.57,'woodcream')
   opening('Side insulated glass',side,.117,.18,y-.66,y+.66,1.17,2.48,'glass blue')
   opening('Side mullion',side,.089,.14,y-.036,y+.036,1.15,2.50,'woodcream')
   opening('Side transom',side,.081,.14,y-.68,y+.68,2.02,2.09,'woodcream')
   opening('Projecting sill',side,.047,.28,y-.81,y+.81,1.00,1.12,'oak warm')
 for x in (1.76,4.,6.24):
  box('Rear sash surround',x-.82,x+.82,7.61,7.81,1.13,2.60,'woodcream',0)
  box('Rear glazing',x-.73,x+.73,7.79,7.85,1.22,2.51,'glass blue',0)
  box('Rear mullion',x-.04,x+.04,7.84,7.89,1.20,2.53,'woodcream',0)
  box('Rear sill',x-.87,x+.87,7.64,7.93,1.05,1.16,'oak warm',0)

 # The stack bears on the foundation and pierces the sloping roof.
 box('Masonry flue core',5.97,6.79,5.17,6.07,.53,5.91,'mortar',0)
 for row in range(7):
  z=4.12+row*.25
  joint=6.24 if row%2 else 6.52
  for a,b,stone in ((5.92,joint-.009,'limestone shadow'),(joint+.009,6.84,'sandstone')):
   box('Split-face chimney course',a,b,5.12,6.12,z,z+.234,stone,0)
 box('Chimney capstone',5.84,6.92,5.04,6.20,5.85,6.03,'limestone ivory',.018)
 for x in (6.16,6.60):
  cyl('Terracotta chimney pot',.153,.31,(x,5.62,6.17),'brick terra',10,rim=0)
  cyl('Flared pot rim',.182,.09,(x,5.62,6.32),'brick umber',10,rim=0)
  cyl('Flue opening',.126,.013,(x,5.62,6.362),'rubber gasket',10,rim=0)

def map_joinery():
 # Lay out grain in the member's local space, before the linked mesh is
 # rotated into a brace, a horizontal log, or a vertical porch post.
 for key in ['oak warm','honey oak','chestnut']:
  M[key].name='timber '+key
 for mesh in {o.data for o in model.objects}:
  if not mesh.materials[0].name.startswith('timber '):continue
  layer=mesh.uv_layers.active or mesh.uv_layers.new()
  low=[min(v.co[i] for v in mesh.vertices) for i in range(3)]
  high=[max(v.co[i] for v in mesh.vertices) for i in range(3)]
  along=max(range(3),key=lambda i:high[i]-low[i])
  a,b=(along+1)%3,(along+2)%3
  for i,loop in enumerate(mesh.loops):
   p=mesh.vertices[loop.vertex_index].co
   # A continuous cross-section projection keeps adjacent bevels joined.
   # Blender's glTF exporter reverses V. One UV unit is one source cell.
   layer.data[i].uv=(p[a]-low[a]+.75*(p[b]-low[b]),1-(p[along]-low[along]))

{'bungalow':bungalow,'store':store,'lodge':lodge}[kind]()
map_joinery()
bpy.ops.object.select_all(action='DESELECT')
for o in model.objects:o.select_set(True)
bpy.context.view_layer.objects.active=next(iter(model.objects))
bpy.ops.export_scene.gltf(filepath=output,use_selection=True,export_format='GLB',export_yup=True,
 export_apply=False,export_materials='EXPORT',export_animations=False)
# Actual authoring preview follows the same camera/stage as Mobility Lab.
ground=mat('Studio backdrop',(.34,.39,.42),0,.9)
bpy.ops.mesh.primitive_plane_add(size=100,location=(4,4,-.02))
o=bpy.context.object;move(o,stage);o.data.materials.append(ground)
def point_at(o,p):o.rotation_euler=(Vector(p)-o.location).to_track_quat('-Z','Y').to_euler()
bpy.ops.object.camera_add(location=(16,-24,15))
cam=bpy.context.object;move(cam,stage);point_at(cam,(4,3.6,2.71));cam.data.type='ORTHO';cam.data.ortho_scale=13.25;scene.camera=cam
for pos,power,size,col in [((-4,-7,15),3400,5,(1,.83,.65)),((16,-1,11),1750,9,(.63,.81,1)),((6,12,12),2400,6,(1,.92,.78))]:
 bpy.ops.object.light_add(type='AREA',location=pos);l=bpy.context.object;move(l,stage)
 l.data.energy=power;l.data.shape='DISK';l.data.size=size;l.data.color=col;point_at(l,(4,4,2))
scene.world.color=(.26,.30,.37)
scene.render.engine='CYCLES'
scene.cycles.samples=20
scene.cycles.max_bounces=5
scene.cycles.use_denoising=True
scene.view_settings.look='AgX - Medium High Contrast'
scene.render.resolution_x=1152;scene.render.resolution_y=900;scene.render.resolution_percentage=100
scene.view_settings.view_transform='AgX';scene.render.image_settings.file_format='PNG';scene.render.filepath='//'+Path(preview).name
bpy.context.preferences.filepaths.save_version=0
bpy.ops.wm.save_as_mainfile(filepath=blend,compress=True,relative_remap=False)
scene.render.filepath=preview
bpy.ops.render.render(write_still=True)
print("AUTHORED_NEIGHBORHOOD",kind,len(model.objects),len(CACHE),output,preview,blend)
