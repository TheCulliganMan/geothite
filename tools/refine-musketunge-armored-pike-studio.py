"""Shape the existing Musketunge pike and restore its original silver/olive armor palette."""
from pathlib import Path
import json

import bpy
import numpy as np

EXPECTED=Path(__file__).resolve().parents[1]/'art/minnesota-studio/Musketunge.blend'
assert Path(bpy.data.filepath).resolve()==EXPECTED
scene=bpy.context.scene
assert not scene.get('northstar_musketunge_armored_pike'), 'Refuse repeated source deformation'
scene.frame_set(1)
collection=next(c for c in scene.collection.children if c.name.casefold()=='musketunge')


def rgb(s):
    c=np.array(list(bytes.fromhex(s)))/255.
    return np.where(c<=.04045,c/12.92,((c+.055)/1.055)**2.4)


def smooth(t):
    t=np.clip(t,0.,1.)
    return t*t*(3.-2.*t)


def coords(data): return np.array([tuple(v.co) for v in data],dtype=np.float64)


def source(obj):
    keys=obj.data.shape_keys.key_blocks if obj.data.shape_keys else None
    base=coords(keys[0].data if keys else obj.data.vertices)
    low,high=base.min(0),base.max(0);center=(low+high)*.5;half=(high-low)*.5
    return base,center,half,(base-center)/np.maximum(half,.00001),keys


def set_geometry(obj,old,new,keys,disable_subsurf=True):
    delta=new-old
    if keys:
        key_values=[coords(k.data) for k in keys]
        for k,values in zip(keys,key_values):
            for dst,p in zip(k.data,values+delta):dst.co=p
        for k,values in zip(keys[1:],key_values[1:]):
            assert np.max(np.abs((coords(k.data)-coords(keys[0].data))-(values-key_values[0])))<8.e-7
    for dst,p in zip(obj.data.vertices,new):dst.co=p
    if disable_subsurf:
        for mod in obj.modifiers:
            if mod.type=='SUBSURF':mod.levels=0;mod.render_levels=0
        for poly in obj.data.polygons:poly.use_smooth=False
    obj.data.update()
    return dict(object=obj.name,vertices=len(old),mean_shift=float(np.linalg.norm(delta,axis=1).mean()),maximum_shift=float(np.linalg.norm(delta,axis=1).max()),shape_keys=len(keys) if keys else 0)


def set_color(obj,color):
    attr=obj.data.color_attributes['Pigment']
    for dst,c in zip(attr.data,color):dst.color=(float(c[0]),float(c[1]),float(c[2]),1.)
    material=obj.data.materials[0];tree=material.node_tree
    node=tree.nodes.get('Orthocone pigment')
    if node: return
    node=tree.nodes.new('ShaderNodeVertexColor');node.name='Orthocone pigment';node.label='Pigment on pale mineral cone and paddle';node.layer_name='Pigment'
    def bind(socket):
        for _ in range(20):
            if not socket.is_linked:
                tree.links.new(node.outputs['Color'],socket);return
            src=socket.links[0].from_node
            if src==node:return
            if src.type=='RGB':
                for link in tuple(src.outputs[0].links):tree.links.new(node.outputs['Color'],link.to_socket)
                return
            if src.type=='MIX_RGB':socket=src.inputs[1];continue
            if src.type=='VERTEX_COLOR' and src.layer_name=='Pigment':return
            raise RuntimeError(f'Unexpected pigment chain {material.name}: {src.type}')
        raise RuntimeError('Pigment chain is cyclic')
    cel=next(n for n in tree.nodes if n.type=='GROUP'and 'Pigment'in n.inputs)
    principled=next(n for n in tree.nodes if n.type=='BSDF_PRINCIPLED')
    bind(cel.inputs['Pigment']);bind(principled.inputs['Base Color'])





