"""Original State Fair squeaky curd and batter-fist family, physically uneven curd and fried crust."""
import bpy,bmesh,json,math,sys
from pathlib import Path
PI=math.pi
out=Path(sys.argv[sys.argv.index('--')+1]);out.mkdir(parents=True,exist_ok=True)
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
scene=bpy.context.scene;coll=bpy.data.collections.new('Northstar · original State Fair curd family');scene.collection.children.link(coll)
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
 words={'curdlet':(14207,4565),'squeakurd':(6847,2321)}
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
  return tuple(p+r*(width(t)*u*lateral+depth(t)*f*normal)),colour(t,u,f)
 mesh_part(species,name,joint,rows,sides,sample,0)


# True uneven curd surface relief with pores and creases derived from
# deterministic geometry. Juvenile smooth dairy surfaces fold softly;
# mature fried batter has more granular uneven crust and pinched seams.
def crust_noise(t,a):
    coarse=.50*math.sin(8*a+14*t)+.30*math.cos(11*a-19*t)+.20*math.sin(17*a+23*t)
    pores=(.5+.5*math.cos(21*a+9*t))**6*(.5+.5*math.cos(28*t-2*a))**5
    return coarse,pores
for fighter,species in enumerate(('curdlet','squeakurd')):
    span=27 if fighter else 15
    def dairy(t,a):
        u,f=math.cos(a),math.sin(a);r=wave(t)**(.46 if fighter else .50)
        folds=math.cos(3*a+5*t)+.6*math.cos(5*a-3*t)
        grain,pores=crust_noise(t,a)
        lobe=2.9*folds+(2.1 if fighter else .9)*grain-(2.4 if fighter else .8)*pores
        seam=math.exp(-((t-.42-.05*math.cos(a))/.06)**2)*smoothstep((abs(u)-.4)*2)
        x=u*r*(24+3*fighter+lobe-1.8*seam)+3*math.sin(5*t)
        yy=11+52*t+2.5*r*math.sin(a+3*t)
        z=r*(20+2*fighter+lobe-1.8*seam)*f
        dark=clamp(.11+.21*max(0,-grain)+.30*pores+.20*seam+.13*smoothstep((.24-t)*4))
        shine=.17*smoothstep((f+.2)*3)*smoothstep((t-.35)*3)*(1-dark)
        return (x,yy,z),pigment(shine,.94*(1-dark)*(1-shine),.95*dark)
    mesh_part(species,'irregular pressed-curd torso','body',42,40,dairy,0)
    # The original rounded curd face has cheek lobes and a pinched crown;
    # face intentionally flatter in front, so actual native facial
    # expressions stay visible instead of buried in the authored skin.
    def skull(t,a):
        u,f=math.cos(a),math.sin(a);r=wave(t)**.48
        grain,pores=crust_noise(t,a)
        fold=math.cos(5*a+6*t)
        x=u*r*(27+1.6*fold+(1.4 if fighter else .6)*grain)+3*(t-.5)
        yy=40+39*t+1.9*r*math.cos(a+2*t)
        z=4+f*r*(21+1.5*fold+(1.6 if fighter else .6)*grain)
        # Flat facial plane at pupil positions. Preserve slight cheek
        # planes without planar floating decals or detached mask props.
        face=smoothstep((f-.15)*3)*smoothstep((1-abs(t-.50)*2.8))
        z=face*min(z,25.)+(1-face)*z
        shade=clamp(.18*max(0,-grain)+.33*pores+.18*(1-face)*(1-t)+.12*fighter)
        shine=.14*face+.13*smoothstep((t-.65)*4)
        return (x,yy,z),pigment(shine*(1-shade),.96*(1-shade)*(1-shine*.8),.94*shade)
    mesh_part(species,'pinched curd skull with expressive cheek planes','head',40,40,skull,0)
    # Native actual asymmetrical paired cheese pulls. Adult gains
    # deeper ridges and tighter hooked top, but no fabricated horns.
    for side in (-1,1):
        def crest(t,a):
            u,f=math.cos(a),math.sin(a);r=wave(t)**.54
            grain,pores=crust_noise(t,a)
            fold=2.3*math.cos(4*a+4*t)+(2 if fighter else .7)*grain-1.9*pores
            xx=side*(8+19*t+6*r)+r*(12+fold)*u
            yy=55+(35-4*side)*t+2.5*r*f+2*fighter*r*math.sin(a)
            zz=-3+12*t*t+r*(12+fold)*f
            toast=smoothstep((side*u-.15)*3)*smoothstep((t-.15)*3)
            shade=clamp(.22*toast+.24*pores+.13*fighter+.12*max(0,-grain))
            shine=.19*smoothstep((f+.1)*3)*smoothstep((t-.25)*3)
            return (xx,yy,zz),pigment(shine*(1-shade),.96*(1-shade)*(1-shine),.92*shade)
        mesh_part(species,'asymmetrical folded cheese ear pull','crest',36,36,crest,0)
        foot='foot_left' if side<0 else 'foot_right'
        col=lambda t,u,f:pigment(.04*smoothstep(f),.92*smoothstep((f+.45)*2),.88*smoothstep((-f+.21)*3))
        curve(species,'compressed short curd leg',foot,24,22,[(side*span*.50,30,0),(side*span*.78,18,3),(side*span,8,5)],lambda t:9-1.4*t,lambda t:8-1.1*t,col)
        def toe(t,a):
            u,f=math.cos(a),math.sin(a);r=wave(t)**.46
            grain,pores=crust_noise(t,a)
            x=side*span+r*(12.2+1.3*grain)*u+side*3*t
            yy=2+15*t+1.5*r*f
            z=7+16*r*f-7*t
            shade=.22*(1-t)+.20*pores+.12*max(0,-grain)
            return (x,yy,z),pigment(.08*smoothstep(f),.93*(1-shade),.95*shade)
        mesh_part(species,'flared soft curd toe','foot_left' if side<0 else 'foot_right',28,30,toe,0)
        arm='left' if side<0 else 'right'
        tip='tip_left' if side<0 else 'tip_right'
        if fighter:
            curve(species,'thick compressed batter wrist',arm,26,24,[(side*14,41,0),(side*25,40,4),(side*37,38,10)],lambda t:8.5+1.2*t,lambda t:8+1.2*t,col)
            # Two actual giant batter fists. Finger/clenched knuckle relief
            # is part of the surface, not boxing-glove spheres. Pores and
            # jagged crumb-like facets are real silhouette geometry.
            def fist(t,a):
                u,f=math.cos(a),math.sin(a);r=wave(t)**.44
                grain,pores=crust_noise(t,a)
                knuckles=(.5+.5*math.cos(4*PI*u+1.3*t))**5*smoothstep((t-.35)*4)*smoothstep((f+.6)*2)
                seam=math.exp(-((t-.32+.12*f)/.057)**2)
                thumb=math.exp(-((u-side*.70)/.23)**2-((t-.46)/.25)**2)
                width=17.5+3.3*knuckles+3.4*grain-2.6*pores-2.1*seam+3.6*thumb
                x=side*(42-1.5*t)+r*width*u
                yy=23+side*4+40*t+1.6*r*math.cos(a)
                z=17+r*(width-2.2)*f+2.2*thumb
                dark=clamp(.14+.32*max(0,-grain)+.28*pores+.25*seam)
                shine=.13*knuckles*smoothstep(f)
                return (x,yy,z),pigment(shine,.96*(1-dark)*(1-shine),.94*dark)
            mesh_part(species,'fried batter fist with thumb and knuckle relief',tip,44,48,fist,0)
        else:
            curve(species,'small soft cheese forearm',arm,30,28,[(side*14,46,0),(side*22,38,2),(side*27,24,10)],lambda t:10-2*t,lambda t:9-1.7*t,col)
    # Curled curd sprig is part of the original back silhouette.
    curve(species,'curling pressed cheese tail','body',28,24,[(3,25,0),(17,28,-12),(30,36,-18),(38,40,-21)],lambda t:8-2*t,lambda t:7-1.5*t,col)

scene['source']='Original Minnesota State Fair curd family MN_079/080. Uneven pressed curd and actual fried batter fist geometry, source native palette and original rig owners; dynamic faces remain native.'
(out/'curd-family.json').write_text(json.dumps(dict(schema=1,parts=parts),separators=(',',':'))+'\n',encoding='utf8')
bpy.ops.wm.save_as_mainfile(filepath=str((out/'curd-family.blend').resolve()),compress=True)
print('parts',len(parts),'vertices',sum(len(p['positions'])for p in parts),'triangles',sum(len(p['indices'])//3 for p in parts))
