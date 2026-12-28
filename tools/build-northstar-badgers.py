"""Original Minnesota badger earth-shear family: low bracing form, dorsal force plates, excavating claws and striped face."""
import bpy,bmesh,json,math,sys
from pathlib import Path
PI=math.pi
out=Path(sys.argv[sys.argv.index('--')+1]);out.mkdir(parents=True,exist_ok=True)
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
scene=bpy.context.scene;coll=bpy.data.collections.new('Northstar · original Minnesota badger family');scene.collection.children.link(coll)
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
 # Studio-only materials use exact selected native RGB555 pigments.
 words={'settkit':(4895,22821),'braclaw':(5631,23723),'riftmaul':(8575,22697)}
 def rgb(w):return tuple(((w>>i)&31)/31 for i in (0,5,10))
 light,dark=map(rgb,words[species]);mat=bpy.data.materials.new(label);mat.diffuse_color=(*light,1);mat.use_nodes=True
 nodes=mat.node_tree.nodes;links=mat.node_tree.links;attr=nodes.new('ShaderNodeVertexColor');attr.layer_name='NativePigmentWeights';sep=nodes.new('ShaderNodeSeparateColor');links.new(attr.outputs['Color'],sep.inputs[0])
 channels=[]
 for j,c in enumerate(((1,1,1),light,dark)):
  scale=nodes.new('ShaderNodeVectorMath');scale.operation='SCALE';scale.inputs[0].default_value=c;links.new(sep.outputs[j],scale.inputs['Scale']);channels.append(scale.outputs['Vector'])
 add=nodes.new('ShaderNodeVectorMath');add.operation='ADD';links.new(channels[0],add.inputs[0]);links.new(channels[1],add.inputs[1])
 add2=nodes.new('ShaderNodeVectorMath');add2.operation='ADD';links.new(add.outputs['Vector'],add2.inputs[0]);links.new(channels[2],add2.inputs[1]);links.new(add2.outputs['Vector'],nodes.get('Principled BSDF').inputs['Base Color']);nodes.get('Principled BSDF').inputs['Roughness'].default_value=.65;me.materials.append(mat)

from mathutils import Vector
def clamp(v):return max(0.,min(1.,v))
def wave(t):return max(0.,math.sin(PI*t))
def smoothstep(v):v=clamp(v);return v*v*(3-2*v)
def curve(species,name,joint,rows,sides,control,width,depth,colour):
 # Piecewise smooth Catmull-Rom path and parallel transported transverse frame.
 control=[Vector(p) for p in control]
 def center(t):
  x=clamp(t)*(len(control)-1);i=min(len(control)-2,int(x));u=x-i
  a,b,c,d=control[max(i-1,0)],control[i],control[i+1],control[min(i+2,len(control)-1)]
  return .5*((2*b)+(-a+c)*u+(2*a-5*b+4*c-d)*u*u+(-a+3*b-3*c+d)*u*u*u)
 frames=[];prev=None
 for j in range(rows+1):
  t=j/rows;p=center(t);tangent=(center(min(1,t+.002))-center(max(0,t-.002))).normalized()
  if prev is None:
   lateral=tangent.cross(Vector((0,0,1))).normalized()
   if lateral.length<.5:lateral=tangent.cross(Vector((1,0,0))).normalized()
  else:
   lateral=prev.rotation_difference(tangent)@lateral
   lateral=(lateral-tangent*lateral.dot(tangent)).normalized()
  normal=lateral.cross(tangent).normalized();frames.append((p,lateral.copy(),normal));prev=tangent
 def sample(t,a):
  p,lateral,normal=frames[round(t*rows)];u=math.cos(a);f=math.sin(a);r=wave(t)**.48
  r*=1+.025*(.5+.5*math.cos(8*a+13*t))**3
  if species=='riftmaul' and name=='powerful excavating forelimb':
   # Broad natural wedge muscles, flattened outside and tapering toward
   # the real fan paw. The adult is not wearing tubular sleeves.
   U=math.copysign(abs(u)**.42,u);F=math.copysign(abs(f)**.56,f)
   r=(max(0,min(1,t*4,(1-t)*5)))**.36
   crease=(.5+.5*math.cos(5*a+.55*math.sin(6*t)))**6
   return tuple(p+r*((1-.08*crease)*width(t)*U*lateral+(1-.12*crease)*depth(t)*F*normal)),colour(t,u,f)
  if species=='braclaw':
   if name=='powerful excavating forelimb':
    # The middle stage already has strong spade muscles. Turn the
    # round upper-arm capsule into coherent tapered shoulder planes,
    # seating the actual hand and shoulder without changing paws.
    U=math.copysign(abs(u)**.53,u);F=math.copysign(abs(f)**.65,f)
    crease=(.5+.5*math.cos(4*a+.7*math.sin(6*t)))**5
    taper=(max(0,min(1,t*4,(1-t)*5)))**.43
    wedge=taper*((1-.09*crease)*width(t)*U*lateral+(1-.13*crease)*depth(t)*F*normal)
    original=r*(width(t)*u*lateral+depth(t)*f*normal)
    blend=clamp((.88-t)*5)*clamp((t-.04)*5)
    return tuple(p+original.lerp(wedge,blend)),colour(t,u,f)
   if name=='curved raised shoulder force ridge':
    # Keep the actual crest height and its native torso owner, but
    # taper the broad ridge toward the shoulder rather than inflate
    # each lateral end like a separate rounded robotic tube.
    delta=r*(width(t)*u*lateral+depth(t)*f*normal)
    delta.x*=1-.20*clamp((t-.28)*2.2)
    delta.z*=1-.44*clamp((t-.28)*2.2)
    return tuple(p+delta),colour(t,u,f)
  return tuple(p+r*(width(t)*u*lateral+depth(t)*f*normal)),colour(t,u,f)
 mesh_part(species,name,joint,rows,sides,sample,0)


