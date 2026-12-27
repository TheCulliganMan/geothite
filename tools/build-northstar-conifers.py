"""Original Northstar mature white pine and Norway/white spruce models.

Run Blender 4.5 in background:
  blender -b -t 4 --python tools/build-northstar-conifers.py -- target/native-conifers
The .mesh.json files are derived from actual Blender mesh vertices/triangles,
and are the runtime assets. GLB and editable BLEND are companion exports.
Branches are tubes; needles are serrated folded 3D sprays, not alpha planes.
The lower detail mesh reuses the exact indexed vertex prefix, with simplified six-lobe fans.
"""
from pathlib import Path
from math import sin, cos, tau, pi
from mathutils import Vector
import bpy, json, random, sys, hashlib

OUT=Path(sys.argv[sys.argv.index("--")+1]).resolve()
OUT.mkdir(parents=True,exist_ok=True)
rng=None
Z=Vector((0,0,1))

def mix(a,b,t):return a.lerp(b,t)
def V(x,y,z):return Vector((x,y,z))
def color(c,k=1.):return [min(1.,max(0.,n*k)) for n in c]+[1.]
def rotate(a):return V(cos(a),sin(a),0)

class Mesh:
    def __init__(self):
        self.p=[];self.f=[];self.c=[];self.leaf=[];self.lod=[];self.coarse=set();self.sprays=[]
    def vertex(self,p,c,leaf):
        self.p.append(tuple(p));self.c.append(c);self.leaf.append(leaf);return len(self.p)-1
    def tri(self,a,b,c):
        if (Vector(self.p[b])-Vector(self.p[a])).cross(Vector(self.p[c])-Vector(self.p[a])).length>1e-9:
            self.f.append((a,b,c))
    def tube(self,path,radii,bark,sides):
        first=len(self.f)
        rings=[]
        for j,(p,r) in enumerate(zip(path,radii)):
            axis=(path[min(j+1,len(path)-1)]-path[max(j-1,0)]).normalized()
            side=axis.cross(V(1,0,0))
            if side.length<.1:side=axis.cross(V(0,1,0))
            side.normalize();other=axis.cross(side)
            ring=[]
            for i in range(sides):
                a=i*tau/sides
                ridge=1.+.11*sin(a*3+j*.75)
                # Geometry supports real vertical bark ridges, and retains
                # individually colored strips along one tapered trunk.
                q=p+(side*cos(a)+other*sin(a))*r*ridge
                if abs(path[-1].z-path[0].z)<.20: q.z=p.z+(q.z-p.z)*.37
                if j==0 and p.z==0:q.z=0
                ring.append(self.vertex(q,color(bark,.73+.26*(.5+.5*sin(a*5.3))+.09*rng.random()),False))
            if rings:
                for i in range(sides):
                    a,b=rings[-1][i],rings[-1][(i+1)%sides]
                    c,d=ring[i],ring[(i+1)%sides]
                    self.tri(a,b,c);self.tri(c,b,d)
            rings.append(ring)
        # closed woody tip
        tip=self.vertex(path[-1],color(bark,.83),False)
        for i in range(sides):self.tri(rings[-1][i],rings[-1][(i+1)%sides],tip)
        self.lod.extend(self.f[first:])
    def spray(self,a,b,width,thick,green):
        # A feather-fan: six jagged edges, a bent spine and an underside.
        # Needle tips taper along the actual woody branch direction, while
        # light top facets read as separate needle bundles at game scale.
        first=len(self.f)
        self.sprays.append((a.copy(),b.copy(),width,thick,green))
        axis=(b-a).normalized()
        side=Z.cross(axis).normalized()
        if side.length<.1:side=V(0,1,0)
        mid=mix(a,b,.48)+Z*thick*.86
        ids=[]
        positions=[a]
        for j,(t,w) in enumerate([(0.18,.20),(.35,1.),(.51,.27),(.67,.86),(.82,.18)]):
            positions.append(mix(a,b,t)+side*width*w+Z*thick*(.15*sin(j*1.8)))
        positions.append(b)
        for j,(t,w) in enumerate([(.82,.19),(.67,.87),(.51,.28),(.35,1.),(.18,.21)]):
            positions.append(mix(a,b,t)-side*width*w+Z*thick*(.14*sin(j*1.7)))
        for j,q in enumerate(positions):
            ids.append(self.vertex(q,color(green,.80+.20*rng.random()),True))
        top=self.vertex(mid+Z*thick*2.5,color(green,1.08+.08*rng.random()),True)
        low=self.vertex(mid-Z*thick*2.10,color(green,.65+.13*rng.random()),True)
        # Order is right-hand orientation in the plane normal to Z.
        for i in range(len(ids)):
            j=(i+1)%len(ids)
            self.tri(top,ids[j],ids[i]);self.tri(low,ids[i],ids[j])
        self.coarse.update(range(first,len(self.f)))
        # Keep the leader and both long tips on the distant six-lobe
        # shape; the deepest serrations/needles are for the near mesh.
        selection=[ids[i] for i in (0,2,4,6,8,10)]
        for i in range(len(selection)):
            j=(i+1)%len(selection)
            self.lod.extend([(top,selection[j],selection[i]),(low,selection[i],selection[j])])
        return positions
    def fine_spray(self,a,b,width,thick,green,pine):
        axis=(b-a).normalized()
        side=Z.cross(axis)
        if side.length<.1:side=V(1,0,0)
        else:side.normalize()
        # Fine needles rise from a slim living stem, in paired alternating
        # sprays. Pearlescent needle edges are narrow facets, not large
        # polygonal leaves. Growth is shorter and denser on spruce.
        for j in range(4):
            t=.16+.173*j
            p=a.lerp(b,t)
            taper=(1.-t)**.63
            for sign in [-1.,1.]:
                out=side*sign
                length=width*(.86+.30*rng.random())*taper
                # A natural bundle of three closely spaced narrow needles:
                # two on each side and one rising gently above the stem.
                q=p+out*length+axis*(b-a).length*(.18+.045*rng.random())+Z*(thick*.65)
                self.needle(p,q,width*(.155 if pine else .18),thick*.34,green)
                p2=a.lerp(b,t+.04)
                q2=p2+out*(length*.76)+axis*(b-a).length*.12+Z*thick*(.86 if sign==1 else -.23)
                if j%2==0: self.needle(p2,q2,width*(.13 if pine else .16),thick*.27,green)
        # A genuinely slender central leaf/leader runs out to the tip;
        # a few points in the negative space make the tuft read as pine.
        self.needle_core(a,b,width*.86,thick*3.5,green)
    def needle_core(self,a,b,width,thick,green):
        # The clustered interior needles form a volumetric bough rather
        # than a flat feather card. Broad shoulders and deep lower facets
        # keep real green coverage at native game scale; individual needles
        # project irregularly beyond each branch, retaining a fine silhouette.
        axis=(b-a).normalized();side=Z.cross(axis)
        if side.length<.1:side=V(1,0,0)
        else:side.normalize()
        pts=[a,a.lerp(b,.32)+side*width,a.lerp(b,.65)+side*width*.73,
             b,a.lerp(b,.65)-side*width*.68,a.lerp(b,.32)-side*width]
        ring=[self.vertex(p,color(green,.78+.18*rng.random()),True) for p in pts]
        center=a.lerp(b,.50)
        top=self.vertex(center+Z*thick,color(green,1.08),True)
        low=self.vertex(center-Z*thick*.85,color(green,.73),True)
        for j in range(6):
            k=(j+1)%6;self.tri(top,ring[k],ring[j]);self.tri(low,ring[j],ring[k])
    def needle(self,a,b,width,thick,green):
        axis=(b-a).normalized();side=Z.cross(axis).normalized()
        if side.length<.1:side=V(0,1,0)
        mid=mix(a,b,.43)
        idx=[self.vertex(q,color(green,k),True) for q,k in [
            (a,.82),(mid+side*width,.95),(b,1.13),(mid-side*width+Z*thick,1.06)]]
        p,q,r,s=idx
        for x,y,z in [(p,r,q),(p,s,r),(q,r,s),(p,q,s)]:self.tri(x,y,z)

