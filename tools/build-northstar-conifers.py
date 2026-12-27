"""Original Northstar mature white pine and Norway/white spruce models.

Run Blender 4.5 in background:
  blender -b -t 4 --python tools/build-northstar-conifers.py -- target/native-conifers
The .mesh.json files are derived from actual Blender mesh vertices/triangles,
and are the runtime assets. GLB and editable BLEND are companion exports.
Branches are tubes; needle boughs are staggered three-dimensional clusters, not alpha planes.
The lower detail mesh reuses the exact indexed vertex prefix, with paired compact needle tufts.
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
        if sides==5 and len(path)>2 or sides==4 and len(path)==2:
            # Thin far limbs use three existing ring vertices. Spend the
            # saved triangles on the actual crown silhouette.
            select=[0,2,4] if sides==5 else [0,1,3]
            for prev,curr in zip(rings,rings[1:]):
                for i,j in zip(select,select[1:]+select[:1]):
                    self.lod.extend([(prev[i],prev[j],curr[i]),(curr[i],prev[j],curr[j])])
            for i,j in zip(select,select[1:]+select[:1]):
                self.lod.append((rings[-1][i],rings[-1][j],tip))
        else:self.lod.extend(self.f[first:])
    def spray(self,a,b,width,thick,green):
        # Two short, overlapping distant tufts instead of one giant lance.
        first=len(self.f)
        self.sprays.append((a.copy(),b.copy(),width,thick,green))
        axis=(b-a).normalized();side=Z.cross(axis)
        if side.length<.1:side=V(1,0,0)
        else:side.normalize()
        for j,(lo,hi,spread) in enumerate([(.02,.68,1.),(.37,1.0,.83)]):
            p=a.lerp(b,lo);q=a.lerp(b,hi);center=p.lerp(q,.49)
            offset=side*width*(.07 if j==0 else -.05);center+=offset
            ring=[p+offset,p.lerp(q,.42)+side*width*spread,q+offset,
                  p.lerp(q,.57)-side*width*spread]
            ids=[self.vertex(v,color(green,.78+.24*rng.random()),True) for v in ring]
            top=self.vertex(center+Z*thick*2.15,color(green,1.16),True)
            low=self.vertex(center-Z*thick*2.15,color(green,.75),True)
            for k in range(4):
                n=(k+1)%4
                self.tri(top,ids[n],ids[k]);self.tri(low,ids[k],ids[n])
        self.coarse.update(range(first,len(self.f)))
        self.lod.extend(self.f[first:])

    def fine_spray(self,a,b,width,thick,green,pine):
        axis=(b-a).normalized();side=Z.cross(axis)
        if side.length<.1:side=V(1,0,0)
        else:side.normalize()
        # Asymmetric short layered clusters, not one continuous spear.
        for j,(lo,hi,w) in enumerate([(.02,.48,.95),(.26,.79,1.00),(.58,1.0,.72)]):
            sign=1 if j%2 else -1
            p=a.lerp(b,lo)+side*width*sign*.12
            q=a.lerp(b,hi)+side*width*sign*.26+Z*thick*(.65 if pine else -.24)
            self.needle_core(p,q,width*w,thick*(1.75 if pine else 1.80),green)
        # Six needle prisms and three 12-tri cores retain the 60-tri budget.
        for j,t in enumerate([.19,.43,.69]):
            p=a.lerp(b,t)
            for sign in [-1.,1.]:
                length=width*(1.28+.23*rng.random())*(1.-t*.38)
                q=p+side*sign*length+axis*(b-a).length*(.17+.04*rng.random())+Z*thick*(.45 if sign>0 else -.38)
                self.needle(p,q,width*(.08 if pine else .10),thick*.38,green)

    def needle_core(self,a,b,width,thick,green):
        axis=(b-a).normalized();side=Z.cross(axis)
        if side.length<.1:side=V(1,0,0)
        else:side.normalize()
        pts=[a,a.lerp(b,.28)+side*width*.84,a.lerp(b,.72)+side*width*.72,
             b,a.lerp(b,.70)-side*width*.86,a.lerp(b,.30)-side*width]
        ring=[self.vertex(p,color(green,.80+.23*rng.random()),True) for p in pts]
        center=a.lerp(b,.50)
        top=self.vertex(center+Z*thick,color(green,1.13),True)
        low=self.vertex(center-Z*thick*1.16,color(green,.76),True)
        for j in range(6):
            k=(j+1)%6
            self.tri(top,ring[k],ring[j]);self.tri(low,ring[j],ring[k])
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
    # Exact original live source bounding envelopes, shared by both LODs.
    ext={
       "spruce":[(-1.4768814,1.2229844),(-1.2420328,1.2170061),(0.,1.0147278)],
       "white_pine":[(-1.2428261,1.2682854),(-1.4242432,1.2660393),(0.,1.005)]
    }[kind]
    bounds=[(min(v[i] for v in m.p[:farv]),max(v[i] for v in m.p[:farv])) for i in range(3)]
    m.p=[tuple(ext[i][0]+(max(bounds[i][0],min(bounds[i][1],v[i]))-bounds[i][0])*(ext[i][1]-ext[i][0])/(bounds[i][1]-bounds[i][0]) for i in range(3)) for v in m.p]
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
if "--export-only" in sys.argv:sys.exit(0)
scene=setup_render()
for i,(kind,snow) in enumerate([("white_pine",False),("white_pine",True),("spruce",False),("spruce",True)]):
    obj=bpy_mesh(kind+("_snow" if snow else "_green"),assets[kind],snow,preview=True)
    obj.location.x=(i-1.5)*3.65
    obj.scale=(1.54,1.54,5.2)
bpy.ops.wm.save_as_mainfile(filepath=str(OUT/"native-conifers.blend"))
scene.render.filepath=str(OUT/"native-conifers.png")
bpy.ops.render.render(write_still=True)
