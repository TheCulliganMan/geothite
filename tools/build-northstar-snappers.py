"""Original Minnesota snapping turtle Mudnip and Bankmaw; closed evaluated native sculpt surfaces."""
import bpy,bmesh,json,math,sys
from pathlib import Path
PI=math.pi
out=Path(sys.argv[sys.argv.index('--')+1]);out.mkdir(parents=True,exist_ok=True)
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
scene=bpy.context.scene;coll=bpy.data.collections.new('Northstar · original evolved first partners');scene.collection.children.link(coll)
parts=[]
def xyz(p): x,y,z=p;return(x/100,-z/100,y/100)
def native(p):return[round(p.x*100,5),round(p.z*100,5),round(-p.y*100,5)]
def pigment(w,l,d):
 w=max(0,w);l=max(0,l);d=max(0,d);s=max(1,w+l+d);return(w/s,l/s,d/s,1)
def mesh_part(species,name,joint,rows,sides,sampler,level=1):
 verts=[];colors=[];faces=[]
 for j in range(rows+1):
  for i in range(1 if j in (0,rows) else sides):
   p,c=sampler(j/rows,2*PI*i/sides);verts.append(xyz(p));colors.append(c)
 def ring(j,i):return 1+(j-1)*sides+i%sides
 for i in range(sides):
  faces.append((0,ring(1,i),ring(1,i+1)))
  for j in range(1,rows-1):faces.append((ring(j,i),ring(j+1,i),ring(j+1,i+1),ring(j,i+1)))
  faces.append((ring(rows-1,i),len(verts)-1,ring(rows-1,i+1)))
 label=f'{species} / {name} / {joint}'
 me=bpy.data.meshes.new(label);me.from_pydata(verts,[],faces);me.update()
 bm=bmesh.new();bm.from_mesh(me);bmesh.ops.recalc_face_normals(bm,faces=list(bm.faces));bm.to_mesh(me);bm.free()
 attr=me.color_attributes.new(name='NativePigmentWeights',type='FLOAT_COLOR',domain='POINT')
 for i,c in enumerate(colors):attr.data[i].color=c
 for poly in me.polygons:poly.use_smooth=True
 ob=bpy.data.objects.new(label,me);coll.objects.link(ob);ob['native_joint']=joint;ob['native_part']=name;ob['native_species']=species
 mod=ob.modifiers.new('Sculpt surface','SUBSURF');mod.levels=level;mod.render_levels=level
 bpy.context.view_layer.update();graph=bpy.context.evaluated_depsgraph_get()
 ev=ob.evaluated_get(graph);m=ev.to_mesh(preserve_all_data_layers=True,depsgraph=graph);m.calc_loop_triangles();attr=m.color_attributes['NativePigmentWeights']
 parts.append(dict(species=species,name=name,joint=joint,positions=[native(v.co)for v in m.vertices],
   normals=[[round(v.normal.x,6),round(v.normal.z,6),round(-v.normal.y,6)]for v in m.vertices],
   pigments=[[round(max(0,min(1,attr.data[i].color[k])),6)for k in range(3)]for i in range(len(m.vertices))],
   indices=[i for tri in m.loop_triangles for i in tri.vertices]))
 ev.to_mesh_clear()
 # Conserve coverage separately from actual palette; studio material color
 # is for editing only, runtime recolors all vertex pigments.
 mats={'mudnip':(.129,.3548,.3871,1),'bankmaw':(.0968,.2903,.3871,1)}
 mat=bpy.data.materials.new(label);mat.diffuse_color=mats[species];mat.use_nodes=True;nodes=mat.node_tree.nodes;links=mat.node_tree.links;attr=nodes.new('ShaderNodeVertexColor');attr.layer_name='NativePigmentWeights';sep=nodes.new('ShaderNodeSeparateColor');links.new(attr.outputs['Color'],sep.inputs[0]);pals={'mudnip':((26/31,23/31,12/31),(4/31,11/31,12/31)),'bankmaw':((12/31,23/31,17/31),(3/31,9/31,12/31))};light,dark=pals[species];sums=[];parts_c=[];
 for j,c in enumerate(((1,1,1),light,dark)):
  c=tuple((v/12.92 if v<=.04045 else ((v+.055)/1.055)**2.4) for v in c)
  scale=nodes.new('ShaderNodeVectorMath');scale.operation='SCALE';scale.inputs[0].default_value=c;links.new(sep.outputs[j],scale.inputs['Scale']);parts_c.append(scale.outputs['Vector'])
 for a,b in ((parts_c[0],parts_c[1]),):
  add=nodes.new('ShaderNodeVectorMath');add.operation='ADD';links.new(a,add.inputs[0]);links.new(b,add.inputs[1]);sums.append(add.outputs['Vector'])
 add=nodes.new('ShaderNodeVectorMath');add.operation='ADD';links.new(sums[0],add.inputs[0]);links.new(parts_c[2],add.inputs[1]);links.new(add.outputs['Vector'],nodes.get('Principled BSDF').inputs['Base Color']);nodes.get('Principled BSDF').inputs['Roughness'].default_value=.52;me.materials.append(mat)



