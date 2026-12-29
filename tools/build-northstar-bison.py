"""Original Minnesota bison herd family: grounded cloven hooves, rising hump, shaggy coat and native electric markings."""
import bpy,bmesh,json,math,sys
from pathlib import Path
PI=math.pi
out=Path(sys.argv[sys.argv.index('--')+1]);out.mkdir(parents=True,exist_ok=True)
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
scene=bpy.context.scene;coll=bpy.data.collections.new('Northstar · original Minnesota bison herd family');scene.collection.children.link(coll)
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
 words={'sodcalf':(10872,4364),'rumblehide':(8759,5353),'thundraze':(6975,6410)}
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
  w,d=width(t),depth(t)
  if species=='thundraze' and name=='swept shaggy shoulder mane lock':
   # Actual layered hair curls, not smooth ropes. Flatten the thickness
   # and form two flowing locks along each existing shoulder centerline;
   # roots and tips remain on the unchanged body owner.
   fur=(.5+.5*math.cos(5*a+14*t))**3*wave(t)
   w*=1+.16*fur
   d*=.70+.20*fur
  if species=='rumblehide' and name=='swept shaggy shoulder mane lock':
   # Juvenile adult bison has a lower, heavier fur cloak than the
   # lightning adult: broad tapered shaggy locks with a dark seam.
   fur=(.5+.5*math.cos(4*a+11*t))**4*wave(t)
   w*=1+.10*fur
   d*=.80+.14*fur
  if species=='rumblehide' and name=='weight bearing bison leg':
   # Robust woolly upper limb, natural flexed hock, and narrow cannon
   # into untouched cloven hooves. The real centerline and owners remain.
   fur=(.5+.5*math.cos(5*a+12*t))**4
   upper=smoothstep((.66-t)*2.8)
   hock=math.exp(-((t-.61)/.14)**2)
   w*=.78+.28*upper+.08*hock*fur
   d*=.84+.20*upper+.05*hock*fur
  if species=='thundraze' and name=='weight bearing bison leg':
   # The muscular upper leg meets the mane; the visible lower shin
   # tapers before the existing separate cloven toes. Sculpt the hock
   # and a narrow tufted cuff directly, not a stacked cylinder.
   tuft=(.5+.5*math.cos(6*a+15*t))**4
   upper=smoothstep((.62-t)*3.2)
   cuff=math.exp(-((t-.84)/.095)**2)
   w*=.80+.22*upper+.14*cuff*tuft
   d*=.88+.13*upper+.10*cuff*tuft
  original_horn_y=None
  if species=='thundraze' and name=='upturned solid keratin bison horn':
   # Preserve the exact native wide lateral horn root and maximal
   # width ring. Sharpen the rising distal keratin blades instead
   # of ending in rounded cylindrical fingers.
   original_horn_y=(p+r*(w*u*lateral+d*f*normal)).y
   taper=smoothstep((t-.55)/.38)
   w*=1-.36*taper;d*=1-.44*taper
  pos=p+r*(w*u*lateral+d*f*normal)
  if original_horn_y is not None:pos.y=original_horn_y
  return tuple(pos),colour(t,u,f)
 mesh_part(species,name,joint,rows,sides,sample,0)


# F051's adult has THREE bold connected lightning fur planes that
# wrap the dark hump, not sparse high-frequency gold dabs. Each
# angular tooth is an authored transverse coat line: exact four
# native inks, no emission or separate lightning props.
def zig(q):
    return 1-4*abs((q%1)-.5)
def thunder_planes(t,a):
    f=math.sin(a)
    around=(a%math.tau)/math.pi
    flank=smoothstep((f+.30)*3.6)
    gold=0.;relief=0.
    for i,base in enumerate((.23,.46,.69)):
        center=base+.045*zig(3.0*around+.21*i)+.018*zig(6.0*around+.43*i)
        distance=abs(t-center)
        stripe=smoothstep((.057-distance)/.014)*flank
        # A low physical fur crest traces each continuous angular
        # edge while remaining inside the existing hump silhouette.
        edge=math.exp(-((t-center-.042)/.021)**2)*flank
        gold=max(gold,stripe);relief=max(relief,edge)
    return gold,relief

