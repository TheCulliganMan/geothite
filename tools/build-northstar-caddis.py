"""Editable original caddis family sculpt, based on the approved 2603 front/back art.
Native +Y up/+Z face; Blender +Z up/-Y face. Export pigment coverage and
unchanged native joint IDs, not material RGB. No third-party meshes.
blender -b --threads 2 --python tools/build-northstar-caddis.py -- OUTPUT [PREVIEW_DIR]
"""
import bpy,bmesh,json,sys,math
from pathlib import Path
from mathutils import Vector
args=sys.argv[sys.argv.index('--')+1:]; out=Path(args[0]);out.mkdir(parents=True,exist_ok=True)
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
scene=bpy.context.scene
parts=[]; groups={}; PALETTES={'tesslarv':((255,255,255),(198,173,107),(66,107,123),(12,15,19)), 'mothosaic':((255,255,255),(198,156,239),(66,82,165),(13,17,35))}
for species in PALETTES:
    col=bpy.data.collections.new('Northstar / '+species);scene.collection.children.link(col);groups[species]=col

def xyz(p):x,y,z=p;return(x/100,-z/100,y/100)
def native(p):return[round(p.x*100,5),round(p.z*100,5),round(-p.y*100,5)]
def ink(n):return tuple(float(n==k) for k in range(3))
def material(species,c):
    key=species+' pigment '+str(c); m=bpy.data.materials.get(key)
    if m:return m
    m=bpy.data.materials.new(key);m.use_nodes=True
    def linear(v):v=v/255;return v/12.92 if v<=.04045 else ((v+.055)/1.055)**2.4
    tint=tuple(linear(v) for v in PALETTES[species][c])+(1,);m.diffuse_color=tint
    b=m.node_tree.nodes.get('Principled BSDF');b.inputs['Base Color'].default_value=tint;b.inputs['Roughness'].default_value=.43 if species=='mothosaic' and c in (1,2) else .74
    return m

def mesh(species,name,joint,vertices,faces,colors,smooth=False,sub=0):
    me=bpy.data.meshes.new(name);me.from_pydata([xyz(v) for v in vertices],[],faces);me.update()
    bm=bmesh.new();bm.from_mesh(me);bmesh.ops.recalc_face_normals(bm,faces=list(bm.faces));bm.to_mesh(me);bm.free()
    attr=me.color_attributes.new(name='NativePigmentWeights',type='FLOAT_COLOR',domain='POINT')
    for i,c in enumerate(colors):attr.data[i].color=ink(c)+(1,)
    ob=bpy.data.objects.new(name,me);groups[species].objects.link(ob);ob['native_joint']=joint;ob['native_species']=species;ob['native_part']=name
    ob['art_provenance']='Original measured control cage from approved regional front and rear 2603 artwork'
    # Keep display material tied to the same coverage colors used by export.
    for c in range(4):me.materials.append(material(species,c))
    for poly in me.polygons:
        poly.use_smooth=smooth;poly.material_index=max(range(4),key=lambda c:sum(colors[i]==c for i in poly.vertices))
    if sub:
        mod=ob.modifiers.new('Controlled hand-shaped subdivision','SUBSURF');mod.levels=sub;mod.render_levels=sub
    bpy.context.view_layer.update();g=bpy.context.evaluated_depsgraph_get();ev=ob.evaluated_get(g);m=ev.to_mesh(preserve_all_data_layers=True,depsgraph=g);m.calc_loop_triangles();a=m.color_attributes['NativePigmentWeights']
    parts.append(dict(species=species,name=name,joint=joint,positions=[native(v.co)for v in m.vertices],normals=[[round(v.normal.x,6), round(v.normal.z,6), round(-v.normal.y,6)] for v in m.vertices],pigments=[[round(a.data[i].color[k],6) for k in range(3)]for i in range(len(m.vertices))],indices=[i for t in m.loop_triangles for i in t.vertices]));ev.to_mesh_clear()

def polygon(species,name,joint,points,normal,shade,shrink=1,thick=1.8,lift=0,bevel=.10):
    """Solid faceted enamel/stone plate, bevel rings not stacked ovals."""
    p=[Vector(v) for v in points];center=sum(p,Vector())/len(p);n=Vector(normal).normalized();p=[center+(v-center)*shrink for v in p]
    verts=[];colors=[];faces=[];N=len(p)
    # Four matched rings, closed cap faces; a slight rim catches light.
    for ring,(size,h,c) in enumerate([(1-bevel,-thick/2,shade),(1,-thick*.25,shade),(1,thick*.23,shade),(1-bevel,thick/2,shade)]):
        for k,v in enumerate(p):
            q=size
            if species=='tesslarv' and name.startswith('beveled case tile'):
                # Broad pebble bevels, irregular upper face and a dark
                # mineral rim. Retain lower fitted socket perimeter and
                # the original four-ring closed stone topology.
                if ring==3:q=1-bevel-.075-.045*math.sin(k*2.8+sum(map(ord,name))*.11)
                if ring==0:c=3
                elif ring==1:c=2 if shade==1 else 3
                else:c=shade
            vertex=center+(v-center)*q+n*(h+lift)
            if species=='tesslarv' and ring==3 and name in ('beveled case tile 1.2','beveled case tile 4.1','beveled case tile 4.6'):
                # At strongly twisted seam faces project the exposed
                # stone onto a real outer plane. This prevents the
                # triangulated lower cap from cutting into the top.
                exposed=max((edge-center).dot(n) for edge in p)+h+lift
                vertex+=n*(exposed-(vertex-center).dot(n))
            verts.append(tuple(vertex));colors.append(c)
    for j in range(3):
        for k in range(N):a=j*N+k;b=j*N+(k+1)%N;faces.append((a,b,b+N,a+N))
    faces.extend([tuple(range(N-1,-1,-1)),tuple(range(3*N,4*N))]);mesh(species,name,joint,verts,faces,colors)

