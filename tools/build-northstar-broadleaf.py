"""Original Minnesota aspen, maple, oak and American elm, modeled in Blender. Run blender -b --python tools/build-northstar-broadleaf.py -- target/native-broadleaf."""
from pathlib import Path
from math import sin, cos, tau, pi
from mathutils import Vector
import bpy, json, random, sys, hashlib

OUT=Path(sys.argv[sys.argv.index("--")+1]).resolve()
OUT.mkdir(parents=True,exist_ok=True)
KINDS=sys.argv[sys.argv.index("--")+2:]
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


PROFILES={
    "aspen":(218, (.63,.65,.59),(.15,.28,.07),[(.37,.38,3),(.52,.58,4),(.67,.67,4),(.81,.46,3),(.91,.25,2)]),
    "maple":(672,(.28,.21,.15),(.075,.23,.075),[(.29,.48,3),(.46,.73,4),(.59,.78,4),(.72,.71,4),(.86,.40,3)]),
    "elm":(913,(.18,.13,.09),(.095,.23,.044),[(.36,.38,3),(.48,.60,3),(.61,.72,3),(.74,.62,3),(.83,.42,2)]),
    "oak":(862,(.24,.16,.11),(.15,.24,.075),[(.29,.62,3),(.43,.77,4),(.54,.85,4),(.68,.70,4),(.81,.43,3)])
}
def leaf(m,a,axis,length,width,c,kind,angle,far=False):
    axis=axis.normalized()
    side=Z.cross(axis)
    if side.length<.05:side=V(1,0,0)
    side.normalize()
    side=(side*cos(angle)+axis.cross(side)*sin(angle)).normalized()
    normal=axis.cross(side)
    profile={
       "aspen":[(.16,.65),(.40,1.),(.70,.70)],
       "maple":[(.24,.92),(.42,.36),(.69,1.0),(.79,.30)],
       "elm":[(.16,.62),(.32,.89),(.46,.73),(.60,1.),(.73,.60)],
       "oak":[(.20,.55),(.34,.94),(.48,.49),(.64,.78),(.78,.43)],
    }[kind]
    length*=1.33
    width*=1.47
    d=[a]+[a+axis*(length*t)+side*(width*w) for t,w in profile]+[a+axis*length]+[a+axis*(length*t)-side*(width*w) for t,w in reversed(profile)]
    def flatten(v):
        v=v.copy();v.z=a.z+(v.z-a.z)*0.94
        return v
    ring=[m.vertex(flatten(p),color(c,.82+.18*rng.random()),True) for p in d]
    center=a+axis*length*.48
    top=m.vertex(flatten(center+normal*length*.12),color(c,1.16),True)
    low=m.vertex(flatten(center-normal*length*.062),color(c,.62),True)
    for i in range(len(ring)):
        j=(i+1)%len(ring)
        m.tri(top,ring[j],ring[i]);m.tri(low,ring[i],ring[j])
    if far:
        # Keep the actual broadest profile lobe on BOTH sides. Maple
        # formerly selected the narrow slot (width .36), making the distant
        # crown look bare. The closed loft retains the real leaf volume.
        mid=1+len(profile)
        widest=1+max(range(len(profile)),key=lambda i:profile[i][1])
        sel=[ring[i] for i in (0,widest,mid,len(ring)-widest)]
        for i in range(4):
            j=(i+1)%4
            m.lod.extend([(top,sel[j],sel[i]),(low,sel[i],sel[j])])
def elm_spray(m,root,axis,green):
    # Flattened, asymmetric lobed twig masses, supported by living outer
    # leaflets. Cluster leaf-sized geometry, never inflated fruit balls.
    axis=axis.normalized();side=Z.cross(axis).normalized()
    if side.length<.2:side=V(1,0,0)
    anchor=root+axis*.055+Z*.018
    n=11; phase=rng.random()*tau
    rings=[]
    # Broad low crown and tapering fluted ridge, swept outward like an
    # elm's draping twig spray. Four scallops break the edge, not a sphere.
    for level,rad in [(-.065,.58),(-.015,1.0),(.048,.72)]:
        ring=[]
        for i in range(n):
            a=i*tau/n
            rr=(.89+.14*sin(4*a+phase)+.08*sin(7*a-phase))*rad
            p=anchor+axis*(.18*rr*cos(a))+side*(.145*rr*sin(a))+Z*(level+.022*sin(3*a+phase)-.046*cos(a))
            ring.append(m.vertex(p,color(green,.67+.22*(level+.065)/.113+.16*rng.random()),True))
        if rings:
            for i in range(n):
                j=(i+1)%n
                m.tri(rings[-1][i],rings[-1][j],ring[i]);m.tri(rings[-1][j],ring[j],ring[i])
        rings.append(ring)
    low=m.vertex(anchor-Z*.078,color(green,.57),True);high=m.vertex(anchor+axis*.018+Z*.078,color(green,1.12),True)
    first=len(m.f)-4*n
    for i in range(n):
        j=(i+1)%n
        m.tri(low,rings[0][j],rings[0][i]);m.tri(high,rings[-1][i],rings[-1][j])
    # The far copy is a closed, low-order silhouette over the actual
    # broadest scalloped mid-ring. Same vertices, no additional model.
    for i in range(n):
        j=(i+1)%n
        m.lod.extend([(high,rings[1][i],rings[1][j]),(low,rings[1][j],rings[1][i])])
    for i in range(5):
        a=i*tau/5.+phase/2.
        direction=(axis*cos(a)+side*sin(a)+Z*rng.uniform(-.36,.27)).normalized()
        # Distributed real, pointed fine leaflets on outer scallops.
        p=anchor+direction*.10+Z*rng.uniform(-.02,.045)
        m.sprays.append((p,direction,.085*rng.uniform(.85,1.2),.036,color(green,rng.uniform(.8,1.35))[:3]))
