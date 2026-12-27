"""Original woodland and prairie botanical assets; Blender 4.5 runtime bake.
blender -b -t 4 --python tools/build-northstar-understory.py -- target/native-understory
Four actual near plant forms, four dormant winter forms, immutable source plot
footing. Each exports raw canonical indexed geometry + a studio GLB/BLEND.
"""
from pathlib import Path
from mathutils import Vector
from math import sin,cos,tau,pi
import bpy,random,sys,json,hashlib

OUT=Path(sys.argv[sys.argv.index("--")+1]).resolve(); OUT.mkdir(parents=True,exist_ok=True)
def V(x,y,z):return Vector((x,y,z))
Z=V(0,0,1)
def radial(a):return V(cos(a),sin(a),0)
def rgba(c,k=1):return [min(1.,max(0.,v*k)) for v in c]+[1.]
rng=None

class Plant:
    def __init__(self):self.p=[];self.f=[];self.c=[]
    def v(self,p,c):
        self.p.append(tuple(p));self.c.append(c);return len(self.p)-1
    def t(self,a,b,c):
        if (Vector(self.p[b])-Vector(self.p[a])).cross(Vector(self.p[c])-Vector(self.p[a])).length>1e-9:self.f.append((a,b,c))
    def tube(self,path,radii,c,sides=5):
        prev=None
        for j,(p,r) in enumerate(zip(path,radii)):
            axis=(path[min(j+1,len(path)-1)]-path[max(j-1,0)]).normalized()
            side=axis.cross(V(1,0,0))
            if side.length<.1:side=axis.cross(V(0,1,0))
            side.normalize();other=axis.cross(side)
            ring=[self.v(p+(side*cos(i*tau/sides)+other*sin(i*tau/sides))*r,rgba(c,.77+.28*i/sides)) for i in range(sides)]
            if prev:
                for i in range(sides):
                    q=(i+1)%sides;self.t(prev[i],prev[q],ring[i]);self.t(ring[i],prev[q],ring[q])
            prev=ring
        tip=self.v(path[-1],rgba(c,.8))
        for i in range(sides):self.t(prev[i],prev[(i+1)%sides],tip)
    def leaf(self,a,b,width,depth,c,curve=.08):
        axis=(b-a).normalized();side=Z.cross(axis)
        if side.length<.07:side=V(1,0,0)
        else:side.normalize()
        ps=[a]
        for t,w in [(0.23,.60),(.48,1.),(.76,.64)]:
            ps.append(a.lerp(b,t)+side*width*w-Z*depth*.20)
        ps.append(b)
        for t,w in [(.76,.64),(.48,1.),(.23,.60)]:
            ps.append(a.lerp(b,t)-side*width*w-Z*depth*.20)
        ring=[self.v(p,rgba(c,.79+.18*rng.random())) for p in ps]
        center=a.lerp(b,.47)+Z*depth
        top=self.v(center,rgba(c,1.12))
        bottom=self.v(center-Z*depth*1.6,rgba(c,.58))
        for j in range(len(ring)):
            k=(j+1)%len(ring);self.t(top,ring[k],ring[j]);self.t(bottom,ring[j],ring[k])
    def blade(self,root,tip,width,c):
        direction=tip-root;side=Z.cross(direction)
        if side.length<.03:side=radial(rng.random()*tau)
        else:side.normalize()
        # A slender split, tapered grass blade with a subtle central crease.
        up=side.cross(direction.normalized()).normalized()
        prev=[]
        for t,w in [(0.,.27),(.30,1.),(.62,.68),(.87,.32)]:
            p=root.lerp(tip,t)+Z*(.075*t*(1-t))
            row=[self.v(p-side*width*w,rgba(c,.76)),
                 self.v(p+up*width*.14,rgba(c,1.14)),
                 self.v(p+side*width*w,rgba(c,.92)),
                 self.v(p-up*width*.10,rgba(c,.68))]
            if prev:
                for j in range(4):
                    k=(j+1)%4
                    self.t(prev[j],prev[k],row[j]);self.t(row[j],prev[k],row[k])
            prev=row
        end=self.v(tip,rgba(c,1.08))
        for i in range(4):self.t(prev[i],prev[(i+1)%4],end)
    def sphere(self,center,r,aspect,c,sides=7):
        low=self.v(center-Z*r*aspect,rgba(c,.72))
        prev=None
        for z,extent in [(-.57,.77),(0.,1.),(.59,.74)]:
            ring=[self.v(center+radial(i*tau/sides)*r*extent+Z*r*aspect*z,rgba(c,.87+.18*cos(i*tau/sides)*.5+.13*z)) for i in range(sides)]
            if prev:
                for i in range(sides):
                    j=(i+1)%sides;self.t(prev[i],prev[j],ring[i]);self.t(ring[i],prev[j],ring[j])
            else:
                for i in range(sides):self.t(low,ring[(i+1)%sides],ring[i])
            prev=ring
        high=self.v(center+Z*r*aspect,rgba(c,1.18))
        for i in range(sides):self.t(prev[i],prev[(i+1)%sides],high)
    def fit(self):
        low=min(p[2] for p in self.p)
        r=max((p[0]*p[0]+p[1]*p[1])**.5 for p in self.p)
        scale=min(1.,.95/r)
        self.p=[(x*scale,y*scale,max(0.,z-low)) for x,y,z in self.p]
        assert 100<len(self.p)<1100
        assert 150<len(self.f)<1800
        return self

