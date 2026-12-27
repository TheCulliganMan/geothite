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
    s=max(1,w+l+d);return(w/s,l/s,d/s,1)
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

# Volumetric paired chambers: compact curved cross-section, no generic
# oval cheeks. The three shell ribs have separate distinct profiles, shoulder
# clearance and progressively sloping dorsal curvature.
for side in (-1,1):
    def chamber(t,a):
        v=max(0,math.sin(PI*t))**.49
        u,f=math.sin(a),math.cos(a)
        center=27+2.5*math.sin(PI*t)
        return ((side*(center+15*v*u),47+25*v*f,-31+55*t),
                pigment(0,.25+.22*max(0,f),.70-.20*max(0,f)))
    mesh_part('pressure chamber',side,'body',12,20,chamber,1)
    for rib,zc in enumerate((-19,-2,13)):
        def armor(t,a,rib=rib,zc=zc):
            v=max(0,math.sin(PI*t))**.48
            u,f=math.sin(a),math.cos(a)
            # Convex dark blue plates lip over adjacent pressure chamber;
            # front plate is broadest, rear one smaller and upturned.
            radius=[.89,1.0,.95][rib]
            width=[10.5,11.4,10.4][rib]
            curve=3.5*(1-f)*v + (rib-1)*1.1*u*v
            p=(side*(27.+(18.0+rib*.7)*radius*v*u),
               49.+(24.+rib*.9)*radius*v*f,
               zc+width*(2*t-1)+curve)
            # Pale broad crest and narrow dark seams follow physical hull.
            rim=(1-abs(t-.26)*4.2)**2 if abs(t-.26)<1/4.2 else 0.
            light=.19+.29*max(0,f)+.17*max(0,u)
            return p,pigment(.66*rim*max(0,f),light, .72-light*.6)
        mesh_part('segmented armor rib',side,'body',8,20,armor,1)
    # Two bracing fins engineered as broad triangular biological fins, with
    # a beveled raised spine and a dark inner panel. Their last ring contracts
    # only at the distal outer tip, not along the entire trailing edge.
    def fin(t,a):
        u,f=math.sin(a),math.cos(a)
        r=max(0,math.sin(PI*t))**.36
        width=(13+18*t)*r
        z=10+10*t+width*u
        x=side*(15+42*t+9*r*u)
        y=29-25*t+5.5*r*f
        stripe=abs(u)**9
        return (x,y,z),pigment(.40*stripe,.58-.17*max(0,-f),.42+.17*max(0,-f)-.35*stripe)
    mesh_part('recoil fin',side,'foot_left' if side<0 else 'foot_right',14,20,fin,1)

# A real editable authoring scene with named mesh groups/rig weights. Show the
# authored parts with the two approved pigment hues, while keeping the exact
# numerical coverage attribute separate for native shiny variants.
for ob in collection.objects:
    mat=bpy.data.materials.new(ob.name)
    mat.diffuse_color=(.11,.29,.61,1) if 'rib' in ob.name else (.12,.51,.88,1)
    mat.use_nodes=True
    bsdf=mat.node_tree.nodes.get('Principled BSDF');bsdf.inputs['Base Color'].default_value=mat.diffuse_color
    bsdf.inputs['Roughness'].default_value=.36;bsdf.inputs['Metallic'].default_value=.20
    ob.data.materials.append(mat)
scene=bpy.context.scene;scene['native_geometry']='Musketunge pressure shell and recoil fins · native joint names and palette coverage'
scene['native_rebuild']='tools/build-northstar-musketunge.py'
(out/'musketunge-carapace.json').write_text(json.dumps(dict(schema=1,parts=parts),separators=(',',':'))+'\n',encoding='utf8')
bpy.ops.wm.save_as_mainfile(filepath=str((out/'musketunge-carapace.blend').resolve()),compress=True)
print('native parts',len(parts),'vertices',sum(len(p['positions']) for p in parts),'triangles',sum(len(p['indices'])//3 for p in parts))