for stage,species in enumerate(('settkit','braclaw','riftmaul')):
    gap=22+6*stage;width=30+4*stage;depth=gap+17
    # Real low, long badger torso: broader shoulder and powerful rump,
    # curved flank with orange dorsal stress bands wrapping native blue.
    def torso(t,a):
        u,f=math.cos(a),math.sin(a);r=wave(t)**.51
        shoulder=math.exp(-((t-.65)/.24)**2)
        fur=(.5+.5*math.cos(12*a+21*t))**8
        x=r*(width+3*shoulder)*u*(1+.06*fur)
        yy=38+6*shoulder+r*(24+3*stage)*f+1.4*fur*r*max(0,f)
        if stage==2:yy+=4.8*shoulder*max(0,f)**2
        z=-depth+2*depth*t
        bar=(.5+.5*math.cos((t+.13*abs(u))*2*PI*(2.5+stage*.55)))**5
        stripe=smoothstep((.18-abs(u))*6)*smoothstep((f-.12)*4)
        orange=max(.94*bar*smoothstep((f+.07)*2.8),.57*stripe)
        if stage==2:
            # F159 mature backsprite is a broad copper/orange fur mantle
            # interrupted by three dark diagonal load-bearing valleys,
            # not a navy body with a few bright robotic pinstripes.
            slope=smoothstep((f+.29)*2.75)
            groove=(.5+.5*math.cos((t+.16*abs(u)+.035*u)*2*PI*3))**3
            orange=max(.91*slope*(1-.77*groove),.34*stripe)
        if stage==1:
            # The packed middle form already bears a broad copper
            # mantle wrapping the back with two broken angular seams.
            slope=smoothstep((f+.22)*3.1)
            valley=max(smoothstep((.082-abs(t-.35-.11*abs(u)))*18),smoothstep((.078-abs(t-.64-.17*abs(u)))*18))
            orange=max(.91*slope*(1-.88*valley),.34*stripe)
        if stage==0:
            # Young badger has a broad gold mantle over indigo flanks
            # and one real diagonal dark valley, not thin separate
            # stripes on an otherwise blue bean.
            slope=smoothstep((f+.24)*2.8)
            valley=smoothstep((.09-abs(t-.38-.12*abs(u)))*16)
            orange=.96*slope*(1-.89*valley)
        white=.62*stripe*(.33 if stage==0 else .24)
        return (x,yy,z),pigment(white,.95*orange*(1-white),.95*(1-orange)*(1-white))
    mesh_part(species,'continuous low badger body and dorsal force bands','body',38,36,torso,0)
    # A pair of curved shoulder rails, broad adult ridge bands with
    # true chamfered relief. They follow the body's dorsal slope but
    # taper at the sides, not a bunch of detachable stone props.
    for side in [-1,1]:
        for j in range(1+stage):
            offset=j*12
            ctrl=[(side*3,62+stage*.8,-5-offset),(side*15,66+stage*2-offset*.20,-9-offset),(side*(width-2),53-offset*.10,-16-offset),(side*(width-5),35,-23-offset)]
            if stage==2:
                skew=2.4*side
                ctrl=[(side*3,70-offset*.14,-5-offset),(side*15,69-offset*.20,-9-offset+skew),(side*(width-3),53-offset*.09,-17-offset+skew),(side*(width-7),36,-25-offset)]
            def ropecol(t,u,f):
                ridge=(.5+.5*math.cos(4*PI*u+5*t))**7
                lip=smoothstep((abs(u)-.66)*4)
                exposed=smoothstep((f+.28)*3)
                light=.89*exposed*(1-lip*.72)*(1-.27*ridge)
                if stage==2:light=.94*exposed*(1-lip*.40)*(1-.18*ridge)
                if stage==0:light=.96*exposed*(1-lip*.25)*(1-.10*ridge)
                return pigment(.06*ridge,.95*light,.97*(1-light))
            if stage==2:
                # The adult's three load ridges are actual shallow,
                # diagonally offset mantle folds following the underlying
                # torso surface. They cannot turn into detached armor fins.
                def mantle(t,a):
                    R=wave(t)**.48;u=math.cos(a);f=math.sin(a)
                    around=PI/2-side*(1.28*t)
                    longitudinal=.64-.145*j+(.065+.014*side)*t
                    tt=clamp(longitudinal+.068*R*u)
                    P=Vector(torso(tt,around)[0])
                    base_y=38+6*math.exp(-((tt-.65)/.24)**2)
                    N=Vector((P.x,P.y-base_y,0)).normalized()
                    height=.24+R*(.48+.63*f)*(1-.24*abs(u))
                    pos=P+N*height
                    shade=smoothstep((abs(u)-.54)*2.9)
                    light=clamp(.91-.69*shade+.06*f)
                    return tuple(pos),pigment(.06*max(0,f)*(1-shade),.97*light,.94*(1-light))
                mesh_part(species,'curved raised shoulder force ridge','body',26,20,mantle,0)
            elif stage==0:
                # Source juvenile's gold dorsal mantle is one broad
                # fur plate with shallow bilateral raised load seams.
                # The previous round detached-looking blue shoulders
                # were tubular rails. Lay both closed ridges directly
                # on the actual torso's curved flank.
                def young_mantle(t,a):
                    R=wave(t)**.48;u=math.cos(a);f=math.sin(a)
                    around=PI/2-side*(1.28*t)
                    tt=clamp(.46-.075*t+.10*R*u)
                    P=Vector(torso(tt,around)[0])
                    base_y=38+6*math.exp(-((tt-.65)/.24)**2)
                    N=Vector((P.x,P.y-base_y,0)).normalized()
                    height=.20+R*(2.2+6.0*f)*(1-.22*abs(u))
                    pos=P+N*height
                    # Keep the original juvenile's neutral crest height
                    # without scaling the animal or moving limb roots.
                    if pos.y>68:pos.y=68+(pos.y-68)*5.49649/3.44282
                    shade=smoothstep((abs(u)-.62)*3)
                    light=clamp(.95-.74*shade+.05*f)
                    return tuple(pos),pigment(.06*max(0,f)*(1-shade),.96*light,.94*(1-light))
                mesh_part(species,'curved raised shoulder force ridge','body',26,20,young_mantle,0)
            else:
                curve(species,'curved raised shoulder force ridge','body',26,20,ctrl,lambda t:(9.0+1.1*stage)-3*t,lambda t:(3.8+stage*.44)-1.4*t,ropecol)
    # Angular pale badger face and two broad navy eye stripes. Real
    # tapered cheek/muzzle volumes fit the native eye/nose planes,
    # rather than detachable color plane props.
    def skull(t,a):
        u,f=math.cos(a),math.sin(a);r=wave(t)**.48
        cheek=(.5+.5*math.cos(8*a+6*t))**8
        x=r*(27-14*t+stage*1.4)*u*(1+.05*cheek)
        yy=49-12*t+r*(23-10*t)*f
        z=gap-4+53*t
        # Each side stripe wraps over the eyes toward the rear and
        # leaves a strong ivory blaze along the center line.
        stripe=math.exp(-((abs(u)-(.57+.16*t))/.245)**2)*smoothstep((f+.33)*3.1)
        muzzle=smoothstep((t-.58)*3)
        dorsal=smoothstep((f-.48)*4)*smoothstep((.65-t)*4)
        blue=max(.96*stripe,.21*(1-dorsal)*(1-muzzle))
        white=clamp((.84*(1-blue)+.23*muzzle)*(1-.21*cheek))
        orange=.40*dorsal*(1-blue)*(1-muzzle)
        if stage==0:
            # Original first form's broad indigo diagonal mask extends
            # through both eye sockets into the cheek and leaves a
            # clean narrow ivory blaze. More than detached eye ovals.
            edge=.49+.13*t
            mask=smoothstep((.33-abs(abs(u)-edge))*10)*smoothstep((f+.36)*4)*smoothstep((.92-t)*6)
            blue=max(blue,.98*mask)
            white=clamp(.97*(1-blue)+.16*muzzle)
            orange=.66*dorsal*(1-blue)*(1-muzzle)*smoothstep((.50-t)*3)
        if stage==1:
            # The actual broad purple diagonal mask surrounds the eye
            # and cheek and leaves a narrow pale slash across the nose.
            edge=.48+.19*t
            mask=smoothstep((.35-abs(abs(u)-edge))*11)*smoothstep((f+.52)*4)*smoothstep((.96-t)*6)
            blue=max(blue,.99*mask)
            white=clamp(.96*(1-blue)+.10*muzzle)
            orange=.82*dorsal*(1-blue)*(1-muzzle)*smoothstep((.60-t)*3)
        return (x,yy,z),pigment(white*(1-orange),orange,.92*blue if stage<2 else .77*blue)
    mesh_part(species,'tapered white-blaze navy-mask badger skull','head',38,34,skull,0)
    for side in (-1,1):
        def ear(t,a):
            u,f=math.cos(a),math.sin(a);r=wave(t)**.50
            x=side*(18+4*t)+7*r*u
            yy=57+15*t
            z=gap+6+3*t+6*r*f
            inner=smoothstep((f-.10)*3.2)
            return (x,yy,z),pigment(.83*(1-inner),.18*(1-inner),.95*inner)
        mesh_part(species,'cupped short badger ear','head',22,24,ear,0)
        # A sculpted dark eye-cheek root sits directly behind the native
        # moving pupil's rear extent, preserving a real orbital contact
        # through blinking rather than a floating pupil or sticker.
        def orbit(t,a):
            u,f=math.cos(a),math.sin(a);r=wave(t)**.54
            x=side*12+6.2*r*u
            yy=44+11*t
            z=gap+37.1+3.1*r*f
            rim=smoothstep((abs(u)-.58)*5)
            return (x,yy,z),pigment(.15*rim,.05,.84*(1-rim*.40))
        mesh_part(species,'integrated dark orbital cheek root','head',18,20,orbit,0)
        # Strong broad forearms with the actual flattened excavating paw;
        # the adult's force ridge braces the wrist. Rear feet remain in
        # a lower compact quadruped stance.
        fore='foot_left' if side<0 else 'foot_right';hind='hind_left' if side<0 else 'hind_right'
        x=width+7
        def frontcol(t,u,f):
            pale=smoothstep((f+.2)*3)
            if stage==2:
                # A broad diagonal load-plane shadow, not a wrist cuff.
                crease=smoothstep((.103-abs(t+.14*u-.48))*9)
                pale*=1-.75*crease
            dark=max(1-pale,smoothstep((-f-.02)*3))
            return pigment(.045,.93*pale,.93*dark) if stage==2 else pigment(.045,.93*smoothstep((f+.20)*3),.93*smoothstep((-f-.02)*3))
        hindcol=lambda t,u,f:pigment(.035,.29*smoothstep(f),.95)
        if stage==2:
            raised=side<0
            ctrl=[(side*(width-8),56 if raised else 49,gap-8),(side*(width+2),42 if raised else 32,gap+(0 if raised else 7)),(side*x,15,gap+13)]
            curve(species,'powerful excavating forelimb',fore,26,22,ctrl,
                lambda t:(23.0 if raised else 21.8)-9.4*t,lambda t:15.3-3.1*t,frontcol)
        else:
            curve(species,'powerful excavating forelimb',fore,26,22,[(side*(width-7),51,gap-6),(side*(width+1),35,gap+1),(side*x,15,gap+13)],lambda t:(16+stage)-2*t,lambda t:(13+stage)-1.2*t,frontcol)
        curve(species,'compact bent braced hind limb',hind,25,21,[(side*23,42,-gap),(side*26,29,-gap-6),(side*29,9,-gap-6)],lambda t:14-4*t,lambda t:11-3*t,hindcol)
        for front,owner,xx,z in [(True,fore,x,gap+14),(False,hind,29,-gap)]:
            def pad(t,a):
                u,f=math.cos(a),math.sin(a);r=wave(t)**.44
                broad=(17+3*stage) if front else 14
                xcoord=side*xx+r*broad*u
                yy=1+(25 if front else 13)*t+r*1.5*f
                zz=z+r*(18+1*stage if front else 17)*f
                digit_seam=(.5+.5*math.cos(3*PI*u))**9
                dark=.76+.18*digit_seam
                return (xcoord,yy,zz),pigment(.05,.32*(1-dark),.94*dark)
            mesh_part(species,'flattened broad earth-shear paw' if front else 'rounded rear brace paw',owner,24,24,pad,0)
        for j in (-1,0,1):
            # Broad individual curved ivory claws, authentic geometry
            # with chisel-like tips and actual rooted connection.
            ctrl=[(side*x+j*9,16,gap+23),(side*x+j*10,10,gap+30+2*stage),(side*x+j*11,2,gap+38+4*stage)]
            if stage==1:
                curve(species,'individual ivory earth-shear claw',fore,17,16,ctrl,lambda t:6.7-3.8*t,lambda t:4.8-2.7*t,
                      lambda t,u,f:pigment(.96*smoothstep((t-.10)*4),.025,.95*(1-smoothstep((t-.10)*4))))
            else:
                curve(species,'individual ivory earth-shear claw',fore,17,16,ctrl,lambda t:6.7-3.8*t,lambda t:5.3-3.0*t,lambda t,u,f:pigment(.93,.04,.035))
        for j in range(stage):
            # Adult bracing cuff is curved and flattened into the arm,
            # native foreleg owner so the plates move with wrist.
            def cuff(t,a):
                u,f=math.cos(a),math.sin(a);r=wave(t)**.49
                xx=side*(width+4)+r*(18-1.4*t)*u
                yy=23+j*11+15*t+3*r*f
                zz=gap+6-j*7+15*r*f
                edge=smoothstep((abs(u)-.70)*5)
                return (xx,yy,zz),pigment(.06*edge,.93*(1-edge),.95*edge)
            if stage==2:
                # Same four attachment-owned surfaces, but each is an
                # oblique tapered muscle/fur crest embedded in the wedge,
                # never a ring-shaped wrist cuff or detached armor.
                high=7 if side<0 else 0
                offset=(j-1)*7
                ctrl=[(side*(width-5),49+high-4*j,gap-4+offset),
                      (side*(width+7),37+high-4*j,gap+4+offset),
                      (side*(width+9),26+7*(1-j),gap+12+offset),
                      (side*(x+2),19+3*(1-j),gap+17+offset)]
                def muscle(t,u,f):
                    top=smoothstep((f+.18)*3)
                    dark=smoothstep((-f+.17)*2.8)
                    return pigment(.08*top,.95*top,.85*dark*(1-top))
                curve(species,'curved force-bending forearm guard ridge',fore,26,24,ctrl,
                      lambda t:(8.1-3.9*t),lambda t:(3.3-1.7*t),muscle)
            elif stage==1:
                ctrl=[(side*(width-4),47,gap-4),(side*(width+7),38,gap+10),
                      (side*(width+13),28,gap+17),(side*(x+1),21,gap+17)]
                def middle_muscle(t,u,f):
                    top=smoothstep((f+.23)*3)
                    return pigment(.04*top,.96*top,.94*(1-top))
                curve(species,'curved force-bending forearm guard ridge',fore,26,24,ctrl,
                      lambda t:8.8-3.8*t,lambda t:4.3-1.9*t,middle_muscle)
            else:
                mesh_part(species,'curved force-bending forearm guard ridge',fore,26,24,cuff,0)
    # Actual short curved brush on original native tail owner. Its root
    # and tip trace the source badger silhouette.
    col=lambda t,u,f:pigment(.04,.91*(1-smoothstep((t-.35)*2.6)),.95*smoothstep((t-.35)*2.6))
    reach=depth+20+stage*4
    curve(species,'short curved bracing badger brush','brush',28,24,[(0,36,-gap),(1,35,-depth-8),(8,27,-reach),(11,22,-reach)],lambda t:(12+stage)-5*t,lambda t:9-3.3*t,col)

scene['source']='Original native Minnesota MN_348/349/350 badger earth-shear family. Actual low shoulder railed anatomy, original white/navy striped face, articulated digging claws and brace tail. Native dynamic eye/nose/jaw and motion owners preserved.'
(out/'badger-family.json').write_text(json.dumps(dict(schema=1,parts=parts),separators=(',',':'))+'\n',encoding='utf8')
bpy.ops.wm.save_as_mainfile(filepath=str((out/'badger-family.blend').resolve()),compress=True)
print('parts',len(parts),'vertices',sum(len(p['positions'])for p in parts),'triangles',sum(len(p['indices'])//3 for p in parts))