def fern(winter):
    m=Plant();green=(.08,.30,.10) if not winter else (.19,.12,.054)
    for i in range(6 if not winter else 5):
        a=i*tau/(6 if not winter else 5)+rng.uniform(-.15,.15);axis=radial(a);side=radial(a+pi/2)
        length=rng.uniform(.60,.85);height=rng.uniform(.40,.53) if not winter else rng.uniform(.11,.20)
        p=lambda t:axis*(length*t)+Z*(height*sin(t*pi*.75)+.018*t)
        path=[p(t) for t in [0.,.2,.45,.7,1.]]
        m.tube(path,[.014,.012,.010,.008,.002],green,5)
        for j in range(1,7):
            t=j/7
            base=p(t)
            width=length*(.21*(1-t)+.045)
            for direction in [-1.,1.]:
                end=base+side*width*direction+axis*length*.075+Z*(.035*(1-t))
                m.leaf(base,end,width*.24,.014 if not winter else .008,green)
    return m.fit()

def shrub(winter):
    m=Plant()
    bark=(.15,.078,.043) if not winter else (.18,.078,.053);green=(.045,.21,.082)
    for i in range(6):
        a=i*tau/6+rng.uniform(-.18,.18);axis=radial(a);side=radial(a+pi/2)
        start=axis*.05
        end=axis*rng.uniform(.33,.56)+Z*rng.uniform(.46,.68)
        elbow=start.lerp(end,.58)+side*.06
        m.tube([start,start.lerp(elbow,.45),elbow,end],[.018,.014,.009,.004],bark,5)
        for j in range(3):
            t=.42+.23*j
            p=start.lerp(end,t)+side*.025
            direction=1 if j%2 else -1
            q=p+axis*.09+side*direction*.19+Z*.065
            m.tube([p,q],[.007,.0028],bark,4)
            if not winter:
                for k in [-1.,1.]:
                    tip=q+axis*.15+side*k*.065+Z*.055
                    m.leaf(p.lerp(q,.50),tip,.076,.025,green)
                if (i+j)%2==0:
                    m.sphere(q+Z*.023,.042,.89,(.055,.087,.25))
            elif (i+j)%4==0:
                m.sphere(q+Z*.01,.040,.82,(.35,.055,.065))
    return m.fit()

def sedge(winter):
    m=Plant();leaf=(.093,.27,.075) if not winter else (.32,.20,.063)
    for i in range(18):
        a=i*2.399963+rng.uniform(-.2,.2);axis=radial(a)
        root=axis*rng.uniform(.02,.16);h=rng.uniform(.27,.65)
        tip=axis*rng.uniform(.20,.68)+Z*h*(.83 if winter else 1.)
        m.blade(root,tip,rng.uniform(.022,.040),leaf)
    # Some taller seed spikes identify a true sedge clump, not uniform grass.
    for i in range(5):
        a=i*2.39996;axis=radial(a);root=axis*.035;end=axis*.24+Z*(.59+.035*i)
        m.tube([root,root.lerp(end,.54),end],[.009,.006,.003],(.15,.21,.05) if not winter else (.30,.21,.08),5)
        for j in range(3):
            m.sphere(end-Z*.041*j+radial(a+j*2.4)*.022,.022,.85,(.30,.19,.055) if winter else (.38,.30,.10),5)
    return m.fit()

def flower(winter):
    m=Plant();stem=(.07,.23,.09) if not winter else (.22,.15,.073)
    for i in range(4):
        a=i*2.399963;axis=radial(a);start=axis*.045
        tip=axis*rng.uniform(.19,.40)+Z*rng.uniform(.46,.72)
        m.tube([start,start.lerp(tip,.55),tip],[.011,.008,.006],stem,5)
        for j in range(2):
            p=start.lerp(tip,.29+.23*j)
            q=p+radial(a+j*pi*.85)*.18+Z*.07
            m.leaf(p,q,.049,.020,stem)
        # Coneflower's burnt-ochre disk and drooping violet petals. Winter
        # keeps only dry seed heads and curled sepals, never a live blossom.
        m.sphere(tip,.066,.64 if winter else .80,(.19,.13,.058) if winter else (.43,.25,.075))
        for j in range(5 if winter else 9):
            axis=radial(j*tau/(5 if winter else 9)+a*.31)
            base=tip+axis*.04
            q=tip+axis*(.073 if winter else .168)-Z*(.032 if winter else .048)
            m.leaf(base,q,.016 if winter else .033,.008,(.22,.14,.063) if winter else (.42,.25,.57))
    return m.fit()

