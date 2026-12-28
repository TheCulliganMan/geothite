"""Original native Musketunge high-resolution, editable Blender carapace.
Run: blender -b --threads 2 --python tools/build-northstar-musketunge.py -- OUTPUT
Native coordinates: +Y up, +Z face; Blender +Z up, -Y face. The three color
channels exported here are pigment COVERAGE, not material RGB. Native runtime
applies the original normal/shiny four-ink palettes and existing joint clips.
"""
import bpy, bmesh, json, math, sys
from pathlib import Path
from mathutils import Vector
PI=math.pi
out=Path(sys.argv[sys.argv.index('--')+1])
out.mkdir(parents=True,exist_ok=True)
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
collection=bpy.data.collections.new('Northstar · Musketunge / native pressure carapace')
bpy.context.scene.collection.children.link(collection)
parts=[]
def xyz(p):
    x,y,z=p; return(x/100,-z/100,y/100)
def native(p): return [round(p.x*100,4),round(p.z*100,4),round(-p.y*100,4)]
def pigment(w,l,d):
    w,l,d=(max(0,q) for q in (w,l,d));s=max(1,w+l+d);return(w/s,l/s,d/s,1)
def mesh_part(name, side, joint, rows, sides, sampler, level):
    verts=[];colors=[];faces=[]
    # Single cap vertices; every intermediate control ring is hand-shaped.
    for j in range(rows+1):
        count=1 if j in (0,rows) else sides
        for i in range(count):
            p,c=sampler(j/rows,2*PI*i/sides)
            verts.append(xyz(p));colors.append(c)
    def ring(j,i):return 1+(j-1)*sides+i%sides
    for i in range(sides):
        faces.append((0,ring(1,i),ring(1,i+1)))
        for j in range(1,rows-1):
            faces.append((ring(j,i),ring(j+1,i),ring(j+1,i+1),ring(j,i+1)))
        faces.append((ring(rows-1,i),len(verts)-1,ring(rows-1,i+1)))
    label=f'{name} / {side:+d}'
    me=bpy.data.meshes.new(label);me.from_pydata(verts,[],faces);me.update()
    # Winding is recalculated on each real closed surface, including mirror.
    bm=bmesh.new();bm.from_mesh(me);bmesh.ops.recalc_face_normals(bm,faces=list(bm.faces));bm.to_mesh(me);bm.free()
    attr=me.color_attributes.new(name='NativePigmentWeights',type='FLOAT_COLOR',domain='POINT')
    for i,c in enumerate(colors): attr.data[i].color=c
    for poly in me.polygons:poly.use_smooth=True
    obj=bpy.data.objects.new(label,me);collection.objects.link(obj)
    obj['native_joint']=joint;obj['native_part']=name
    mod=obj.modifiers.new('Sculpt surface / controlled subdivision','SUBSURF')
    mod.levels=level;mod.render_levels=level
    obj['art_provenance']='Original control cage based on approved MN_265 anatomical pressure-chamber sprite'
    bpy.context.view_layer.update()
    graph=bpy.context.evaluated_depsgraph_get()
    ev=obj.evaluated_get(graph);final=ev.to_mesh(preserve_all_data_layers=True,depsgraph=graph)
    final.calc_loop_triangles()
    attr=final.color_attributes['NativePigmentWeights']
    positions=[native(v.co) for v in final.vertices]
    normals=[[round(v.normal.x,6),round(v.normal.z,6),round(-v.normal.y,6)] for v in final.vertices]
    mix=[[round(max(0,min(1,attr.data[i].color[k])),6) for k in range(3)] for i in range(len(final.vertices))]
    triangles=[i for t in final.loop_triangles for i in t.vertices]
    parts.append(dict(name=name,joint=joint,positions=positions,normals=normals,pigments=mix,indices=triangles))
    ev.to_mesh_clear()

