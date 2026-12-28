"""Original Minnesota mill spirit family: husked oat grain, radial furrowed millstones and loose flour curls."""
import bpy,bmesh,json,math,sys
from pathlib import Path
PI=math.pi
out=Path(sys.argv[sys.argv.index('--')+1]);out.mkdir(parents=True,exist_ok=True)
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
scene=bpy.context.scene;coll=bpy.data.collections.new('Northstar · original Minnesota mill spirit family');scene.collection.children.link(coll)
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
 words={'oatlet':(13051,5422),'millimp':(12952,7467),'flourgeist':(22298,17740)}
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
  q=p+r*(width(t)*u*lateral+depth(t)*f*normal)
  # Keep original ghost extent at the real wrist/hover support.
  if species=='flourgeist' and name=='millstone bound trailing flour curl':
   side=-1 if joint=='tip_left' else 1
   if q.x*side>39:
    q.x=side*39+(q.x-side*39)*((68.08993-39)/(67.59707-39) if side<0 else (67.97730-39)/(67.60145-39))
  if species=='flourgeist' and name=='long curling central flour-dust tail' and q.y<0:
   q.y*=4.80832/4.74443
  return tuple(q),colour(t,u,f)
 mesh_part(species,name,joint,rows,sides,sample,0)


for stage,species in enumerate(('oatlet','millimp','flourgeist')):
    small=stage==0;ghost=stage==2
    # Tapered grain kernel with a genuine asymmetric split hull seam.
    # Flourgeist replaces the solid grain with a flowing flour-dust shroud.
    def hull(t,a):
        u,f=math.cos(a),math.sin(a);r=wave(t)**(.59 if small else .52)
        seam=math.exp(-((u-.11+.29*t)/.115)**2)*smoothstep((f+.15)*3)
        crease=(.5+.5*math.cos(6*a+4*t))**8
        if ghost:
            # One descending stream of flour. The original sprite's
            # shroud winds diagonally into a narrow waist, not a smooth
            # solid ghost dress; raised scallops follow the curled flow.
            curl=math.sin(12*t+3*a)
            x=13*math.sin(9*t)+r*(8+21*t+3.8*curl)*u
            yy=4+63*t+3.2*r*f*math.sin(5*t)
            z=r*(8+16*t+2.7*curl)*f
            shade=.12+.63*(.5+.5*curl)**5+.13*crease
            return (x,yy,z),pigment(.98*(1-shade),.78*shade,.22*shade)
        x=3*math.sin(5*t)+r*(20+3*stage-2*seam)*u
        yy=12+53*t+3*r*f
        z=r*(18-2*seam-1.5*crease)*f
        dark=clamp(.26*crease+.48*seam+.14*(1-t))
        return (x,yy,z),pigment(.12*smoothstep(f),.93*(1-dark),.95*dark)
    mesh_part(species,'spiralling lower flour shroud' if ghost else 'tapered grain kernel torso with split seam','body',38,38,hull,0)
    def skull(t,a):
        u,f=math.cos(a),math.sin(a);r=wave(t)**(.52 if ghost else .56)
        crease=(.5+.5*math.cos(7*a+10*t))**8
        x=r*(21+1.5*ghost)*u
        yy=41+43*t+2*r*f
        z=6+r*(16.5+1.2*ghost)*f
        center=smoothstep((f-.04)*3.5)*smoothstep((.91-t)*4)
        if ghost:
            shade=.22*(1-center)+.21*crease
            return (x,yy,z),pigment(.95*(1-shade*.72),.63*shade,.19*shade)
        shade=.17+.24*(1-center)+.24*crease
        return (x,yy,z),pigment(.21*center,.93*(1-shade),.93*shade)
    mesh_part(species,'curved flour spirit face' if ghost else 'rounded grain head with short husk grooves','head',34,34,skull,0)
    # Sweeping original oat awns. Grain imp has three smooth tapered
    # spikes; Millimp's two asymmetrical split awns bend over his mill;
    # the ghost has the same three elongated white drifting flour tips.
    def awncol(t,u,f):
        shaft=smoothstep((.14-abs(u))*6)
        crease=(.5+.5*math.cos(6*PI*u+8*t))**8
        edge=smoothstep((abs(u)-.70)*5)
        if ghost:return pigment(.92*(1-edge*.60),.64*edge+.18*shaft,.16*crease)
        return pigment(.16*shaft,.95*(1-.64*edge-.21*crease)*(1-.12*shaft),.93*max(edge*.70,crease*.30))
    if stage==1:
        ctrls=[ [(-8,68,10),(3,85,6),(15,101,-5),(23,106,-13)],[(3,67,4),(16,82,-1),(26,91,-9),(32,94,-14)] ]
    else:
        ctrls=[[(i*5,66,7),(i*5+7,81,6),(12+i*9,96-i*i*4,4),(16+i*11,104-i*i*9,2)] for i in (-1,0,1)]
    for ctrl in ctrls:
        curve(species,'swept tapering oat awn' if not ghost else 'swept white flour crest wisp','crest',28,22,ctrl,lambda t:(11 if stage==1 else 9)-4*t,lambda t:3.9-1.9*t,awncol)
    for side in (-1,1):
        arm='left' if side<0 else 'right';tip='tip_left' if side<0 else 'tip_right'
        # Underlying living husk arm/ghost flourish retains exact native
        # arm root and tip wrist. Millstones are actually tip-owned.
        curve(species,'curved mill arm husk' if not ghost else 'curling flour dust shoulder',arm,27,23,[(side*8,37,2),(side*17,43,2),(side*26,51,0),(side*44,54,7)],lambda t:11-3*t,lambda t:7-2.2*t,awncol)
        if small:
            curve(species,'small second flexible oat husk arm',arm,25,20,[(side*8,33,1),(side*22,38,3),(side*40,39+4*side,7)],lambda t:8-2.6*t,lambda t:4-1.8*t,awncol)
        else:
            # Authentic closed millstone profile with a central sunken
            # bowl/axle socket, bevelled rim, and genuine radial grinding
            # furrows incised into its face (not applied texture decals).
            profile=[(18,0),(19,16),(22,22),(30,23),(39,23),(45,21),(47,17),(47,9),(44,6),(43,4),(43,0)]
            def stone(t,a):
                v=t*(len(profile)-1);i=min(len(profile)-2,int(v));u=v-i
                x=(1-u)*profile[i][0]+u*profile[i+1][0]
                radius=(1-u)*profile[i][1]+u*profile[i+1][1]
                if ghost:radius*=1+.025*math.cos(12*a)
                radius*=1+.018*math.cos(27*a+radius*.49)*math.sin(21*t)
                furrow=(.5+.5*math.cos(9*a+.16*radius))**12
                pits=(.5+.5*math.cos(23*a+radius*.61))**8
                face=smoothstep((t-.52)*6)*smoothstep((radius-4)/6)
                x-=1.7*furrow*face+.46*pits*face
                edge=smoothstep((radius-18)/4)
                light=clamp(.74*edge+.45*face*(1-furrow)-.26*pits)
                if ghost:
                    pale=.60*face*(1-furrow)+.12*edge*(1-pits)
                    return (side*x,51-radius*math.cos(a),radius*math.sin(a)),pigment(.13*pale,.85*pale,.95*(1-pale))
                return (side*x,51-radius*math.cos(a),radius*math.sin(a)),pigment(.06*light,.92*light,.95*(1-light))
            mesh_part(species,'engraved recessed grinding millstone disc',tip,44,50,stone,0)
            if not ghost:
                def axle(t,a):
                    u,f=math.cos(a),math.sin(a);r=wave(t)**.27
                    rad=6*r/(u**4+f**4)**.25
                    return (side*(40+15*t),51+rad*u,rad*f),pigment(.04,.75*smoothstep((t-.25)*3),.92*(1-smoothstep((t-.25)*3)))
                mesh_part(species,'square seated millstone axle spindle',tip,20,26,axle,0)
            else:
                # Ghost powdered drifts remain physically tied to the
                # spinning stone tips and approximate original curling
                # lower ectoplasmic flour arms on both sides.
                curve(species,'millstone bound trailing flour curl',tip,30,24,[(side*39,51,3),(side*44,68,1),(side*57,66,4),(side*63,52,9),(side*52,44,12),(side*60,30,14),(side*49,14,16)],lambda t:6.5-3.0*t,lambda t:3.5-1.8*t,awncol)
        if not ghost:
            foot='foot_left' if side<0 else 'foot_right'
            curve(species,'short grain imp foot stem',foot,24,22,[(side*7,34,0),(side*14,19,3),(side*19,9,3)],lambda t:8.2+1*t,lambda t:8.5-.7*t,awncol)
            def footshape(t,a):
                u,f=math.cos(a),math.sin(a);r=wave(t)**.53
                return (side*21+r*13*u,1+14*t,r*16*f+8),pigment(.09,.83*(1-.28*t),.91*.28*t)
            mesh_part(species,'rounded husked grain foot pad',foot,25,26,footshape,0)
        if small:
            curve(species,'long layered dorsal seed husk','body',28,24,[(0,17,-4),(side*14,40,-10),(side*18,76,-12)],lambda t:13-4*t,lambda t:4-1.8*t,awncol)
        elif not ghost:
            curve(species,'crossing thick grain husk sheath','body',30,24,[(side*7,20,-5),(-side*6,37,-14),(side*9,55,-17),(side*19,70,-12)],lambda t:14-4*t,lambda t:4.5-1.7*t,awncol)
    if ghost:
        # Wispy flour tail curls twice but stays physically continuous with
        # shroud; note a hovering ghost has no fabricated ground legs.
        curve(species,'long curling central flour-dust tail','body',34,26,[(2,26,0),(11,21,-1),(-5,12,2),(12,-1,6),(24,10,10)],lambda t:12-9.5*t,lambda t:6.5-4.8*t,awncol)
        curve(species,"short secondary drifting flour tendril","body",27,20,[(-5,27,2),(-16,20,1),(-22,15,4),(-11,9,5),(-23,7,8)],lambda t:6-4.5*t,lambda t:3.0-1.7*t,awncol)

scene['source']='Original MN_028/029/030 Minnesota grain mill family. Grain hull seams, real radial grinding furrows and central recessed stone sockets, ghost white flour shroud and connected wisp tail. Native normal/shiny pigment weights and original animation joint ownership.'
(out/'mill-spirit-family.json').write_text(json.dumps(dict(schema=1,parts=parts),separators=(',',':'))+'\n',encoding='utf8')
bpy.ops.wm.save_as_mainfile(filepath=str((out/'mill-spirit-family.blend').resolve()),compress=True)
print('parts',len(parts),'vertices',sum(len(p['positions'])for p in parts),'triangles',sum(len(p['indices'])//3 for p in parts))