def reshape(obj):
    base,center,half,q,keys=source(obj)
    x,y,z=base.T
    new=base.copy()
    label=obj.name.split('.')[0]
    if label=='Caudal fork':
        # Original fork has its own dynamic pose. Shorten only the distal
        # fin, not the articulated root at y≈1.68.
        reach=smooth((y-1.90)/.9)
        new[:,1]-=.19*reach
        new[:,2]+=(2.06-z)*.16*reach
    else:
        # Every neighboring head surface uses the same continuous field.
        # The long muskie jaw still leads but is blunt and broad, not a
        # needle; the armored midbody gets a deep, powerful dorsal profile.
        snout=smooth((-y-1.62)/1.30)
        body=smooth((y+1.85)/1.10)*smooth((1.65-y)/.82)
        centerline=.07-.08*np.clip((y+1.)/2.,0.,1.)
        new[:,0]=centerline+(x-centerline)*(1.+.21*snout+.14*body)
        new[:,1]=y+.31*snout
        new[:,2]=z+(z-1.55)*.13*body
        # Deepen the jaw above/below the mouth using the same continuous
        # field on jawline, naris, eyes and trunk, preserving their joins.
        new[:,2]+=(z-1.02)*.20*snout
        if label=='Dorsal':
            above=smooth((z-2.40)/1.0)
            new[:,2]-=.67*above
        elif label=='Anal':
            below=smooth((.83-z)/.60)
            new[:,2]+=.20*below
        elif label=='Pectoral':
            # Fin roots follow the widened body, tips remain articulate.
            new[:,2]+=.08*smooth((.80-z)/.58)
        # Existing pressure chambers must remain seated. Flatten their
        # overly proud round rings together, retaining Inhale deltas.
        if label.startswith(('Gill gasket','Pressure chamber','Operculum','Inner coil','Intake','Tide line')):
            outer=np.sign(x)
            new[:,0]-=.115*outer*smooth((abs(x)-.72)/.60)
            # Shift lower points posterior into a broad angled gill plate.
            new[:,1]+=.085*(1.-smooth((z-.9)/1.30))
    return set_geometry(obj,base,new,keys,disable_subsurf=False)


old_colors=np.array([rgb(s) for s in ('53bdff','493da7','255073','141735','f7fffc','373ab9','c0e8ff','8295ff')])
new_colors=np.array([rgb(s) for s in ('a4bdcd','4a5241','414a38','202824','e0eff0','53634e','c9d9df','7d9083')])


def remap(color):
    color=np.array(color[:3]);old=np.sqrt(old_colors);new=np.sqrt(new_colors);s=np.sqrt(np.clip(color,0.,1.))
    dist=np.linalg.norm(old-s,axis=1);idx=dist.argmin()
    # Transfer blue pigment to the original packed silver/olive palette,
    # preserving local shade and untouched whites and eye highlights.
    w=smooth((.58-dist[idx])/.30)
    return np.clip(s+w*(new[idx]-old[idx]),0.,1.)**2


def repaint(obj,seen):
    label=obj.name.split('.')[0]
    if label.startswith(('Eye','Upper lid')):return
    attr=obj.data.color_attributes['Pigment']
    for dst in attr.data:
        rgb2=remap(dst.color);dst.color=(*rgb2,1.)
    m=obj.data.materials[0]
    if m.name in seen:return
    seen.add(m.name)
    for node in m.node_tree.nodes:
        sockets=[]
        if node.type=='RGB':sockets=[node.outputs[0]]
        elif node.type=='MIX_RGB':sockets=[s for s in node.inputs[1:] if not s.is_linked]
        elif node.type=='GROUP' and 'Pigment' in node.inputs and not node.inputs['Pigment'].is_linked:sockets=[node.inputs['Pigment']]
        elif node.type=='BSDF_PRINCIPLED' and not node.inputs['Base Color'].is_linked:sockets=[node.inputs['Base Color']]
        for sock in sockets:
            color=remap(sock.default_value);sock.default_value=(*color,1.)
    m.diffuse_color=(*remap(m.diffuse_color),1.)


receipts=[];seen=set();count=0
for obj in collection.all_objects:
    if obj.type!='MESH':continue
    receipts.append(reshape(obj));repaint(obj,seen);count+=1
assert count==36,count
scene['northstar_musketunge_armored_pike']='Broad muscular flattened pike jaw, longer armored silver/olive trunk, compact fins and seated gill pressure plates; original rig and shape motions preserved'
bpy.context.preferences.filepaths.save_version=0
bpy.ops.wm.save_as_mainfile(filepath=str(EXPECTED),compress=True)
print(json.dumps({'parts':count,'materials':len(seen),'geometry':receipts},indent=2))
