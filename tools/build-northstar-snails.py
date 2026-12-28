"""Original Minnesota woodland sanctuary snails Snugslug, Mantlsnail and Cloisterra; native sculpt surfaces."""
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
 mats={'snugslug':(15/31,5/31,21/31,1),'mantlsnail':(13/31,4/31,22/31,1),'cloisterra':(10/31,5/31,23/31,1)}
 mat=bpy.data.materials.new(label);mat.diffuse_color=mats[species];mat.use_nodes=True;nodes=mat.node_tree.nodes;links=mat.node_tree.links;attr=nodes.new('ShaderNodeVertexColor');attr.layer_name='NativePigmentWeights';sep=nodes.new('ShaderNodeSeparateColor');links.new(attr.outputs['Color'],sep.inputs[0]);pals={'snugslug':((1,16/31,13/31),(15/31,5/31,21/31)),'mantlsnail':((1,14/31,17/31),(13/31,4/31,22/31)),'cloisterra':((30/31,12/31,20/31),(10/31,5/31,23/31))};light,dark=pals[species];sums=[];parts_c=[];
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
  r=wave(t)**.48
  return tuple(p+r*(width(t)*u*lateral+depth(t)*f*normal)),colour(t,u,f)
 mesh_part(species,name,joint,rows,sides,sample,0)

def oval(species,name,joint,center,radii,colour,rows=18,sides=22):
 def p(t,a):
  r=wave(t);u=math.cos(a);v=math.sin(a)
  return(center[0]+r*radii[0]*u,center[1]-radii[1]*math.cos(PI*t),center[2]+r*radii[2]*v),colour(t,u,v)
 mesh_part(species,name,joint,rows,sides,p,0)


