"""Second Cindore refinement: triangular slag summit and coherent inset gaze."""
from pathlib import Path
import json

import bpy
import numpy as np

EXPECTED=Path(__file__).resolve().parents[1]/'art/minnesota-studio/iron-range/Cindore.blend'
assert Path(bpy.data.filepath).resolve()==EXPECTED
scene=bpy.context.scene
assert not scene.get('northstar_cindore_peak_stack'), 'Refuse repeated source deformation'
scene.frame_set(1)
collection=next(c for c in scene.collection.children if c.name.casefold()=='cindore')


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





def sculpt(obj):
    base,center,half,q,keys=source(obj)
    # All original surfaces share a continuous resting-world deformation,
    # converted back into each unchanged object's local coordinate frame.
    # Exact original pivots, transforms, baselines and animation channels
    # stay untouched. Source shape-key deltas are copied unchanged.
    matrix=np.array(obj.matrix_world);inv=np.linalg.inv(matrix)
    world=base@matrix[:3,:3].T+matrix[:3,3]
    x,y,z=world.T
    label=obj.name.split('.')[0]
    idx=int(obj.name.split('.')[1]) if label=='Ore' and '.' in obj.name else 0
    if label=='Ore' and idx in (8,16):
        return dict(object=obj.name,vertices=len(base),mean_shift=0.,maximum_shift=0.,shape_keys=len(keys) if keys else 0)
    # The original packed Cindore is a low broad foundation rising to a
    # narrow triangular rock summit; not a sphere wearing a flame hat.
    # Taper becomes strong above the midline, but the four lower foot/arm
    # articulations still have deeply overlapping source roots.
    fx=np.interp(z,[0.,.43,.76,1.10,1.45,1.80,2.10,2.53],[1.,1.,.98,.87,.72,.53,.37,.30])
    fy=np.interp(z,[0.,.43,.9,1.3,1.7,2.1,2.53],[1.,1.,.99,.91,.76,.57,.45])
    new=world.copy()
    # Modest asymmetric slant at the summit, preserving the base and the
    # original hot longitudinal seam along the rear core.
    drift=.08*smooth((z-1.05)/1.10)
    new[:,0]=x*fx+drift
    new[:,1]=y*fy
    new[:,2]=np.interp(z,[0.,.43,.85,1.15,1.48,1.80,2.12,2.527],[0.,.43,.92,1.30,1.72,2.07,2.32,2.527])
    if label=='Ore' and idx in (4,5,6,7,12,13,14,15):
        # Smaller dragged ore fists fit close to the lower triangular pile.
        # Their pivot-side anchoring is retained, not re-parented.
        outer=smooth((abs(x)-.82)/.75)
        new[:,0]-=.15*np.sign(x)*outer
    if label!='Ore' and label!='Flare':
        # Eye assemblage is a coherent inset, not an oversized visor.
        # Scale the black glass and both lens/pupil/spark families together
        # about their original mask midpoint, so pupil glints remain insets.
        new[:,0]=.76*new[:,0]
        new[:,2]=1.22+.69*(new[:,2]-1.22)
        # Bring the glass into the narrowed face rather than leaving a
        # disconnected sphere forward of the newly tapered rock front.
        new[:,1]+=.028
    if label=='Flare':
        # Keep full original apex height; merge the flame's lower half into
        # the raised dark summit, so it reads as molten exposed slag.
        new[:,0]=x*.72+drift
        new[:,1]=y*.80
    local=new@inv[:3,:3].T+inv[:3,3]
    result=set_geometry(obj,base,local,keys,disable_subsurf=False)
    if label=='Ore' and idx==0:
        # Existing hot seam mask indexes the same moved vertices. Repaint
        # only its original longitudinal control to follow the rising stack.
        # Keep the original paint layer and black volcanic facet material.
        assert obj.data.attributes.get('Seam 1') is not None
    elif label=='Ore' and idx==1:
        # The tiny orange fissure under Cindore's eyes crosses the original
        # chin ore. Restrict the existing flare paint to a narrow V, not
        # a large bright face-sized badge.
        x1,y1,z1=new.T
        mouth=.80+.18*np.abs(x1)/.72+.035*np.sin(9*x1)
        signed=np.minimum.reduce([.067-np.abs(z1-mouth),-y1-.50])
        for dst,v in zip(obj.data.attributes['Flare 1'].data,signed):dst.value=float(v)
    return result

receipts=[]
bpy.context.view_layer.update()
for obj in collection.all_objects:
    if obj.type=='MESH':receipts.append(sculpt(obj))
assert len(receipts)==28,len(receipts)
scene['northstar_cindore_peak_stack']='Tapered asymmetric triangular slag pile and compact coherent inset eyes; original sole contact and apex retained'
bpy.context.preferences.filepaths.save_version=0
bpy.ops.wm.save_as_mainfile(filepath=str(EXPECTED),compress=True)
print(json.dumps(receipts,indent=2))