def small_leaf(m,a,axis,L,w,c):
    axis=axis.normalized();side=Z.cross(axis)
    if side.length<.05:side=V(1,0,0)
    side.normalize()
    turn=rng.uniform(-1.25,1.25)
    side=(side*cos(turn)+axis.cross(side)*sin(turn)).normalized()
    mid=a+axis*L*.42
    ring=[a,mid+side*w,a+axis*L,mid-side*w]
    # Broad fold and narrow leaf edge, no alpha card.
    center=mid+axis.cross(side)*L*.10
    ids=[m.vertex(p,color(c,.83+.17*rng.random()),True) for p in ring]
    ridge=m.vertex(center,color(c,1.11),True)
    low=m.vertex(mid-axis.cross(side)*L*.045,color(c,.66),True)
    for j in range(4):
        m.tri(ridge,ids[(j+1)%4],ids[j])
        m.tri(low,ids[j],ids[(j+1)%4])
# Original runtime model bounds, in Blender x/y/z. New leaf lofts use
# exactly those extents: no canopy growth over native paths, no LOD pop,
# no trunk or tree placement/collision changes. Every near leaf remains
# inside the far convex hull.
FOOTPRINTS={
    "aspen":((-.8333645,.6317067),(-.8568498,.6766798),(0.,1.1395832)),
    "maple":((-.9512325,.9653035),(-.8737985,.860338),(0.,1.0933167)),
    "elm":((-1.0497883,1.1029147),(-1.0422436,1.1045791),(0.,1.)),
    "oak":((-1.1050425,.9228944),(-1.0143968,1.0031239),(0.,.9966158)),
}
def preserve_footprint(kind,m):
    target=FOOTPRINTS[kind]
    bounds=[(min(p[i] for p in m.p),max(p[i] for p in m.p)) for i in range(3)]
    def fit(v,i):
        if v<0:
            return v*target[i][0]/bounds[i][0]
        if v>0:
            return v*target[i][1]/bounds[i][1]
        return 0.
    m.p=[tuple(fit(v,i) for i,v in enumerate(p)) for p in m.p]