def hull(points):
    p=sorted(set((v[0],v[1]) for v in points))
    def cross(o,a,b):return (a[0]-o[0])*(b[1]-o[1])-(a[1]-o[1])*(b[0]-o[0])
    lo=[];hi=[]
    for q in p:
        while len(lo)>1 and cross(lo[-2],lo[-1],q)<=0:lo.pop()
        lo.append(q)
    for q in reversed(p):
        while len(hi)>1 and cross(hi[-2],hi[-1],q)<=0:hi.pop()
        hi.append(q)
    return lo[:-1]+hi[:-1]
def inside(point,h):
    return all((b[0]-a[0])*(point[1]-a[1])-(b[1]-a[1])*(point[0]-a[0])>=-1e-8 for a,b in zip(h,h[1:]+h[:1]))

def sculpt(kind):
    global rng
    rng=random.Random(82715 if kind=="white_pine" else 33271)
    m=Mesh()
    pine=kind=="white_pine"
    bark=(.20,.105,.061) if pine else (.145,.084,.04)
    leaf=(.021,.145,.075) if pine else (.015,.115,.055)
    def trunk(z):
        return V(.048*z*z*sin(z*6.2),-.045*z*z+.02*z*sin(z*9),z)
    # Lower open white pine trunk with branch scars; spruce's taper and
    # downward lower skirt are completely different botanical profiles.
    zz=[0.,.038,.12,.25,.39,.52,.65,.77,.89,1.]
    m.tube([trunk(z) for z in zz],[.087*(1-z)**1.15+.005 for z in zz],bark,9)
    # A few narrow woody pruning scars on the tall white-pine trunk.
    if pine:
        for i in range(4):
            z=.16+.062*i
            a=rotate(1.6+i*2.1)
            m.tube([trunk(z),trunk(z)+a*.09+Z*.025],[.018,.007],bark,5)
    branch_plan=[]
    levels=[(.39, .66,4),(.49, .92,4),(.60,1.01,4),(.70,.92,4),(.80,.64,3),(.91,.36,3)] if pine else [(.13,1.09,6),(.25,.97,5),(.37,.84,4),(.49,.71,4),(.61,.59,3),(.73,.44,3),(.85,.29,2),(.94,.15,1)]
    phase=rng.uniform(0,tau)
    for row,(z,radius,count) in enumerate(levels):
        for limb in range(count):
            a=phase+row*2.39+limb*tau/count+rng.uniform(-.13,.13)
            radial=rotate(a);side=rotate(a+pi/2)
            r=radius*rng.uniform(.85,1.11)
            z0=z+rng.uniform(-.018,.018)
            root=trunk(z0)
            # Pine branches spread gracefully with upward ends; spruce's
            # lower boughs sag then curl up in the new growth at the tips.
            elbow=root+radial*r*.41+side*r*.055+Z*(-.012 if pine else -.047)
            shoulder=root+radial*r*.77+side*r*.10+Z*(.007 if pine else -.072*(1-z))
            end=root+radial*r+side*r*.17+Z*(.050 if pine else -.026*(1-z))
            m.tube([root,elbow,shoulder,end],[.018*(1-z)+.004,.013*(1-z)+.003,.006,.0028],bark,5)
            # Real branchlets emerge along the stem, not arbitrary lobes;
            # leaves cluster on these twig fans and spread asymmetrically.
            for j,(t,dir) in enumerate([(.37,-1),(.59,1),(.82,-1)] if pine else [(.26,-1),(.61,1)]):
                start=root+radial*r*t+side*r*.12*t+Z*((.011 if pine else -.038)*(1-t))
                q=start+radial*r*.21+side*r*.25*dir+Z*(.017 if pine else .035)
                if j==0 and (limb+row)%2==0: m.tube([start,q],[.005,.0018],bark,4)
                tip=q+radial*r*.34+side*r*.10*dir+Z*(.055 if pine else (.050-.035*(1-z)))
                width=r*(.165 if pine else .25)
                m.spray(start,tip,width,.011 if pine else .009,leaf)
                branch_plan.append((q,tip,width,dir,r,radial,side))
            m.spray(mix(root,elbow,.45 if pine else .26),end+radial*r*.15+Z*(.041 if pine else (.052-.060*(1-z))),r*(.19 if pine else .25),.012,leaf)
            branch_plan.append((shoulder,end+radial*r*.12,r*.10,1,r,radial,side))
    if not pine:
        # Interstitial shorter branch sprays obscure the exposed trunk
        # between large whorls. Staggered tips build a dense, botanical
        # spruce outline while the pine remains deliberately airy.
        for row,(z,radius,_) in enumerate(levels[:-1]):
            for j in range(3):
                a=phase+row*2.39+(j+.2)*tau/3.
                axis=rotate(a);side=rotate(a+pi/2)
                start=trunk(z+.065)
                end=start+axis*radius*.65+side*radius*.10+Z*.025
                m.spray(start,end,radius*.23,.011,leaf)
    # The tapered central leader gains small shoots reaching up to the tip.
    m.spray(trunk(.89)+rotate(.4)*.015,trunk(1.)+Z*.005,.075,.010,leaf)
    farv=len(m.p);farf=len(m.f)
    outline=hull(m.p)
    # Every visible near branchlet is rebuilt as fine needle bundles.
    # Coarse sprays remain ONLY in the proven distant LOD, and all near
    # needles remain within its horizontal convex hull and vertical bounds.
    for a,b,width,thick,green in m.sprays:
        first=len(m.p)
        m.fine_spray(a,b,width,thick,green,pine)
        for j in range(first,len(m.p)):
            q=Vector(m.p[j])
            while not inside(q,outline):
                q.x*=.99;q.y*=.99
            q.z=max(.015,min(.995,q.z))
            m.p[j]=tuple(q)
    visible=[f for i,f in enumerate(m.f) if i not in m.coarse]
    assert len(m.p)<9700,(kind,len(m.p))
    assert len(visible)<9000,(kind,len(visible))
    assert len(m.lod)<len(visible)*.55,(kind,len(m.lod),len(visible))
    # This is the mesh actually sent through Blender, saved, rendered and
    # exported. Its runtime array is obtained from Blender's own topology.
    return m,farv,farf

