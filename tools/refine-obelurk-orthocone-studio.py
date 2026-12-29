"""Refine the existing Obelurk lathe and two grasping fins in its editable source."""
from pathlib import Path
import json

import bpy
import numpy as np

EXPECTED=Path(__file__).resolve().parents[1]/'art/minnesota-studio/fossils/Obelurk.blend'
assert Path(bpy.data.filepath).resolve()==EXPECTED
scene=bpy.context.scene
assert not scene.get('northstar_obelurk_stone_cone'), 'Refuse repeated source deformation'
scene.frame_set(1)
collection=next(c for c in scene.collection.children if c.name.casefold()=='obelurk')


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




def chamber(obj):
    base,center,half,q,keys=source(obj)
    x,y,z=base.T;r=np.hypot(x,y);theta=np.arctan2(y,x)
    # The chamber is an existing closed lathe. Preserve relative radial
    # coordinates within each actual station, including both buried caps.
    # Pull its outside to the same single taper shared by all three
    # original chambers. No discrete bulb silhouettes remain.
    station=np.round(z,4)
    envelope=np.array([r[abs(z-v)<.012].max() for v in station])
    t=(z-z.min())/(z.max()-z.min())
    idx=int(obj.name.split(".")[1]) if "." in obj.name else 0
    # Each later chamber overlaps the earlier one with a slight true radial
    # offset, preventing coplanar shell surfaces and flickering seams.
    taper=np.maximum(.015,1.19-.375*z+.055*idx)
    # Outer ledge is a narrow mineral fracture, not a thick purple flange.
    ledge=.045*np.exp(-((t-.12)/.07)**2)
    facet=np.cos(np.pi/9)/np.maximum(.85,np.cos(theta-np.rint(theta/(2*np.pi/9))*(2*np.pi/9)))
    # Retire the lower chamber surface into its successor once the
    # upper closed basal cap has widened. This prevents mutual surface
    # crossings in the overlapping .36-unit sections.
    tuck=.20*smooth((z-([.80,1.71,9.][idx]))/.22)
    wanted=np.maximum(.012,taper+ledge-tuck)*facet
    # Cap poles remain poles (r=0); use original small terminal cone tip.
    gain=wanted/np.maximum(envelope,.015)
    tip=smooth((2.88-z)/.16);gain=1.+tip*(gain-1.)
    new=base.copy();new[:,:2]*=gain[:,None]
    result=set_geometry(obj,base,new,keys,disable_subsurf=False)
    # Narrow indigo seam underneath the proximal lip instead of painted
    # thick alternating black/white steps. Cool mineral highlight facets.
    face=rgb('a5b9cc')+(rgb('e2eef5')-rgb('a5b9cc'))*(.56+.30*np.cos(theta-.4))[:,None]
    root_seam=np.exp(-((t-.17)/.065)**2)
    face=face+(rgb('4a385d')-face)*(.94*root_seam)[:,None]
    set_color(obj,face)
    result.update(radial_gain_min=float(gain.min()),radial_gain_max=float(gain.max()))
    return result


def fin(obj):
    base,center,half,q,keys=source(obj);x,y,z=base.T
    t=np.abs(x)/np.max(np.abs(x))
    # Existing two paddle joints keep their entire proximal attachment.
    # Convert the swollen airy lobe to a sloping elongated flattened fin.
    d=np.abs(t[:,None]-t[None,:]);w=np.exp(-(d/.075)**2)
    cy=(w@y)/w.sum(1);cz=(w@z)/w.sum(1)
    distal=smooth((t-.12)/.78)
    new=base.copy();new[:,0]=x*(1.+.31*distal)
    new[:,1]=cy+(y-cy)*(1.+.15*distal)
    new[:,2]=cz+(z-cz)*(1.-.63*distal)-.27*distal
    result=set_geometry(obj,base,new,keys,disable_subsurf=False)
    # Purple edge and underside on pale flattened paddle, as in 2D.
    top=smooth((z-cz+.035)/.15)
    color=rgb('594477')+(rgb('cdddec')-rgb('594477'))*top[:,None]
    set_color(obj,color)
    return result


def lower_curl(obj):
    base,center,half,q,keys=source(obj);x,y,z=base.T
    outer=smooth((-y-.76)/.76);floor=smooth(z/.25)
    # Keep source sole/ground contacts exactly, but remove the excessive
    # upright tip flare: the grasping fins should dominate the silhouette.
    new=base.copy();new[:,0]=x*(1.-.17*outer);new[:,2]=z*(1.-.20*outer*floor)
    return set_geometry(obj,base,new,keys,disable_subsurf=False)


receipts=[];counts={}
for obj in collection.all_objects:
    if obj.type!='MESH':continue
    label=obj.name.split('.')[0]
    if label=='Chamber':entry=chamber(obj)
    elif label=='Fin':entry=fin(obj)
    elif label=='Tentacle':entry=lower_curl(obj)
    else:continue
    counts[label]=counts.get(label,0)+1;receipts.append(entry)
assert counts=={'Chamber':3,'Tentacle':6,'Fin':2},counts
scene['northstar_obelurk_stone_cone']='Original three chamber lathe sections follow one coherent narrow mineral cone, two long flattened purple-edged grasping fins, original six curl joints and floor'
bpy.context.preferences.filepaths.save_version=0
bpy.ops.wm.save_as_mainfile(filepath=str(EXPECTED),compress=True)
print(json.dumps({'counts':counts,'geometry':receipts},indent=2))