def loft(species,name,joint,rows,columns,colors,sub=1):
    """Individual anatomical silhouettes and tapered cross sections."""
    v=[];f=[];p=[]
    for j,(cy,cz,wx,hy) in enumerate(rows):
        for k in range(columns):
            a=k*math.tau/columns;u=math.sin(a);c=math.cos(a)
            v.append((wx*u,cy+hy*c,cz));p.append(colors(j,k,c))
    for j in range(len(rows)-1):
        for k in range(columns):a=j*columns+k;b=j*columns+(k+1)%columns;f.append((a,b,b+columns,a+columns))
    f.extend([tuple(range(columns-1,-1,-1)),tuple(range((len(rows)-1)*columns,len(rows)*columns))]);mesh(species,name,joint,v,f,p,True,sub)

# TESSLARV. A single angular pebble-case silhouette rather than an
# assortment of spheres. Rear narrows, upper ridge is tall, lower edge is broad.
# Mortar cage rings are laid along the long body axis.
rings=[(-43,34,10,11),(-34,36,19,24),(-16,40,26,32),(3,36,27,29),(23,29,17,16)]
N=6; case=[]
for z,y,w,h in rings:
    for i in range(N):
        a=i*math.tau/N+(.10,-.05,.08,-.10,.03)[len(case)//N]
        # Unequal facet widths and staggered longitudinal seams; no regular
        # brick grid. The opposing side retains the same river case structure.
        ring_index=len(case)//N
        # Keep the endcap extents; stagger only interior shared stone
        # seam coordinates to make a genuine interlocking mosaic.
        offset=(0,2,-3,1,2,-1)[i] * (1 if ring_index in (1,3) else -.5)
        if ring_index in (1,2,3):
            offset+=(-3.0,4.5,-2.0,3.5,-4.0,2.5)[i] * (1 if ring_index != 2 else -1)
        case.append((w*math.sin(a),y+h*math.cos(a),z+offset))
faces=[]
for j in range(len(rings)-1):
    for i in range(N):
        a=j*N+i;b=j*N+(i+1)%N;faces.append((a,b,b+N,a+N))
faces.extend([tuple(range(N-1,-1,-1)),tuple(range((len(rings)-1)*N,len(rings)*N))])
mesh('tesslarv','continuous dark mortar case','body',case,faces,[3]*len(case),False)
# Alternating large ochre and slate stone plates follow the source mosaic's
# broad facets. Each sits over one real hull face, so back view stays coherent.
for j in range(len(rings)-1):
    for i in range(N):
        if i in (2,3):continue  # floor contact remains an unadorned hull
        a=j*N+i;b=j*N+(i+1)%N;ps=[Vector(case[k])for k in (a,b,b+N,a+N)]
        ctr=sum(ps,Vector())/4;rad=Vector((ctr.x,ctr.y-(rings[j][1]+rings[j+1][1])/2,0)).normalized()
        # Large dorsal tan tile, slate below; stagger at either end.
        # The approved case is ochre dorsally and slate on its side,
        # with a small irregular lower ochre vestige at its rear.
        c=1 if (i in (0,5) and (j,i)!=(0,5)) or (j,i) in ((0,4),(3,1)) else 2
        # A steeply twisted frontal facet requires extra seating above
        # the mortar triangles; prevent hull poking through the face.
        lift=2.3 if j==0 and i==1 else 1.8
        polygon('tesslarv',f'beveled case tile {j+1}.{i+1}','body',ps,rad,c,.96 if (i+j)%2 else .91,3.4+.5*((i+j)%3),lift,.10+.03*((i+j)%3))
# Distinct posterior end tile, ring lip and exposed lower head connected to
# the original jaw, eyes and leg joints at runtime.
polygon('tesslarv','ochre closed posterior plate','body',[case[i] for i in range(N)],(0,0,-1),1,.90,3.2,1.8,.12)
loft('tesslarv','larval exposed head','head',[(28,3,8,10),(29,11,15,15),(29,20,17,16),(28,31.0,15,14),(27,37.0,9,10)],18,lambda j,k,c: 0 if j>=3 and c>-.55 else (2 if c>-.5 else 3),1)

# MOTHOSAIC. Each side has one tall triangular forewing and one broad swept
# hindwing. Native fore/tip pivot hierarchy remains the existing flap rig.
# Hand-authored cell outlines share exact vertices across genuine leading
# seams, unlike the earlier four overlapping rib-blades on either side.
fore=[(8,48,2),(14,72,-6),(34,105,-16),(41,109,-17),(56,89,-19),(72,70,-22),(50,53,-15),(25,47,-5)]
fore_center=(42,77,-10)
hind=[(10,49,2),(31,60,-8),(54,62,-15),(76,49,-20),(96,31,-21),(92,24,-19),(65,29,-13),(36,40,-6),(21,46,-2)]
hind_center=(51,43,-9)
# Three broad asymmetrical enamel cells per lobe, deliberately not a radial
# star of little triangles. The pale leading vein follows one curved seam.
for side,tip in [(-1,'left_tip'),(1,'right_tip')]:
    for label,outline,center,tiles in [
        ('forewing',fore,fore_center,[([0,1,2,8],2),([2,3,4,5,8],1),([5,6,7,0,8],2)]),
        ('hindwing',hind,hind_center,[([0,1,2,9],1),([2,3,4,5,9],2),([5,6,7,8,0,9],2)])
    ]:
        mirror=lambda p:(side*p[0],p[1],p[2]);outline=[Vector(mirror(p)) for p in outline]+[Vector(mirror(center))]
        for k,(corners,c) in enumerate(tiles):
            ps=[outline[i] for i in corners]
            n=(ps[1]-ps[0]).cross(ps[2]-ps[0]).normalized()
            if n.z<0:n=-n
            polygon('mothosaic',f'{label} {side:+d} dark joined substrate {k}',tip,ps,n,3,1.,2.1,0,.025)
            for face in (-1,1):
                nn=n*face
                if k==0:polygon('mothosaic',f'{label} {side:+d} ivory vein {k} {face}',tip,ps,nn,0,.93,.48,1.20,.04)
                polygon('mothosaic',f'{label} {side:+d} glass cell {k} {face}',tip,ps,nn,c,.87 if k==0 else .95,.78,1.60,.055)
# Curved segmented thorax and abdomen with a distinct pale face.
loft('mothosaic','tapered silk thorax and abdomen','body',[(23,-25,4,5),(34,-20,9,12),(41,-7,13,18),(44,4,15,21),(45,13,12,17),(49,18,7,9)],24,lambda j,k,c: 2 if j<2 or c<-.3 else (0 if k in (0,1,23) else 1),1)
loft('mothosaic','forward expressive face','head',[(54,5,10,10),(56,12,14,14),(56,18,15,15),(56,24,13,13),(55,29,8,9)],24,lambda j,k,c: 0 if j>=3 and c>-.55 else (1 if c>.05 else 2),1)

scene['source']='Original Tesslarv and Mothosaic native closed case mosaic / four-panel adult wings'
scene['native_rebuild']='tools/build-northstar-caddis.py'
(out/'caddis-family.json').write_text(json.dumps(dict(schema=1,parts=parts),separators=(',',':'))+'\n',encoding='utf8')
bpy.ops.wm.save_as_mainfile(filepath=str((out/'caddis-family.blend').resolve()),compress=True)
print('Native parts',len(parts),'vertices',sum(len(p['positions']) for p in parts),'triangles',sum(len(p['indices'])//3 for p in parts))
# Optional CPU-only native-source geometry previews. The final runtime face,
# antenna, legs and motion are deliberately not simulated in this authoring view.
if len(args)>1:
    preview=Path(args[1]);preview.mkdir(parents=True,exist_ok=True)
    scene.render.engine='CYCLES';scene.cycles.device='CPU';scene.cycles.samples=12;scene.render.threads_mode='FIXED';scene.render.threads=2
    scene.render.resolution_x=512;scene.render.resolution_y=512;scene.render.resolution_percentage=100
    scene.world.color=(.12,.12,.12);scene.view_settings.view_transform='Standard'
    def point_at(o,p):o.rotation_euler=(Vector(p)-o.location).to_track_quat('-Z','Y').to_euler()
    bpy.ops.object.camera_add(location=(2.2,-3.4,1.7));cam=bpy.context.object;scene.camera=cam;cam.data.type='ORTHO'
    for pos,power,size in [((1.4,-2.1,3),160,2.5),((-1.7,-.4,1.6),95,2),((0,2.5,2.4),165,2)]:
        bpy.ops.object.light_add(type='AREA',location=pos);o=bpy.context.object;o.data.energy=power;o.data.shape='DISK';o.data.size=size;point_at(o,(0,0,.4))
    for species,col in groups.items():
        for key,c in groups.items():c.hide_render=key!=species
        cam.data.ortho_scale=1.25 if species=='tesslarv' else 2.4;point_at(cam,(0,0,.35 if species=='tesslarv' else .57));scene.render.filepath=str(preview/(species+'-authored.png'));bpy.ops.render.render(write_still=True)