from mathutils import Vector
def clamp(x):return max(0,min(1,x))
def wave(t):return max(0,math.sin(PI*t))
def curve(species,name,joint,rows,sides,center,width,depth,colour):
 frames=[];prev=None
 for j in range(rows+1):
  t=j/rows;p=Vector(center(t));d=(Vector(center(min(1,t+.001)))-Vector(center(max(0,t-.001)))).normalized()
  if prev is None:
   lateral=d.cross(Vector((0,0,1))).normalized()
   if lateral.length<.5:lateral=d.cross(Vector((1,0,0))).normalized()
  else:
   lateral=prev.rotation_difference(d)@lateral;lateral=(lateral-d*lateral.dot(d)).normalized()
  normal=lateral.cross(d).normalized()
  frames.append((p,lateral.copy(),normal));prev=d
 def sample(t,a):
  u=math.cos(a);f=math.sin(a);p,lateral,normal=frames[round(t*rows)]
  if species=='bankmaw' and name=='overlapping sculpted lateral scute':
   # Broad flat armour faces with bevels, not rounded pebble scutes.
   u=math.copysign(abs(u)**.65,u);f=math.copysign(abs(f)**.71,f)
  r=wave(t)**.48
  if species=='bankmaw' and name=='overlapping sculpted lateral scute':r*=1.12-.44*t
  pos=p+r*(width(t)*u*lateral+depth(t)*f*normal)
  if species=='bankmaw' and name=='muscular folded four-foot limb':
   # Preserve the exact original outer limb envelope after seating
   # the root and transporting its frame along the changed joint.
   pos.x+=math.copysign(.01238*clamp((abs(pos.x)-65)/2.6),pos.x)
  return tuple(pos),colour(t,u,f)
 mesh_part(species,name,joint,rows,sides,sample,0)

def oval(species,name,joint,center,radii,colour,rows=18,sides=22):
 def p(t,a):
  r=wave(t);u=math.cos(a);v=math.sin(a)
  return(center[0]+r*radii[0]*u,center[1]-radii[1]*math.cos(PI*t),center[2]+r*radii[2]*v),colour(t,u,v)
 mesh_part(species,name,joint,rows,sides,p,0)