# Native pressure organs are paired, embedded opercula, not round
# external tanks. The dark living chamber grows from the trunk; three
# thin beveled swept shoulder plates over it create the distinctive
# blue-violet gill flutes. Only the hinged anterior cover flexes.
for side in (-1,1):
    def chamber(t,a):
        r=max(0,math.sin(PI*t))**.52
        u,f=math.sin(a),math.cos(a)
        center=21+3.4*math.sin(PI*t)
        x=side*(center+8.3*r*u)
        y=44+21*r*f
        z=-12+58*t-5*r*f
        # Dark indigo chamber sides; broken broad cyan ridge and pale lip.
        stripe=max(0,min(1,(math.cos(t*math.tau*2.75+f*2.9)-.08)*5.1))
        light=(.07+.91*stripe)*max(0,min(1,(.56-f)*2.2))*max(0,min(1,(u+.45)*2.4))
        white=.55*max(0,min(1,(-f-.45)*3.4))
        return (x,y,z),pigment(white,light*(1-white),(.80-light*.76)*(1-white))
    mesh_part('pressure chamber',side,'body',12,18,chamber,1)
    for rib,zc in enumerate((-3,13,29)):
        def armor(t,a,rib=rib,zc=zc):
            r=max(0,math.sin(PI*t))**.44
            u,f=math.sin(a),math.cos(a)
            y=25+46*t-5.8*t**2.0
            # Long curved steel-like flute: thin side-normal lip, curved
            # rearward toward its tapered upper end, never a circular ring.
            x=side*(24.+4.2*r+1.5*r*f+.65*math.sin(t*PI*2)-1.5*max(0,min(1,(t-.52)*2.2)))
            z=zc+10.1*r*math.copysign(abs(u)**.68,u)-11.5*t+3.8*math.sin(PI*t)
            edge=max(0,min(1,(u-.12)*3.4))*max(0,f+.28)
            top=max(0,min(1,(t-.65)*3.))*max(0,f)
            white=.19*edge*top
            slot=max(0,1-abs(u+.44)*4.1)*max(0,f)*.81
            light=(.10+.81*edge+.24*top)*(1-white)*(1-slot)
            dark=(1-white-light)*.75*(1-slot)
            return (x,y,z),pigment(white*(1-slot),light,dark)
        mesh_part('segmented armor rib',side,'body',10,16,armor,1)
    # Live anterior operculum follows the native paired pectoral joint.
    # It opens from an embedded root and stays a shallow gill crescent.
    def operculum(t,a):
        r=max(0,math.sin(PI*t))**.5
        u,f=math.sin(a),math.cos(a)
        x=side*(23+6.2*r+1.7*r*f)
        y=26+39*t
        z=36+5.5*r*u-9*t+3*math.sin(PI*t)
        # Dark narrow gill aperture, pale cyan broken outside rim.
        lip=max(0,min(1,(u-.22)*2.8))*max(0,f)
        black=max(0,1-abs(u-.40)*4.6)*max(0,f)**.3*.85
        white=.60*lip
        return (x,y,z),pigment(white*(1-black),(.26+.61*lip)*(1-white)*(1-black),(.62-.47*lip)*(1-white)*(1-black))
    mesh_part('hinged pressure gill',side,'foot_left' if side<0 else 'foot_right',14,16,operculum,0)
    # Swept thin triangular recoil fin; distinct live shoulder attachment,
    # stiff cyan ray in a dark membrane, pointed rear-lateral tip.
    def fin(t,a):
        u,f=math.sin(a),math.cos(a)
        r=max(0,math.sin(PI*t))**.52
        width=(10+15*math.sin(PI*t))*r
        z=13-30*t+width*u
        x=side*(14+44.6067*t+4*r*u)
        y=31-28.0313*t+2.1*r*f+2.5*r*abs(u)
        stripe=max(0,1-abs(u-.30)*5.5)
        edge=max(0,min(1,(abs(u)-.74)*3.1))
        white=.34*stripe*max(0,f)
        light=(.05+.77*stripe+.27*edge)*(1-white)
        return (x,y,z),pigment(white,light,max(0,1-white-light)*.76)
    mesh_part('recoil fin',side,'foot_left' if side<0 else 'foot_right',16,18,fin,0)

# A real editable authoring scene with named mesh groups/rig weights. Show the
# authored parts with the two approved pigment hues, while keeping the exact
# numerical coverage attribute separate for native shiny variants.
for ob in collection.objects:
    mat=bpy.data.materials.new(ob.name)
    mat.use_nodes=True;bsdf=mat.node_tree.nodes.get('Principled BSDF')
    bsdf.inputs['Roughness'].default_value=.61;bsdf.inputs['Metallic'].default_value=.08
    colors=ob.data.color_attributes.new(name='PreviewApprovedPalette',type='FLOAT_COLOR',domain='POINT')
    anchors=((1,1,1),(164/255,189/255,205/255),(74/255,82/255,65/255),(0,0,0))
    for i,q in enumerate(ob.data.color_attributes['NativePigmentWeights'].data):
        w=q.color;rgb=[sum((w[j] if j<3 else max(0,1-sum(w[:3])))*anchors[j][k] for j in range(4)) for k in range(3)]
        colors.data[i].color=tuple(v/12.92 if v<=.04045 else ((v+.055)/1.055)**2.4 for v in rgb)+(1,)
    a=mat.node_tree.nodes.new('ShaderNodeVertexColor');a.layer_name='PreviewApprovedPalette';mat.node_tree.links.new(a.outputs['Color'],bsdf.inputs['Base Color'])
    ob.data.materials.append(mat)
scene=bpy.context.scene;scene['native_geometry']='Musketunge pressure shell and recoil fins · native joint names and palette coverage'
scene['native_rebuild']='tools/build-northstar-musketunge.py'
(out/'musketunge-carapace.json').write_text(json.dumps(dict(schema=1,parts=parts),separators=(',',':'))+'\n',encoding='utf8')
bpy.ops.wm.save_as_mainfile(filepath=str((out/'musketunge-carapace.blend').resolve()),compress=True)
print('native parts',len(parts),'vertices',sum(len(p['positions']) for p in parts),'triangles',sum(len(p['indices'])//3 for p in parts))