def reset():
    bpy.ops.object.select_all(action="SELECT");bpy.ops.object.delete(use_global=False)
    for data in bpy.data.meshes:
        if not data.users:bpy.data.meshes.remove(data)
def material():
    mat=bpy.data.materials.new("Northstar artist vertex paint")
    mat.use_nodes=True
    nodes=mat.node_tree.nodes;bsdf=nodes.get("Principled BSDF")
    v=nodes.new("ShaderNodeVertexColor");v.layer_name="Paint"
    mat.node_tree.links.new(v.outputs["Color"],bsdf.inputs["Base Color"])
    bsdf.inputs["Roughness"].default_value=.86
    return mat
def bpy_mesh(name,m,snow=False,farv=None,farf=None,preview=False):
    mesh=bpy.data.meshes.new(name)
    mesh.from_pydata(m.p,[],[f for i,f in enumerate(m.f) if i not in m.coarse] if preview else m.f)
    mesh.update()
    for poly in mesh.polygons:poly.use_smooth=True
    obj=bpy.data.objects.new(name,mesh)
    bpy.context.collection.objects.link(obj)
    mesh.materials.append(material())
    paint=mesh.color_attributes.new(name="Paint",type="FLOAT_COLOR",domain="POINT")
    for i,v in enumerate(mesh.vertices):
        c=m.c[i]
        if snow and m.leaf[i]:
            f=max(0.,min(1.,(v.normal.z-.25)*2.35))
            # The boughs retain green undersides. Snow gathers on upper
            # crowns in rhythm with the branch growth, not paint all over.
            f*=.65+.35*sin(v.co.x*14+v.co.y*9+v.co.z*22)**2
            c=[c[k]*(1-f)+[.86,.94,1.][k]*f for k in range(3)]+[1.]
        paint.data[i].color=c
    return obj