for species,adult in [('mudnip',False),('bankmaw',True)]:
    # Low flattened pelvic body beneath a genuine shell and compact plastron.
    # The mature animal is broad-shouldered, longer and more predatory.
    shell_x=55 if adult else 43; shell_z=57 if adult else 44
    reach=74 if adult else 53
    def trunk(t,a):
      u=math.cos(a);v=math.sin(a);r=wave(t)**.58
      x=(shell_x-6)*u*r;y=26+4*t+(14 if adult else 12)*r*v;z=-shell_z+2*shell_z*t
      ventral=clamp((-v-.08)*2.5)
      return(x,y,z),pigment(.14*ventral,.92*ventral,.94*(1-ventral))
    mesh_part(species,'continuous low armored trunk','body',28,36,trunk,0)
    def shell(t,a):
      # Closed ventral-to-crown carapace with asymmetric serrated rear lip.
      # Deep pigment seams describe the actual radial scutes on the dome.
      u=math.cos(a);v=math.sin(a)
      radial=abs(math.sin((6 if adult else 5)*a+.18*t))
      rib=clamp(1-3.8*radial)*clamp((t-.17)*5)*clamp((.97-t)*6)
      course=clamp(1-15*abs(t-.46))*.78+clamp(1-17*abs(t-.68))*.72
      seam=clamp(1-10*radial)*.85
      r=wave(t)**.46*(1.04-.25*t)*(1+.065*rib-.045*seam)
      scallop=1+.045*math.cos((15 if adult else 12)*a)*clamp(1-4.0*abs(t-.30))
      if adult:
        # True deep radial grooves separate large shield-like carapace
        # plates. The old green dome was a smooth rounded toy.
        armor=clamp(radial*1.7)
        r=wave(t)**.46*(1.04-.25*t)*(1+.05*armor-.095*seam)
        u=math.copysign(abs(u)**.78,u);v=math.copysign(abs(v)**.78,v)
        scallop=1+.075*math.cos(15*a)*clamp(1-4.0*abs(t-.30))
      x=shell_x*r*u*scallop
      z=shell_z*r*v*scallop-3
      y=20+(54 if adult else 41)*t+3*wave(t)*(v+.25)+4.0*rib+2.2*course
      if adult:
        y+=2.5*armor*clamp((t-.26)*3)*clamp((.97-t)*6)-1.7*seam*wave(t)
      edge=clamp(1-10*abs(t-.26))
      crown=clamp((t-.72)*3.2)
      pale=clamp(.92*edge+.86*rib+.76*course+.37*crown)
      if adult:
        # Bright scute bevel against the actual dark groove at its
        # centre; angular flecks on the upper plate are original art.
        bevel=clamp(1-8*abs(radial-.22))
        pale=clamp(.96*edge+.96*bevel+.93*course+.12*crown+.06*armor)
      return(x,y,z),pigment(.09*pale,.99*pale,.99*(1-pale)) if adult else pigment(.13*pale,.98*pale,.98*(1-pale))
    mesh_part(species,'full dome carapace incised radial scutes','body',34,44,shell,0)
    # Three raised dorsal keel scutes: rounded juvenile projections and
    # stepped mature hooked peaks, all contiguous with the shell.
    for j in range(3):
      z0=(23-j*24) if adult else (17-j*18)
      y0=(60-3*j) if adult else (45-2*j)
      def keel(t,a,j=j,z0=z0,y0=y0):
        u=math.cos(a);v=math.sin(a);r=wave(t)**.58
        x=r*(14 if adult else 10)*(1-.66*t)*u;y=y0+(33 if adult else 21)*t+(3 if adult else 0)*r*v
        z=z0-(20 if adult else 11)*t+r*(19 if adult else 13)*(1-.60*t)*v
        highlight=clamp((t-.13)*2.1)*clamp((v+.08)*1.8)
        if adult:
          # Broad backward-swept axial rock blade with a sharp upper
          # crest, broad root and flattened sides, not a conical peg.
          x=r*17*(1-.69*t)*math.copysign(abs(u)**.72,u)
          z=z0-20*t+r*25*(1-.75*t)*math.copysign(abs(v)**.60,v)-4.4*math.sin(PI*t)*t
          highlight=clamp((t-.12)*2.8)*clamp((v+.28)*2.4)
        return(x,y,z),pigment(.18*highlight,.92*highlight,.99*(1-highlight))
      mesh_part(species,'raised hooked dorsal keel','body',22,24,keel,0)
    for side in (-1,1):
      for j in range(3):
        z0=(28-27*j) if adult else (22-20*j)
        def scute_path(t,z0=z0,j=j):
          if adult:
            # Both central plates used to be completely swallowed by the
            # dome. Their original root/end path remains embedded while
            # the broad plate now projects distinctly through the shell.
            return(side*(shell_x*.62+([6,10,7][j])*wave(t)+11*wave(t)**.85),45+10*wave(t)-5*t,z0+16*(1-2*t))
          return(side*((shell_x*.62)+5*wave(t)),34+7*wave(t),z0+12*(1-2*t))
        def scute_color(t,u,v):
          glint=clamp((v+.2)*2.1)*clamp((t-.14)*2.1)
          if adult:
            edge=clamp((v+.1)*3.1)*clamp((.93-t)*4)
            return pigment(.06*edge,.98*edge,.99*(1-edge))
          return pigment(.08*glint,.82*glint,.98*(1-glint))
        curve(species,'overlapping sculpted lateral scute','body',16,18,scute_path,lambda t:12*(1-.38*t) if adult else 7,lambda t:4.8*(1-.29*t) if adult else 3.5,scute_color)
    # Segmented actual neck supports the skull without a visible neck sphere.
    def neck(t):return(0,32+5*t,24+(reach-22)*t)
    curve(species,'retractable neck and throat','body',22,24,neck,lambda t:22-4*t,lambda t:20-4*t,lambda t,u,v:pigment(.08*clamp(-v),.86*clamp((-v+.2)*1.2),.92*clamp(v+.3)))
    # Beak has a low hook, chunky juvenile tip and pronounced adult lip.
    def head(t,a):
      u=math.cos(a);v=math.sin(a);r=wave(t)**.51
      width=(31 if adult else 26)*(1-.49*t)
      x=r*width*(math.copysign(abs(u)**.72,u) if adult else u)
      y=(41 if adult else 37)+7*wave(t)-14*t**4 + r*(20 if adult else 16)*(1-.30*t)*(math.copysign(abs(v)**.72,v) if adult else v)
      z=reach-25+(70 if adult else 60)*t
      beak=clamp((t-.40)*2.5)
      hood=clamp((v+.19)*2.0)*(1-beak)
      cheek=clamp((abs(u)-.44)*2.4)
      scale=clamp(1-5*abs(math.sin(7*t+u*4.0)))*clamp((abs(u)-.34)*2.0)*(1-beak)
      if adult:
        # Dark jagged cranial crown above a contrasting broad lateral
        # green jaw/cheek plane, with hard-edged scale clusters.
        cap=clamp((v+.12)*3.5)*(1-beak)
        cheek=clamp((abs(u)-.35)*3.1)*clamp((.40-v)*3)
        green=clamp(.12+.94*beak-.82*cap+.67*cheek+.23*scale)
        return(x,y,z),pigment(.06*beak,.98*green,.97*(1-green))
      return(x,y,z),pigment(.08*beak,.94*clamp(.21+.76*beak-.65*hood+.20*cheek+.32*scale),.95*clamp(.85-.88*beak+.22*hood-.20*scale))
    mesh_part(species,'hooked snapping beak and solid cranial hood','head',30,36,head,0)
    def upper_beak(t,a):
      u=math.cos(a);v=math.sin(a);r=wave(t)**.55
      return(r*(17 if adult else 15)*(1-.50*t)*u,42-15*t*t+r*7*v,reach+23+22*t),pigment(.32*clamp((v+.1)*1.7),.95,.08*clamp(-v))
    mesh_part(species,'recurved upper keratin beak','head',18,24,upper_beak,0)
    def jaw(t,a):
      u=math.cos(a);v=math.sin(a);r=wave(t)**.55
      return(r*(25 if adult else 22)*(1-.36*t)*u,(26 if adult else 27)-6*wave(t)+4*t+r*(9 if adult else 7)*v,reach-7+(47 if adult else 40)*t),pigment(.14*clamp(-v),.94*clamp((-v+.45)*1.6),.28*clamp(v))
    mesh_part(species,'independently hinged broad lower beak','jaw',30,32,jaw,0)
    # Dark mouth cavity is carried by the lower jaw and concealed in a closed bite.
    oval(species,'recessed ink mouth interior','jaw',(0,28,reach+18),(18 if adult else 15,2.0,16 if adult else 12),lambda t,u,v:pigment(0,0,.08),rows=12,sides=22)
    for side in (-1,1):
      # Angular native eye brow follows the cranial edge and makes the adult stern.
      ey=53 if adult else 47;ez=reach+(19 if adult else 15);ex=18 if adult else 14
      def brow_path(t):
        return(side*(ex-9+20*t),ey+5+(6 if adult else 3)*t,ez+1-6*t)
      curve(species,'sculpted angular eyebrow hood','brow_left' if side<0 else 'brow_right',18,20,brow_path,lambda t:4.9 if adult else 3.9,lambda t:6.4 if adult else 4.8,lambda t,u,v:pigment(.04*clamp(v),.45*clamp(v),.94*clamp(.85-v)))
      # Rugged cheek panel gives the adult's head clear jaw articulation.
      oval(species,'rounded cheek scale','head',(side*(23 if adult else 19),40,reach-2),(7,10,13),lambda t,u,v:pigment(.10*clamp(v),.88*clamp(1-.5*v),.34*clamp(v)),rows=18,sides=20)
      if adult:
        for i in range(2):
          x=side*(12+5.7*i)
          def tooth(t,a,x=x,i=i):
            u=math.cos(a);v=math.sin(a);r=wave(t)**.56
            return(x+r*(3.8-1.8*t)*u,21+12*t,reach+29-5*i+r*2.8*v),pigment(.98,.02,0)
          mesh_part(species,'short ivory lower mouth cusp','jaw',12,16,tooth,0)
      # Four squat load-bearing legs; true limb form, wide toe pad and
      # individual tapering curved claws. Each entire limb moves in its foot joint.
      for fore,joint in [(True,'foot_left' if side<0 else 'foot_right'),(False,'hind_left' if side<0 else 'hind_right')]:
        z0=27 if fore else -30
        def leg(t,z0=z0):
          seat=3*clamp((.22-t)/.22)**2 if adult else 0
          return(side*((shell_x*.53)+24*wave(t*.75)+6*t-seat),28-20*t,z0+13*t)
        curve(species,'muscular folded four-foot limb',joint,20,22,leg,lambda t:(15 if adult else 10)*(1-.26*t),lambda t:(13 if adult else 10)*(1-.35*t),lambda t,u,v:pigment(.10*clamp(-v),.92*clamp((-v+.36)*1.6+.28*clamp(1-7*abs(math.sin(7*PI*t+u)))),.83*clamp(v+.12)))
        foot_x=side*(shell_x*.53+23)
        oval(species,'broad planted webbed toe pad',joint,(foot_x,7,z0+18),(15 if adult else 12,6,14 if adult else 12),lambda t,u,v:pigment(.18*clamp(v),.94*clamp(.52+.4*v),.76*clamp(-v)),rows=14,sides=20)
        for k in (-1,0,1):
          def claw(t,k=k):
            return(foot_x+k*(9 if adult else 7),8-5*t,z0+24+(13 if adult else 10)*t-2*k*k)
          curve(species,'individual ivory curved claw',joint,12,12,claw,lambda t:4.8-2.0*t,lambda t:4.5-2.3*t,lambda t,u,v:pigment(.96*clamp(t+.3),.95*clamp(.7-t),0))
    # Heavy tapering tail moves on the existing right/tip_right bones.
    tail_base=-shell_z+7
    def tail(t):
      return(35*t,29+7*t,tail_base-37*t)
    curve(species,'thick caudal root','right',28,32,tail,lambda t:18-8*t,lambda t:14-5*t,lambda t,u,v:pigment(.19*clamp(-v),.96*clamp(-v+.2),.91*clamp(v+.4)))
    def tail_tip(t):
      return(22+(42 if adult else 29)*t,33+(36 if adult else 22)*t*t,tail_base-25-18*wave(t))
    curve(species,'upturned articulated tail end','tip_right',30,28,tail_tip,lambda t:14-11*t,lambda t:13-10*t,lambda t,u,v:pigment(.32*clamp(-v),.95*clamp(-v+.22),.93*clamp(v+.1)))
    if adult:
      for i in range(4):
        tt=.12+.19*i;cx,cy,cz=tail_tip(tt)
        def spine(t,a,cx=cx,cy=cy,cz=cz,i=i):
          u=math.cos(a);v=math.sin(a);r=wave(t)**.61
          return(cx+r*(5-i*.5)*u,cy+5+(13-i)*t,cz-3*t+r*4*v),pigment(.28*t,.84*t,.92*(1-t))
        mesh_part(species,'tail dorsal sawtooth','tip_right',14,16,spine,0)
scene['source']='Northstar original Mudnip/Bankmaw approved snapping turtle species; exact native palette pigments and articulations'
(out/'snapper-family.json').write_text(json.dumps(dict(schema=1,parts=parts),separators=(',',':'))+'\n',encoding='utf8')
bpy.ops.wm.save_as_mainfile(filepath=str((out/'snapper-family.blend').resolve()),compress=True)
print('SNAPPER_PARTS',len(parts),'vertices',sum(len(p['positions'])for p in parts))