for stage,species in enumerate(('snugslug','mantlsnail','cloisterra')):
    # Rounded first shell matures into a deeper mantle chamber and finally
    # broad sheltering sanctuary shell. Native face remains unmistakably a snail.
    final=stage==2
    width=(29,35,48)[stage];length=(48,55,65)[stage];shell_z=(36,43,51)[stage];shell_w=(25,32,46)[stage]
    shell_y=(45,48,42)[stage];shell_h=(34,35,31)[stage]
    # The entire pedal mass is one continuous shallow undulating muscular foot.
    def foot(t,a):
      u=math.cos(a);v=math.sin(a);r=wave(t)**.49
      ripple=1+.06*math.cos(11*a+5*t)
      x=width*u*r*ripple
      y=10.0+2*wave(t)+r*(9 if final else 8)*v
      z=-length+(length+49)*t
      dorsal=clamp((v+.08)*2.7)
      lip=clamp(1-3*abs(abs(u)-.93))*clamp((.15-v)*4)
      return(x,y,z),pigment(.37*lip,.94*clamp(.91-.42*dorsal),.96*clamp(.26*dorsal+.23*lip))
    mesh_part(species,'one continuous muscular undulating snail foot','body',26,40,foot,0)
    # A curved fleshy throat bends into the foot and base of the head.
    def body(t,a):
      u=math.cos(a);v=math.sin(a);r=wave(t)**.56
      x=(width*.72)*u*r
      y=18+9*t+r*(14 if final else 11)*v
      z=-length*.72+(length*.72+49)*t
      dark=clamp((v+.36)*1.5)*clamp((.70-t)*2.4)
      return(x,y,z),pigment(.12*clamp(-v),.94*(1-dark),.84*dark)
    mesh_part(species,'fleshy mantle and continuous throat','body',26,32,body,0)
    # Integral two-sided logarithmic growth spiral: the surface itself carries
    # the carved ridge, narrower groove and pink growth seam. No disconnected
    # torus or printed flat spiral; changing shell depth changes the sculpture.
    def shell(t,a):
      u=math.cos(a);v=math.sin(a)
      r=wave(t)**.60
      side=-1 if t<.5 else 1
      zz=shell_z*r*(1+.085*math.cos(a+.6))*v - 9
      yy=shell_y+shell_h*r*u
      angle=a*(-1 if side<0 else 1)
      turns=(1.25,1.43,1.56)[stage]
      spiral=abs(math.sin(.5*(angle-2*PI*turns*r+.35)))
      ridge=math.exp(-(spiral/.17)**2)*clamp(r*6)*clamp((1-r)*8)
      groove=clamp(1-12*abs(spiral-.22))*clamp(r*8)
      # Broad chamber shoulder, especially mature snail.
      crest=clamp((u-.58)*2.6)*clamp(r*3)
      x=shell_w*(2*t-1)+side*1.4*ridge- side*.55*groove*clamp((1-r)*6)
      yy+=.45*ridge*u;zz+=.45*ridge*v
      if stage==0:
        # Juvenile shell has a flattened broad ammonite flank. The
        # continuous growth line is carved IN, not a pink rope glued
        # over the polished surface. Its dark original ink follows it.
        x=side*(shell_w*(1-r**2.5)-2.45*ridge-.40*groove*clamp((1-r)*6))
      edge=clamp(1-6*abs(r-.91))*.82
      pink=clamp(.84*ridge+.56*edge+.21*crest)
      white=clamp((u-.63)*4.0)*clamp((v+.38)*1.6)*clamp((r-.40)*2.5)*(.89 if stage==0 else .18)
      if stage==0:
        # Irregular salmon mineral growth near the crown and one pale
        # highlight at the back of the original purple coil.
        fleck=max(0,1-abs(math.sin(7*a+10*r))*.8)
        crown=clamp((u-.26)*1.5)*clamp((r-.35)*2.6)*fleck**3
        pink=max(.42*edge,.77*crown)
        white=.28*clamp((u-.77)*5)*clamp((r-.58)*3)*clamp((v+.15)*1.8)
        ink=.83*ridge+.15*groove
        return(x,yy,zz),pigment(.98*white*(1-ink),.98*pink*(1-white)*(1-ink),.98*(1-max(white,pink))*(1-ink))
      if final:
        # Approved mature limestone shell carries irregular four-lobed
        # pink mineral blooms and pale high shell lip, not a bare smooth
        # purple snail. Pigment is bound to the actual curved shell.
        blooms=0.
        for z0,y0,size in [(-38,54,10),(-10,63,9),(15,52,8),(-19,42,7)]:
          U=(zz-z0)/size;V=(yy-y0)/size
          for A,B in [(0,0),(-.48,.13),(.36,.42),(.52,-.26),(-.12,-.52)]:
            blooms=max(blooms,clamp((.62-math.hypot(U-A,V-B))*13))
        pink=max(pink,.96*blooms)
        white=max(white,.82*clamp((u-.80)*6)*clamp((r-.45)*4.3)*clamp((.25-abs(v+.28))*5)*(1-blooms))

      return(x,yy,zz),pigment(.98*white,.98*pink*(1-white),.98*(1-max(white,pink)))
    mesh_part(species,'closed living shell with carved bilateral spiral','body',38,52,shell,0)
    # Broad smooth tangible growth ridge closely embedded into the curved
    # shell surface. The logarithmic coiling stays visible on either flank.
    for side in [-1,1]:
      def ridge_path(t,side=side):
        r=.10+.78*t
        a=side*(2*PI*(1.25,1.43,1.56)[stage]*r-.35)
        u=math.cos(a);v=math.sin(a)
        axis=shell_w*(1-2*math.asin(r**(1/.60))/PI)
        if stage==0:axis=shell_w*(1-r**2.5)-2.0+1.75*clamp((.48-r)*5)
        return(side*(axis+(.6 if stage else 0)),shell_y+shell_h*r*u,shell_z*r*(1+.085*math.cos(a+.6))*v-9)
      if stage==0:
        curve(species,'embedded continuous spiral growth ridge','body',36,22,ridge_path,lambda t:1.32+.43*t,lambda t:1.22+.44*t,lambda t,u,v:pigment(0,.10*clamp(v),.14+.27*clamp(-v)))
      else:
        curve(species,'embedded continuous spiral growth ridge','body',36,22,ridge_path,lambda t:2.1+1.2*t,lambda t:2.2+1.1*t,lambda t,u,v:pigment(.20*clamp(v),.91*clamp(.55+.45*v),.89*clamp(-v+.2)))
    # Thin physically raised rim wraps around the front-face shell aperture.
    # The mature stage shelters its small face below a real arched void.
    if stage>=1:
      def arch(t):
        a=PI*t
        return((-1+2*t)*(43 if final else 31), (29 if final else 30)+(25 if final else 21)*wave(t), (31 if final else 26)+8*wave(t))
      def arch_colour(t,u,v):
        pink=clamp((-.18-v)*2.8)*clamp(.27+wave(t))+.24*clamp(1-10*abs(math.sin(9*t)))
        if final:
          # Pale pink outer hood, dark inside the true head recess.
          rose=clamp(.38+.74*clamp(-v+.45)+.19*wave(t))
          return pigment(.20*clamp(-v-.34),.96*rose,.94*(1-rose))
        return pigment(.22*clamp(v+.03)*clamp(pink),.95*clamp(pink),.98*(1-clamp(pink)))
      curve(species,'overhanging enclosing shell aperture lip','body',36,36,arch,lambda t:(13 if final else 9)*(.70+.35*wave(t)),lambda t:(18 if final else 13)*(.8+.25*wave(t)),arch_colour)
    if stage==1:
      # Intermediate mantle gains two short organic gateway folds, making
      # its emerging aperture more substantial than the first-stage shell.
      for side in [-1,1]:
        def intermediate_lip(t,side=side):
          return(side*(23+8*wave(t)),37-9*t+5*wave(t),5+34*t)
        curve(species,'intermediate shell mantle gateway fold','body',22,24,intermediate_lip,lambda t:6.5+2*wave(t),lambda t:10+wave(t),lambda t,u,v:pigment(.10*clamp(v),.91*clamp(-v+.33),.94*clamp(v+.3)))
    if final:
      # Pair of actual lobed shell chambers flare down either side of the
      # mantle portal. Closed lobes are attached along the original shell wall,
      # leaving open passage between them for the recessed eyes and foot.
      for side in [-1,1]:
        def chamber(t,side=side):
          # Low rear/front supports and a high broad crest leave a true
          # negative-space shelter between the shell arch and pedal rim.
          return(side*(42+8.7*wave(t)),25+22*wave(t)**.72,-20+65*t)
        def chamber_col(t,u,v):
          fluted=clamp(1-6*abs(math.sin(4*PI*t+.5*u)))
          pale=clamp(.34+.72*clamp(-v+.3)+.24*fluted)
          return pigment(.18*clamp(-v-.18)*wave(t),.96*pale,.96*(1-pale))
        curve(species,'side sanctuary chamber swept shell lobe','body',30,30,chamber,lambda t:8.1+3.8*wave(t),lambda t:7.0+3.6*wave(t),chamber_col)
        def lowrim(t,side=side):
          return(side*(39+10.8*wave(t)),18+3.3*wave(t),-20+71*t)
        curve(species,'scalloped lower sanctuary shell rim','body',28,28,lowrim,lambda t:6.7+3.2*wave(t),lambda t:3.4+1.7*wave(t),lambda t,u,v:pigment(.16*clamp(-v),.96*clamp(.68+.50*(-v)),.91*clamp(v+.1)))
      # Rounded upper chamber brow rises out of main shell; low overall silhouette.
      def top(t):
        return(0,62+2*wave(t),-32+65*t)
      curve(species,'small raised central sanctuary chamber crest','body',24,28,top,lambda t:16*(.65+.35*wave(t)),lambda t:4+2*wave(t),lambda t,u,v:pigment(.10*clamp(v),.38*clamp(-v+.3),.95*clamp(v+.7)))
    # Large expressive juvenile face, lower mature face nestled beneath hood.
    head_y=29 if final else 30;head_z=39
    def head(t,a):
      u=math.cos(a);v=math.sin(a);r=wave(t)**.55
      x=(25 if final else 22)*r*u
      y=head_y-18+36*t+1.5*r*v
      z=head_z+20*r*v
      rosy=clamp((v+.32)*1.9)
      return(x,y,z),pigment(.18*clamp((t-.6)*2.5)*rosy,.95*clamp(.57+.42*rosy),.86*clamp(.48-.44*rosy))
    mesh_part(species,'soft snail head and curved cheeks','head',32,36,head,0)
    for side in [-1,1]:
      # True eye stalks shorten with the protective chamber. They connect
      # from the head to complete round bulbs, not floating googly eyes.
      eye_y=(57,59,38)[stage];eye_z=(50,51,53)[stage];spacing=(14,15,16)[stage];radius=(8,9,7)[stage]
      def stalk(t,side=side):
        return(side*(8+(spacing-8)*t),head_y+9+(eye_y-head_y-9)*t,head_z+(eye_z-head_z)*t)
      if not final:
        curve(species,'flexible attached ocular tentacle','head',24,26,stalk,lambda t:6-1.7*t,lambda t:6-1.1*t,lambda t,u,v:pigment(.14*clamp(v),.92*clamp(v+.60),.76*clamp(-v+.2)))
      if final:
        # The actual approved close rear shows two small sensory tips
        # above the protective hood. They extend from the living head,
        # with light caps, while the two expressive eyes remain recessed
        # below the shelter lip as in the approved frontal sprite.
        def upper_feeler(t,side=side):
          return(side*(8.5+9.5*t+1.4*wave(t)),43+25.6*t,41.5+13.5*t+2.4*wave(t))
        curve(species,'raised sanctuary sensory stalk','head',24,20,upper_feeler,
          lambda t:3.7-1.2*t,lambda t:3.5-1.0*t,
          lambda t,u,v:pigment(.12*clamp(v),.95*clamp(.82+.18*v),.82*clamp(-v-.4)))
        oval(species,'rounded sanctuary sensory tip','head',(side*18,68.6,55),(4.5,4.4,4.0),
          lambda t,u,v:pigment(.78*clamp((v-.25)*2.6)*clamp((t-.27)*2.5),.96*(1-.78*clamp((v-.25)*2.6)*clamp((t-.27)*2.5)),.10*clamp(-v)),
          rows=14,sides=20)
      oval(species,'round ocular bulb recessed in face' if final else 'rounded eye stalk bulb','head',(side*spacing,eye_y,eye_z),(radius,radius+1,radius),lambda t,u,v:pigment(.72*clamp((v+.13)*2.3),.91*clamp(.89-.51*v),.45*clamp(-v)),rows=20,sides=26)
      # Short lower sensory feeler, moving with native lower mouth hinge.
      def feeler(t,side=side):
        return(side*(10+(13 if final else 11)*t),25-6*t+5*t*t,48+15*t)
      curve(species,'short lower sensory tentacle','jaw',20,22,feeler,lambda t:5-1.8*t,lambda t:4-1.4*t,lambda t,u,v:pigment(.18*clamp(v),.92*clamp(1-.4*v),.56*clamp(-v)))
      # Front pedal fringe retains its two original independent arm owners.
      # Flatten these soft lobes into the snail's dragging foot rather than
      # standing the creature on disconnected upright legs.
      oval(species,'swept soft mantle pedal fringe','left' if side<0 else 'right',(side*(width*.66),8,29),(width*.38,5.7,24 if final else 20),lambda t,u,v:pigment(.20*clamp(v),.95*clamp(.78+.20*v),.38*clamp(-v)),rows=16,sides=24)
    # Real curved flesh lip beneath the original eye and small dark mouth opening.
    def jaw(t,a):
      u=math.cos(a);v=math.sin(a);r=wave(t)**.52
      return((2*t-1)*(14 if final else 13),25-4*wave(t)+r*3.2*u,54+5*wave(t)+r*5*v),pigment(.20*clamp(-u),.96*clamp((-u+.43)*1.8),.55*clamp(u))
    mesh_part(species,'curved animated lower snail lip','jaw',22,24,jaw,0)
    oval(species,'small recessed mouth interior','jaw',(0,25,56),(11 if final else 10,2.1,4.5),lambda t,u,v:pigment(0,0,.06),rows=12,sides=18)
scene['source']='Original Northstar F146 snail sanctuary evolution with exact native RGB555 weights, true shell growth and living foot'
(out/'snail-family.json').write_text(json.dumps(dict(schema=1,parts=parts),separators=(',',':'))+'\n',encoding='utf8')
bpy.ops.wm.save_as_mainfile(filepath=str((out/'snail-family.blend').resolve()),compress=True)
print('SNAIL_PARTS',len(parts),'vertices',sum(len(p['positions'])for p in parts))