def thunder_coat(t,a):
    # The packed adult's back has three broad connected lightning
    # chevrons, not narrow serrations lost in rear-facing native light.
    # Keep the existing physical sculpt relief independently intact.
    around=(a%math.tau)/math.pi
    flank=smoothstep((math.sin(a)+.36)*3.6)
    return max(smoothstep((.063-abs(t-base-.075*zig(2*around+.12*i)-.012*zig(4*around+.22*i)))/.013)*flank for i,base in enumerate((.23,.46,.69)))

for stage,species in enumerate(('sodcalf','rumblehide','thundraze')):
    calf=stage==0;storm=stage==2;fore=26+stage*3;back=-22-stage*5
    # Bison family has a high shoulder hump, sloping dorsal spine and
    # distinctly smaller rear quarter, not a stack of spherical bodies.
    def torso(t,a):
        u,f=math.cos(a),math.sin(a);r=wave(t)**.52
        shoulder=math.exp(-((t-.70)/.29)**2)
        hump=(16+12*stage)*shoulder
        shag=(.5+.5*math.cos(12*a+24*t))**5
        lock=(.5+.5*math.cos(19*a-12*t))**7
        front=smoothstep((t-.26)*2.8)
        width=(20+14*shoulder+stage*2)*r
        x=width*u*(1+.04*shag*front)
        yy=37+11*shoulder+r*f*(19+hump*.79)+shag*2.6*front*r*max(0,f)
        z=back-23+(fore-back+48)*t
        # The lightning pattern is an actual bright zigzag around the adult
        # shoulder on both flanks, echoing source bands not generic sparks.
        if storm:
            # The old body belly touched the ground lower than the
            # actual hooves. Raise the real ventral barrel into a
            # weight-bearing animal shape, retaining the existing high
            # shoulder, rear taper and leg root attachment.
            if yy<26: yy=26-(26-yy)*.28
            gold=thunder_coat((z+24)/82,a)
            # The underlying pelt retains the same broad lightning
            # paths when a small sliver is visible between mane locks.
            return (x,yy,z),pigment(.012*lock,.985*gold+.045*(1-gold),.94*(1-gold))
        if stage==1:
            if yy<23: yy=23-(23-yy)*.43
            # Rumblehide's pixel artwork has an ochre rump and upper
            # flanks, separated from the dark shoulder by a sharp
            # ragged pelt line. Keep the belly naturally dark.
            gold=smoothstep((.62-t+.055*zig(3*a/math.pi))/.12)*smoothstep((f+.59)*5)
            light=.94*gold+.055*(1-gold)
            return(x,yy,z),pigment(.012*lock,.98*light,.96*(1-light))
        light=clamp((.82 if calf else .68)*(1-front*.6)+.13*lock*(1-front))
        dark=max(.88*(1-light),.27*front*shag)
        return (x,yy,z),pigment(.04*lock,.96*light,.94*dark)
    mesh_part(species,'continuous sloping bison shoulder and low rump','body',36,34,torso,0)
    def mantle(t,a):
        u,f=math.cos(a),math.sin(a);r=wave(t)**.57
        droop=(.5+.5*math.cos(12*a+16*t))**6
        fine=(.5+.5*math.cos(24*a-25*t))**7
        hump=(14+10*stage)*wave(t)
        x=u*r*(33+2*stage+1.6*droop)
        yy=51+3*t+r*f*(23+hump*.72)+r*(2.2*droop+.7*fine)*max(0,f)-r*4.5*droop*max(0,-f)
        z=back+8+(fore-back+18)*t
        if storm:
            _,edge=thunder_planes(t,a)
            gold=thunder_coat(t,a)
            x+=u*r*.85*edge
            yy+=r*f*1.4*edge
            # Preserve the original exact mature physical height.
            yy=51.+(yy-51.)*.977165
            # The lower shaggy cloak follows the new belly clearance;
            # its original highest ridge and three gold planes stay put.
            if yy<25: yy=25-(25-yy)*.34
            # Exact original yellow ink fills broad crest stripes;
            # dark fur separates them clearly in every oblique view.
            light=.98*gold+.04*(1-gold)
            return (x,yy,z),pigment(.016*fine,.98*light,.96*(1-light))
        if stage==1:
            if yy<22: yy=22-(22-yy)*.42
            # Real warm, swept fur planes on Rumblehide are dark brown
            # and naturally curved across the mane, not the mature
            # adult's golden thunder zigzags.
            ridge=0.
            for i,k in enumerate((.24,.47,.70)):
                line=k+.075*math.sin(2*a+i*.6)
                ridge=max(ridge,smoothstep((.078-abs(t-line))/.024)*smoothstep((f+.35)*2.9))
            x*=1+.055*ridge
            # The middle stage is a dark shaggy cloak with broken warm
            # ochre tufts on the crest and flank edges, not three broad
            # Thundraze thunder bands. Keep existing relief continuous.
            cap=smoothstep((f-.84-.065*zig(t*8))/.105)
            edge=smoothstep((.19-abs(t-.23-.045*zig(a*2)))/.065)*smoothstep((f+.25)*2.3)
            tip=smoothstep((fine-.57)*4.4)*smoothstep((f-.12)*2)*.63
            light=.06+.90*max(cap*(1-.65*droop),edge*.58,tip)
            return(x,yy,z),pigment(.016*fine,.99*light,.97*(1-light))
        light=(.58 if calf else .46)*(1-.44*droop)
        return (x,yy,z),pigment(.018*fine,.95*light,.96*(1-light))
    mesh_part(species,'continuous layered shaggy high bison mane','body',64 if storm else 34,48 if storm else 32,mantle,0)
    # Shaggy front shoulder cloak. Several closed swept curls taper
    # together into a single mane silhouette; fine ridges sculpt fur,
    # lighter hair tips and darker roots follow the actual color banks.
    for side in (-1,1):
        for j in range(1+stage):
            z=fore+7-j*10
            ctrl=[(side*15,65+stage*5,z),(side*(30+stage),65+stage*5-j*2,z),(side*(33+stage),46,z-3),(side*(33+stage),28-j*2,z-7)]
            def coat(t,u,f):
                locks=(.5+.5*math.cos(5*PI*u+13*t))**9
                gold=0
                if storm:
                    # Restore dark shoulder fur and one bold angular
                    # stripe on each overlapping lock, continuing the
                    # corresponding three hump planes.
                    line=.36+.17*zig((u+1)*1.35+j*.17)
                    gold=smoothstep((.105-abs(t-line))/.035)
                    return pigment(.02*locks,.98*gold+.06*(1-gold),.95*(1-gold))
                if stage==1:
                    # Dark shoulder shafts, two warmer jagged lateral
                    # fur strands and lower pointed ochre ends.
                    tip=smoothstep((t-.66+.08*zig(2.5*u+j*.3))/.17)
                    ribbon=smoothstep((.21-abs(abs(u)-.62+.08*zig(t*5)))/.09)*smoothstep((t-.22)*4)
                    light=.05+.91*max(tip*.83,ribbon*.82)
                    return pigment(.01*locks,.99*light,.97*(1-light))
                light=(.80 if calf else .48)*(1-.70*t)*(1-.40*locks)
                return pigment(.035*locks,.94*light,.94*(1-light)+.02*locks)
            curve(species,'swept shaggy shoulder mane lock','body',24,18,ctrl,lambda t:9-5.6*t,lambda t:6-3.1*t,coat)
    # A broad muzzle, true horn roots and forehead forehead hair. Native
    # expressive eyes and lower lip remain dynamic Rust geometry.
    def skull(t,a):
        u,f=math.cos(a),math.sin(a);r=wave(t)**.49
        tuft=(.5+.5*math.cos(9*a+23*t))**8
        x=r*(27+2*stage-10*t)*u*(1+.045*tuft)
        yy=54-8*t+f*r*(24-10*t)+2*tuft*r*max(0,f)
        z=fore+1+45*t
        nose=smoothstep((t-.57)*5)
        light=(.84 if calf else .55)*(1-nose)*(.82+.16*tuft)
        stroke=0
        if stage==1:
            # Gold cap over the brow and a large temple/cheek plane,
            # read equally on each side in the native opposing camera.
            # Dark nose and muzzle are a crisp natural division.
            cap=smoothstep((f-.16+.08*zig(5*t))/.19)
            cheek=smoothstep((abs(u)-.48)/.24)*smoothstep((t-.18)/.14)*smoothstep((.91-t)/.18)*smoothstep((f+.58)/.25)
            blaze=max(cap,cheek)*smoothstep((.94-t)/.13)
            light=.07+.92*blaze
            return(x,yy,z),pigment(.015*tuft,.99*light,.97*(1-light))
        if storm:
            stroke=smoothstep((.21-abs(f-(.55-.3*abs(u))))*7)*smoothstep((t-.18)*4)*smoothstep((.90-t)*4)
            flash=smoothstep((.20-abs(u-.27*math.sin(10*PI*t)))*9)*smoothstep((f-.38)*4)*smoothstep((t-.15)*5)*smoothstep((.86-t)*5)
            # Broad luminous cheek plane under the eyes and forward
            # of the heavy dark shoulder, as on the original back sprite.
            temple=smoothstep((abs(u)-.48)/.20)*smoothstep((t-.28)/.15)*smoothstep((.92-t)/.12)
            temple*=smoothstep((f+.63)/.26)
            forehead=smoothstep((f-.14+.10*zig(2.5*t))/.16)*smoothstep((t-.14)/.14)*smoothstep((.90-t)/.12)
            cheek=temple*(.92+.08*tuft)
            # The actual lateral cheek swells just below the retained
            # dynamic eye line, creating a distinct golden facial plane.
            spread=3.1*temple*smoothstep((.20-f)/.55)
            x+=math.copysign(spread,u)
            yy-=2.1*temple*(1-smoothstep((f+.22)/.60))
            light=.045+.95*max(cheek,forehead,stroke,flash)
            return (x,yy,z),pigment(.012*tuft,.99*light,.97*(1-light))
        light=max(light,stroke)
        return (x,yy,z),pigment(.04*tuft,.96*light,.92*(1-light))
    mesh_part(species,'heavy tapering muzzle and horn-bearing skull','head',32,32,skull,0)
    # Short shaggy chin becomes the great bison beard.
    curve(species,'tapered shaggy chin beard','head',28,24,[(0,42,fore+28),(0,32,fore+29),(0,19 if calf else 12,fore+25)],lambda t:(11 if calf else 14)-6*t,lambda t:8-3*t,lambda t,u,f:pigment(.025,.25*(1-t),.93))
    for side in (-1,1):
        def ear(t,a):
            u,f=math.cos(a),math.sin(a);r=wave(t)**.62
            x=side*(20+19*t)+r*5*u
            yy=61-3*t+r*5*f
            z=fore+15-6*t+3*r*f
            rim=smoothstep((abs(u)-.4)*3)
            if storm:
                cap=smoothstep((t-.14)/.18)*smoothstep((f+.26)/.42)
                gold=max(rim*.82,cap*.96)
                return (x,yy,z),pigment(.04*cap,.98*gold,.96*(1-gold))
            return (x,yy,z),pigment(.02,.79*rim,.9*(1-rim))
        mesh_part(species,'low padded rounded bison ear','head',23,22,ear,0)
        horn=(20,37,47)[stage]
        ctrl=[(side*16,60,fore+15),(side*(horn+3 if calf else horn+12),65,fore+20),(side*(horn+2 if calf else horn+6),71+stage*10,fore+15),(side*(horn-7 if calf else horn-4),74+stage*11,fore+11)]
        # Horn has genuine longitudinal keratin ridges and near-black
        # root, then original ivory or gold sweeping tip.
        def horncol(t,u,f):
            rib=(.5+.5*math.cos(6*PI*u))**9
            bright=smoothstep((t-.07)*2.8)*(1-.17*rib)
            if storm:
                # Dark base, saturated yellow keratin blade and the
                # strong ivory tip from the packed original silhouette.
                ivory=smoothstep((t-.56)/.31)*(.85+.15*max(0,f))
                return pigment(.96*ivory,.99*bright*(1-ivory),.96*(1-bright)*(1-ivory))
            return pigment(bright*.96,bright*.12,.95*(1-bright)+.15*rib)
        curve(species,'upturned solid keratin bison horn','head',31,24,ctrl,lambda t:(7 if calf else 9)-5.6*t,lambda t:(6.5 if calf else 8)-4.7*t,horncol)
        # Four cloven hooves and articulated muscular legs, with shoulders
        # front legs stocky and back legs narrower and bent.
        for front in (True,False):
            owner=('foot_' if front else 'hind_')+('left' if side<0 else 'right')
            z=fore-4 if front else back;xx=21 if front else 19
            ctrl=[(side*xx,44,z),(side*(xx+3),30,z+(2 if front else -4)),(side*(xx+4),17,z-5),(side*(xx+4),8,z-4)]
            if stage==1 and not front:
                # Bend the adult juvenile hock into a real rear-leg
                # S-profile while preserving root and toe endpoint.
                ctrl=[(side*(xx-2),46,z+1),(side*(xx+3),30,z-7),(side*(xx+4),17,z-1),(side*(xx+4),8,z-4)]
            def legcol(t,u,f):
                hair=(.5+.5*math.cos(6*PI*u+18*t))**8
                light=(.69 if calf else .42)*(1-.35*t)
                if stage==1:
                    # Strong gold forearm and hind thigh, sharp lower
                    # dark cuff with an irregular edge at the fetlock.
                    plane=smoothstep((.86-t+.04*zig(2.8*u))/ .13)
                    light=.08+.90*plane*(.86+.14*hair)
                if storm:
                    # Original adult has small actual golden cuff
                    # accents on its black weight-bearing limbs.
                    cuff=smoothstep((.10-abs(t-.84))/.05)*(.55+.45*hair)
                    # Distinct foreleg thunder tongues and bright
                    # angled ankle cuff, grounded toe split unchanged.
                    flank=smoothstep((abs(u)-.37)/.36)*smoothstep((.72-t)/.20)*smoothstep((t-.16)/.18)
                    light=.045+.94*max(cuff,flank*(.86+.14*hair))
                return pigment(.02,.94*light,.95*(1-light)+.03*hair)
            curve(species,'weight bearing bison leg',owner,24,20,ctrl,lambda t:(13 if front else 11)-5*t,lambda t:10-3.5*t,legcol)
            # Each hoof has two physically separate rounded cloven digits
            # merging at the fetlock, rather than a flat texture cleft.
            for digit in (-1,1):
                def hoof(t,a):
                    u,f=math.cos(a),math.sin(a);r=wave(t)**.31
                    x=side*(xx+4)+digit*4.2+r*(5.5-1.2*t)*u
                    # The adult's corrected belly no longer owns
                    # support. Its existing cloven toe is now the
                    # actual floor at the exact prior native minimum.
                    ground=.94922 if storm else 1.
                    yy=ground+(14-ground)*t
                    zz=z-3+r*(9.5-1.8*t)*f+1.5*(1-t)
                    shade=.84+.13*smoothstep((-f-.15)*3)
                    if stage==1:
                        # Pale keratin gleams on the toe tip only; the
                        # two actual dark split hoof owners remain.
                        ivory=.82*smoothstep((.32-t)/.18)*smoothstep((f-.26)/.49)
                        return(x,yy,zz),pigment(ivory,.025*(1-ivory),.96*(1-ivory))
                    if storm:
                        ivory=.90*smoothstep((.31-t)/.17)*smoothstep((f-.19)/.45)
                        return (x,yy,zz),pigment(ivory,.025*(1-ivory),.96*(1-ivory))
                    return (x,yy,zz),pigment(.025*smoothstep(f),.06*(1-shade),.94*shade)
                mesh_part(species,'individual cloven bison hoof digit',owner,16,16,hoof,0)
    # Continuous native brush-owned low bison tail and layered fork tip.
    paint=lambda t,u,f:pigment(.02,.43*(1-smoothstep((t-.4)*3)),.93)
    curve(species,'bent bison brush tail','brush',28,22,[(0,52,back-4),(1,51,back-20),(10,36,back-28),(16,48,back-33)],lambda t:6-2*t,lambda t:5.5-1.8*t,paint)
    for j in range(1 if calf else 2):
        ctrl=[(7,45,back-24),(16-4*j,39+j*3,back-30),(21-7*j,56+j*2,back-35),(19+4*stage-8*j,62+j*4,back-35)]
        col=lambda t,u,f:pigment(.04,.92*smoothstep((t-.30)*2.5) if storm else .39*smoothstep(f),.93*(1-smoothstep((t-.3)*2.5)) if storm else .86)
        curve(species,'tapered tail brush hair tuft','brush',22,20,ctrl,lambda t:7-3*t,lambda t:6-2.3*t,col)

scene['source']='Original MN_104/105/106 Minnesota bison herd: native shaded shaggy hump and forequarters, real curling keratin horns, split cloven hooves and mature lightning coat markings. Native eyes and lower jaw dynamic geometry preserved.'
(out/'bison-family.json').write_text(json.dumps(dict(schema=1,parts=parts),separators=(',',':'))+'\n',encoding='utf8')
bpy.ops.wm.save_as_mainfile(filepath=str((out/'bison-family.blend').resolve()),compress=True)
print('parts',len(parts),'vertices',sum(len(p['positions'])for p in parts),'triangles',sum(len(p['indices'])//3 for p in parts))