def reset():
    bpy.ops.object.select_all(action="SELECT");bpy.ops.object.delete(use_global=False)
def make(name,m):
    mesh=bpy.data.meshes.new(name);mesh.from_pydata(m.p,[],m.f);mesh.update()
    for poly in mesh.polygons:poly.use_smooth=True
    obj=bpy.data.objects.new(name,mesh);bpy.context.collection.objects.link(obj)
    mat=bpy.data.materials.new(name+"_paint");mat.use_nodes=True
    bsdf=mat.node_tree.nodes.get("Principled BSDF")
    vertex=mat.node_tree.nodes.new("ShaderNodeVertexColor");vertex.layer_name="Paint"
    mat.node_tree.links.new(vertex.outputs["Color"],bsdf.inputs["Base Color"])
    bsdf.inputs["Roughness"].default_value=.86
    mesh.materials.append(mat)
    colors=mesh.color_attributes.new(name="Paint",type="FLOAT_COLOR",domain="POINT")
    for i,c in enumerate(m.c):colors.data[i].color=c
    return obj
def export(name,obj):
    mesh=obj.data;mesh.calc_loop_triangles()
    p=[];n=[];c=[]
    for i,v in enumerate(mesh.vertices):
        a=v.co;b=v.normal.normalized()
        p.append([round(a.x,7),round(a.z,7),round(-a.y,7)])
        n.append([round(b.x,7),round(b.z,7),round(-b.y,7)])
        c.append([round(k,6) for k in mesh.color_attributes["Paint"].data[i].color])
    ix=[int(v) for tri in mesh.loop_triangles for v in tri.vertices]
    data={"positions":p,"normals":n,"colors":c,"indices":ix}
    f=OUT/(name+".mesh.json");f.write_text(json.dumps(data,separators=(",",":")),encoding="utf8")
    bpy.ops.object.select_all(action="DESELECT");obj.select_set(True);bpy.context.view_layer.objects.active=obj
    bpy.ops.export_scene.gltf(filepath=str(OUT/(name+".glb")),export_format="GLB",use_selection=True)
    print(name,len(p),len(ix)//3,hashlib.sha256(f.read_bytes()).hexdigest())
reset()
forms=[("fern",fern),("shrub",shrub),("sedge",sedge),("wildflower",flower)]
for row,winter in enumerate([False,True]):
    for i,(kind,fn) in enumerate(forms):
        rng=random.Random(39021+i*701)
        name=kind+("_winter" if winter else "_green")
        obj=make(name,fn(winter));export(name,obj)
        obj.location=V((i-1.5)*2.3,(.95 if row else -1.1),0)
        obj.scale=(1.,1.,1.25)
scene=bpy.context.scene;scene.render.engine="CYCLES";scene.cycles.samples=48;scene.cycles.use_denoising=True
scene.render.resolution_x=1800;scene.render.resolution_y=1050;scene.render.resolution_percentage=100
scene.world.color=(.18,.18,.18);scene.view_settings.view_transform="AgX"
bpy.ops.mesh.primitive_plane_add(size=100,location=(0,0,-.012))
mat=bpy.data.materials.new("Botanical studio ground");mat.diffuse_color=(.09,.105,.12,1.);bpy.context.object.data.materials.append(mat)
for location,energy,size in [((2,-4,8),1750,7),((-7,3,6),1100,7),((6,5,5),900,6)]:
    bpy.ops.object.light_add(type="AREA",location=location);lamp=bpy.context.object;lamp.data.energy=energy;lamp.data.size=size
    lamp.rotation_euler=(-lamp.location).to_track_quat("-Z","Y").to_euler()
bpy.ops.object.camera_add(location=(0,-10,12.5));cam=bpy.context.object;cam.rotation_euler=(V(0,0,.2)-cam.location).to_track_quat("-Z","Y").to_euler()
cam.data.type="ORTHO";cam.data.ortho_scale=10.4;scene.camera=cam
bpy.ops.wm.save_as_mainfile(filepath=str(OUT/"native-understory.blend"))
scene.render.filepath=str(OUT/"native-understory.png");scene.render.image_settings.file_format="PNG";bpy.ops.render.render(write_still=True)
