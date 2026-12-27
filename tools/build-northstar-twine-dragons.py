"""Original Minnesota twine dragon family: authentic over-under rope bights with physical helical braid strands."""
import bpy,bmesh,json,math,sys
from pathlib import Path
PI=math.pi
out=Path(sys.argv[sys.argv.index('--')+1]);out.mkdir(parents=True,exist_ok=True)
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
scene=bpy.context.scene;coll=bpy.data.collections.new('Northstar · original twine dragon family');scene.collection.children.link(coll)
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
 words={'knotlet':(11996,5388),'lasserp':(8826,4298),'knotitan':(13054,3309)}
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


# Closed helical braid loft. The path can form a real crossing lasso or
# over-under trefoil. Three twisted strands are physical lobes, aligned
# to the pigment seams; cotton fibers add a fine geometry relief.
def rope(species,label,joint,control,radius,turns,rows=48,sides=26):
    pts=[Vector(p) for p in control]
    def path(t):
        x=clamp(t)*(len(pts)-1);i=min(len(pts)-2,int(x));u=x-i
        a,b,c,d=pts[max(i-1,0)],pts[i],pts[i+1],pts[min(i+2,len(pts)-1)]
        return .5*(2*b+(-a+c)*u+(2*a-5*b+4*c-d)*u*u+(-a+3*b-3*c+d)*u*u*u)
    frames=[];prev=None
    for j in range(rows+1):
        t=j/rows;p=path(t)
        tangent=(path(min(1,t+.001))-path(max(0,t-.001))).normalized()
        if prev is None:
            side=tangent.cross(Vector((0,0,1))).normalized()
            if side.length<.5:side=tangent.cross(Vector((1,0,0))).normalized()
        else:
            side=prev.rotation_difference(tangent)@side
            side=(side-tangent*side.dot(tangent)).normalized()
        norm=side.cross(tangent).normalized()
        frames.append((p,side.copy(),norm));prev=tangent
    def sample(t,a):
        p,side,norm=frames[round(t*rows)]
        # Near-flat rope radius through most of its length, soft closed
        # end caps only. Real alternating fibers rather than paint bands.
        cap=min(1,math.sqrt(max(0,10*min(t,1-t))))
        angle=3*a-(2*PI*turns*t)
        rib=(.5+.5*math.cos(angle))
        fibers=(.5+.5*math.cos(12*a+1.6*angle))**7
        r=radius(t)*cap*(.85+.24*rib+.024*fibers)
        u,f=math.cos(a),math.sin(a)
        shade=smoothstep((.49-rib)*2)+.13*fibers
        shade=clamp(shade)
        pale=.10*smoothstep((rib-.72)*3)
        return tuple(p+r*(u*side+f*norm)),pigment(pale,.95*(1-shade)*(1-pale),(.94 if species=="knotlet" else .79 if species=="lasserp" else .63)*shade)
    mesh_part(species,label,joint,rows,sides,sample,0)