def sculpt(kind):
    global rng
    seed,bark,green,levels=PROFILES[kind];rng=random.Random(seed)
    m=Mesh()
    def trunk(z):
        return V(.09*sin(z*7.)*(z**1.3),.06*sin(z*6.)*z,z)
    # Split and crooked hardwood trunks, with pale aspen bark.
    radius=.077 if kind=="aspen" else .112 if kind=="oak" else .091
    m.tube([trunk(z) for z in [0.,.19,.36,.55,.74,.87,.96]],
           [radius,radius*.8,radius*.61,radius*.41,.023,.013,.003],bark,9)
    # Aspen has visible horizontal dark lenticels across its ivory bark,
    # rather than a featureless white telephone pole.
    if kind=="aspen":
        for j in range(18):
            z=.045+j*.026
            a=rng.random()*tau
            # Interpolate the taper of the actual trunk surface.
            radius_at=.077*(1-z*1.17)
            pts=[]
            for dz,da in [(0,-.30),(.002,-.45),(.004,.38),(0,.50)]:
                p=trunk(z+dz)+rotate(a+da)*(radius_at+0.008)
                pts.append(m.vertex(p,[.14,.155,.13,1.],False))
            m.tri(*pts[:3]);m.tri(pts[0],pts[2],pts[3])
            m.lod.extend([(pts[0],pts[1],pts[2]),(pts[0],pts[2],pts[3])])
    phase=rng.random()*tau
    shoots=[]
    for row,(z,r,count) in enumerate(levels):
        for n in range(count):
            a=phase+row*2.39+n*tau/count+rng.uniform(-.28,.28)
            rad=rotate(a);side=rotate(a+pi/2)
            base=trunk(z+rng.uniform(-.035,.035))
            length=r*rng.uniform(.85,1.06)*(1.16 if kind=="oak" else 1.08 if kind=="maple" else 1.)
            elbow=base+rad*length*.41+side*length*.05+Z*.04
            shoulder=base+rad*length*.72+side*length*.08+Z*(.105 if kind=="aspen" else .065)
            tip=base+rad*length+side*length*.12+Z*(.135 if kind=="aspen" else .065)
            if kind=="elm":
                # The American elm splits early into upward-arching vase
                # leaders, then turns out and descends in distinct twig fans.
                base=trunk(max(.24,z-.13))
                elbow=base+rad*length*.20+Z*.16
                shoulder=base+rad*length*.68+side*length*.06+Z*.28
                tip=base+rad*length+side*length*.12+Z*.25
            m.tube([base,elbow,shoulder,tip],[.036*(1-z)+.008,.019,.010,.003],bark,6)
            # Twig fans and distributed leaf sprays around every branch.
            for j,s in enumerate([-1.,1.] if kind=="elm" else [-1.,1.,-.6]):
                p=elbow.lerp(shoulder,j*.35)
                q=p+rad*length*(.32+.055*j)+side*length*.28*s+Z*(.055+.035*j)
                if kind=="elm":
                    p=elbow.lerp(shoulder,.68+.24*j)
                    q=p+rad*length*.38+side*length*.36*s-Z*.055
                m.tube([p,q],[.006,.002],bark,4)
                if kind=="elm":
                    elm_spray(m,q,(q-p).normalized(),green)
                    continue
                for k in range(2):
                    start=p.lerp(q,.42+.41*k)
                    az=a+s*(.63+.73*k)+rng.uniform(-.4,.4)
                    axis=rotate(az)+Z*rng.uniform(-.60,.20) if kind=="elm" else rotate(az)+Z*rng.uniform(-.38,.65)
                    L=(.18 if kind=="elm" else .22 if kind=="aspen" else .245)*rng.uniform(.75,1.12)
                    width=L*(.29 if kind=="oak" else .41 if kind=="maple" else .37)
                    leaf(m,start,axis,L,width,color(green,rng.uniform(.72,1.28))[:3],kind,rng.uniform(-1.1,1.1),far=True)
                    shoots.append((start,axis,L,width,az))
            if kind=="elm":elm_spray(m,tip,rad-.18*Z,green)
            else:shoots.append((tip,rad+.25*Z,.18,.07,a))
    # Include an upper leader and leaf clusters, establish the exact outline.
    for j in range(7):
        a=j*tau/7
        if kind=="elm":
            if j%2==0:elm_spray(m,trunk(.83)+rotate(a)*.14,rotate(a)+Z*.22,green)
        else:leaf(m,trunk(.88),rotate(a)+Z*.68,.16,.063,green,kind,.5*sin(a),far=True)
    farv=len(m.p)
    outline=hull(m.p)
    top=max(p[2] for p in m.p)
    for root,axis,L,w,c in m.sprays:
        start=len(m.p);small_leaf(m,root,axis,L,w,c)
        shift=max(0.,max(v[2] for v in m.p[start:])-top)
        for i in range(start,len(m.p)):
            v=Vector(m.p[i]);v.z-=shift
            while not inside(v,outline):v.x*=.985;v.y*=.985
            v.z=max(.015,v.z);m.p[i]=tuple(v)
    # Fine extra leaves are true profile meshes; deliberately not a blob or
    # a larger billboard. Clamp to the shared convex footprint for LOD.
    for p,axis,L,w,a in shoots:
        for j in range(2 if kind=="elm" else 3):
            q=p+axis.normalized()*L*.26+Z*rng.uniform(-.025,.045)
            angle=a+(1 if j%2 else -1)*rng.uniform(.4,2.8)
            start=len(m.p)
            small_leaf(m,q+Z*rng.uniform(-.035,.065),rotate(angle)+Z*rng.uniform(-.31,.38),L*rng.uniform(.82,1.08),w*1.08,color(green,rng.uniform(.72,1.35))[:3])
            shift=max(0.,max(v[2] for v in m.p[start:])-top)
            for i in range(start,len(m.p)):
                v=Vector(m.p[i]);v.z-=shift
                while not inside(v,outline):v.x*=.985;v.y*=.985
                v.z=max(.015,v.z);m.p[i]=tuple(v)
    preserve_footprint(kind,m)
    return m,farv,len(m.lod)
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
        q=v.co;n=v.normal.normalized() if v.normal.length>.001 else Z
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
    scene.cycles.samples=32;scene.cycles.device="CPU"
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
for kind in (KINDS or PROFILES):
    model,n,k=sculpt(kind);assets[kind]=model;save_model(kind,model,n,k)
scene=setup_render()
scene.camera.data.ortho_scale=9.7 if len(assets)==1 else 16.0 if len(assets)==4 else 12.5
for i,(kind,model) in enumerate(assets.items()):
    o=bpy_mesh(kind,model,preview=True);o.location.x=(i-(len(assets)-1)/2)*3.6;o.scale=(1.72,1.72,5.2)
bpy.ops.wm.save_as_mainfile(filepath=str(OUT/"native-broadleaf.blend"))
scene.render.filepath=str(OUT/"native-broadleaf.png")
bpy.ops.render.render(write_still=True)