def save_model(kind,m,farv,farf):
    obj=bpy_mesh(kind,m)
    data=obj.data
    data.calc_loop_triangles()
    pos=[];norm=[];paint=[];needle=[]
    for i,v in enumerate(data.vertices):
        q=v.co;n=v.normal.normalized()
        pos.append([round(q.x,7),round(q.z,7),round(-q.y,7)])
        norm.append([round(n.x,7),round(n.z,7),round(-n.y,7)])
        paint.append([round(c,6) for c in data.color_attributes["Paint"].data[i].color])
        needle.append(m.leaf[i])
    triangles=[tuple(int(i) for i in tri.vertices) for tri in data.loop_triangles]
    assert triangles==m.f
    indices=[v for i,face in enumerate(triangles) if i not in m.coarse for v in face]
    assert all(i<farv for face in m.lod for i in face)
    out={"name":kind,"positions":pos,"normals":norm,"colors":paint,"needles":needle,"indices":indices,"far_vertices":farv,"far_indices":[v for face in m.lod for v in face]}
    path=OUT/(kind+".mesh.json")
    path.write_text(json.dumps(out,separators=(",",":")),encoding="utf8")
    preview=bpy_mesh(kind+"_visible",m,preview=True)
    bpy.ops.object.select_all(action="DESELECT");preview.select_set(True);bpy.context.view_layer.objects.active=preview
    bpy.ops.export_scene.gltf(filepath=str(OUT/(kind+".glb")),export_format="GLB",use_selection=True)
    bpy.data.objects.remove(preview,do_unlink=True)
    print(kind,len(pos),len(indices)//3,"far",farv,len(m.lod),hashlib.sha256(path.read_bytes()).hexdigest())
    bpy.data.objects.remove(obj,do_unlink=True)
def setup_render():
    scene=bpy.context.scene
    scene.render.engine="CYCLES"
    scene.cycles.samples=48
    scene.cycles.use_denoising=True
    scene.render.resolution_x=1600;scene.render.resolution_y=1000;scene.render.resolution_percentage=100
    scene.world.color=(.20,.20,.20)
    scene.view_settings.view_transform="AgX"
    bpy.ops.mesh.primitive_plane_add(size=200,location=(0,0,-.025))
    floor=bpy.context.object
    mat=bpy.data.materials.new("Muted studio ground");mat.diffuse_color=(.075,.10,.116,1.)
    floor.data.materials.append(mat)
    for loc,power,sz in [((2,-7,11),2300,7),((-8,1,8),1200,8),((8,7,7),1800,6)]:
        bpy.ops.object.light_add(type="AREA",location=loc)
        light=bpy.context.object;light.data.energy=power;light.data.shape="DISK";light.data.size=sz
        light.rotation_euler=(V(0,0,2.5)-light.location).to_track_quat("-Z","Y").to_euler()
    bpy.ops.object.camera_add(location=(0,-18,8.7))
    cam=bpy.context.object
    cam.rotation_euler=(V(0,0,2.5)-cam.location).to_track_quat("-Z","Y").to_euler()
    cam.data.type="ORTHO";cam.data.ortho_scale=15.8
    scene.camera=cam
    scene.render.image_settings.file_format="PNG"
    return scene
reset()
assets={}
for kind in ["white_pine","spruce"]:
    model,n,k=sculpt(kind)
    assets[kind]=model
    save_model(kind,model,n,k)
scene=setup_render()
for i,(kind,snow) in enumerate([("white_pine",False),("white_pine",True),("spruce",False),("spruce",True)]):
    obj=bpy_mesh(kind+("_snow" if snow else "_green"),assets[kind],snow,preview=True)
    obj.location.x=(i-1.5)*3.65
    obj.scale=(1.54,1.54,5.2)
bpy.ops.wm.save_as_mainfile(filepath=str(OUT/"native-conifers.blend"))
scene.render.filepath=str(OUT/"native-conifers.png")
bpy.ops.render.render(write_still=True)