for stage,species in enumerate(('knotlet','lasserp','knotitan'),1):
    calf=stage==1;giant=stage==3;y=51 if calf else 83;radius=40 if giant else 23
    # Calf and titan's body is one actual coarse trefoil, with height
    # offset at each crossing. Lasserp is a genuinely open circular
    # bight, not a torus hidden inside a round sphere.
    if stage==2:
        ctrl=[]
        for i in range(17):
            t=i/16;a=t*2*PI-3.50
            rise=(1-t)**7
            ctrl.append((25*math.sin(a),12+23*rise+13*t**6,(22+9*rise)*math.cos(a)-3))
        rope(species,'open over-under lasso body braid','body',ctrl,lambda t:11.3,13,86,32)
    else:
        # True open-ended trefoil loop has three visible bights with an
        # alternating raised crossing, closed by the original neck/tail
        # contacts. Adult radius increases and braid thickens accordingly.
        ctrl=[]
        q=13.3 if calf else 21.8
        h=9.6 if calf else 16.2
        base=19.0 if calf else 31.5
        for i in range(33):
            t=i/32;a=2*PI*t-.36
            x=q*(1+.39*math.cos(3*a))*math.sin(2*a)
            z=q*(1+.39*math.cos(3*a))*math.cos(2*a)
            yy=base+h*math.sin(3*a)
            ctrl.append((x,yy,z-3))
        rope(species,'continuous three-bight over-under trefoil braid','body',ctrl,lambda t:8.1 if calf else 13,21 if giant else 14,112,36)
    # Neck curve rises from the interwoven body to the actual native
    # head root. Braided loft remains a continuous material.
    rope(species,'continuous rising braided dragon neck','body',[(0,24,1),(0,38,4),(0,y-14,10),(0,y,12)],lambda t:15-4*t,6,40,28)
    # Dragon skull is original lumpy knot-hewn wood fiber rather than
    # straight cylinder. Preserve native eye and muzzle/jaw coordinates.
    def skull(t,a):
        u,f=math.cos(a),math.sin(a);r=wave(t)**.52
        ridges=(.5+.5*math.cos(7*a+13*t))**8
        x=r*(22-9*t)*u*(1+.035*ridges)
        yy=y+4-11*t+f*r*(18-6*t)
        z=5+46*t
        hood=abs(abs(u)+.33*f-.66*(1-2*t)-.63)
        shade=smoothstep((.14-hood)*8)+.11*ridges
        return (x,yy,z),pigment(.05*ridges,.95*(1-clamp(shade)),.93*clamp(shade))
    mesh_part(species,'dragon knot skull with braided hood markings','head',34,34,skull,0)
    for side in (-1,1):
        crest='crest' if side<0 else 'crest_right'
        rope(species,'pointed swept twine dragon crest',crest,
             [(side*12,y+10,18),(side*15,y+17,11),(side*19,y+22+stage*3,4)],
             lambda t:6-4.7*t,3,24,22)
        if not calf:
            arm='left' if side<0 else 'right'
            # Real bight with a free inner hole; the rope arm curves from
            # shoulder into the loop then returns under itself.
            ctrl=[(side*8,48,0),(side*26,50,12),(side*41,53,20)]
            for i in range(17):
                t=i/16;a=t*5.97-.96
                xx=side*(56+18*math.sin(a))
                yy=43+19*math.cos(a)
                zz=29+7*math.sin(a)-3*math.cos(a)
                ctrl.append((xx,yy,zz))
            ctrl.append((side*40,50,19))
            rope(species,'genuine open looped rope arm bight',arm,ctrl,lambda t:9.5*(1-.36*t),14,68,26)
        if stage!=2:
            foot='foot_left' if side<0 else 'foot_right'
            rope(species,'short knotted ground-contact leg',foot,[(side*(radius-13),radius,3),(side*(radius-10),20,7),(side*(radius-7),8,10)],lambda t:9-1.5*t,4,26,24)
            def paw(t,a):
                u,f=math.cos(a),math.sin(a);r=wave(t)**.45
                seam=(.5+.5*math.cos(4*a+4*t))**8
                return (side*(radius-7)+12*r*u,1+13*t,14+14*r*f),pigment(.06,.88*(1-.42*seam),.93*.42*seam)
            mesh_part(species,'rounded compact twine foot pad',foot,22,24,paw,0)
    # Original long curled lariat tail stays on native right and right-tip
    # hinge, including the adult's actual wound knot cap.
    ctrl=[]
    for i in range(13):
        t=i/12
        ctrl.append((9+49*math.sin(1.6*t),23+27*t*t-13*math.sin(PI*t),-8-29*math.sin(1.6*t)))
    rope(species,'long curving braided lariat tail','right',ctrl,lambda t:9-2*t,9,50,24)
    if giant:
        # Actual compact terminal knot, two crossed small overlapping
        # loops (not a pair of flattened spheres).
        for j in range(2):
            ctrl=[]
            for i in range(16):
                a=2*PI*i/15
                ctrl.append((57+9*math.cos(a),53+8*math.sin(a+j*PI*.46),-37+7*math.sin(a+j*PI*.5)))
            rope(species,'terminal wrapped lariat knot loop','tip_right',ctrl,lambda t:4.3,4,34,22)
    else:
        rope(species,'curved tapering lariat tail tassel','tip_right',[(57,50,-37),(58,57,-36),(56,64,-36),(52,72,-36)],lambda t:8-5.5*t,4,26,24)

scene['source']='Original Minnesota MN_137/138/270 rope dragon family. Genuine three-bight trefoil/open lasso, three-strand helical rope relief, looped bight arms and native tail/crest/foot owners. Native dynamic dragon faces retained.'
(out/'twine-dragon-family.json').write_text(json.dumps(dict(schema=1,parts=parts),separators=(',',':'))+'\n',encoding='utf8')
bpy.ops.wm.save_as_mainfile(filepath=str((out/'twine-dragon-family.blend').resolve()),compress=True)
print('parts',len(parts),'vertices',sum(len(p['positions'])for p in parts),'triangles',sum(len(p['indices'])//3 for p in parts))
