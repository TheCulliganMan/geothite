"""Sculpt the existing Furrowbank shell and digging blades in its editable studio source."""
from pathlib import Path
import json

import bpy
import numpy as np

EXPECTED=Path(__file__).resolve().parents[1]/'art/minnesota-studio/first-routes/Furrowbank.blend'
assert Path(bpy.data.filepath).resolve()==EXPECTED
scene=bpy.context.scene
assert not scene.get('northstar_furrowbank_layered_carapace'), 'Refuse repeated source deformation'
scene.frame_set(1)
collection=next(c for c in scene.collection.children if c.name.casefold()=='furrowbank')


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
    node=tree.nodes.get('Carapace pigment')
    if node: return
    node=tree.nodes.new('ShaderNodeVertexColor');node.name='Carapace pigment';node.label='Pigment on sculpted digging plates';node.layer_name='Pigment'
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



def shell(obj):
    base,center,half,q,keys=source(obj)
    x,y,z=q.T
    theta=np.arctan2(x,z)
    radius=np.hypot(x,z)
    # Four transverse overlapping courses plus a rounded rear buckler.
    # Only dorsal and flank surfaces are raised; the underside and front
    # attachment remain contiguous with the original stocky trunk.
    outer=smooth((z+.53)/.80)*smooth((radius-.15)/.52)
    s=y+.13*(1.-np.cos(theta))+.034*np.sin(3*theta)
    seam=np.array([-.65,-.30,.05,.40,.70])
    idx=np.clip(np.searchsorted(seam,s,side='right')-1,0,3)
    t=np.clip((s-seam[idx])/(seam[idx+1]-seam[idx]),0.,1.)
    valid=smooth((s+.72)/.09)*smooth((.77-s)/.08)
    # The ridge slopes under the following plate then terminates in a bevel.
    ridge=valid*smooth(t/.18)*(1.-.20*t)*smooth((1.-t)/.25)
    groove=np.exp(-(np.min(np.abs(s[:,None]-seam[None,:]),axis=1)/.035)**2)*outer
    # Three low angular planes across each course accent armor edge rather
    # than an artificial set of identical dark stripes.
    theta_sector=np.rint(theta/.69)*.69
    facet=np.cos(.345)/np.maximum(.65,np.cos(theta-theta_sector))
    gain=1.+outer*(.22*ridge+.07*valid*(facet-1.))-.065*groove
    new=base.copy();new[:,0]=(x*gain)*half[0]+center[0];new[:,2]=(z*gain)*half[2]+center[2]
    # The low front lip projects toward its neighbor's underlying seam.
    new[:,1]-=.065*outer*ridge*np.sin(np.pi*t)
    got=set_geometry(obj,base,new,keys,disable_subsurf=True)
    # Reproduce packed ochre plate faces and dark umber edges, now aligned
    # to the raised geometry. Preserve the original contrast on belly.
    original=np.array([tuple(c.color)[:3]for c in obj.data.color_attributes['Pigment'].data])
    face=rgb('92643c')+(rgb('e3b969')-rgb('92643c'))*(.42+.47*np.clip(z,0.,1.))[:,None]
    blend=smooth((outer-.12)/.55)*valid
    color=original+(face-original)*blend[:,None]
    # Wider sculpted terminal lip is dark even at battle-camera size.
    lip=outer*np.maximum(groove,valid*smooth((t-.67)/.22))
    color=color+(rgb('402b22')-color)*(.93*lip)[:,None]
    set_color(obj,color)
    got.update(ridge_vertices=int((outer*ridge>.35).sum()), groove_vertices=int((groove>.45).sum()), maximum_gain=float(gain.max()))
    return got


def shoulder(obj):
    base,center,half,q,keys=source(obj)
    x,y,z=q.T
    side=np.sign(center[0]);side=1 if side==0 else side
    # Shoulder outer armor is a slightly squared spatulate slab, not fur.
    outer=smooth((side*x+.25)/.95)*smooth((z+.70)/.75)
    theta=np.arctan2(y,z)
    facet=np.cos(.44)/np.maximum(.75,np.cos(theta-np.rint(theta/.88)*.88))
    gain=1.+outer*(.16+.35*(facet-1.))
    new=base.copy();new[:,0]=center[0]+x*half[0]*gain
    new[:,2]=center[2]+z*half[2]*(1.+.05*outer)
    res=set_geometry(obj,base,new,keys,disable_subsurf=False)
    color=rgb('826044')+(rgb('d9ab63')-rgb('826044'))*(.32+.58*np.clip(z,0.,1.))[:,None]
    color=color+(rgb('573623')-color)*(.44*np.exp(-((y+.12)/.10)**2)*outer)[:,None]
    set_color(obj,color);return res


def spade(obj):
    base,center,half,q,keys=source(obj)
    # The lower long curved digging spade has a narrow blade and sharpened
    # tip. Do not move the socket, ground extremum, or any actual motion key.
    x,y,z=q.T
    t=smooth((.66-z)/1.40)
    # Compute the curved centerline per altitude. Narrow its width rather
    # than dragging the curved blade bodily toward the bounding-box center.
    d=np.abs(z[:,None]-z[None,:]);w=np.exp(-(d/.12)**2)
    spine=(w@base[:,0])/w.sum(axis=1)
    new=base.copy();new[:,0]=spine+(base[:,0]-spine)*(1.-.34*t)
    new[:,1]-=.12*t*smooth((z+1.)/.34)
    result=set_geometry(obj,base,new,keys,disable_subsurf=False)
    return result


receipts=[];counts={}
for obj in collection.all_objects:
    if obj.type!='MESH':continue
    label=obj.name.split('.')[0]
    if label=='Coffer':entry=shell(obj)
    elif label=='Forearm':entry=shoulder(obj)
    elif label=='Ivory spade':entry=spade(obj)
    else:continue
    counts[label]=counts.get(label,0)+1;receipts.append(entry)
assert counts=={'Coffer':1,'Forearm':2,'Ivory spade':6},counts
scene['northstar_furrowbank_layered_carapace']='Four sculpted overlap courses, digging shoulder plates and tapered ivory blades; original socket and sole motion retained'
bpy.context.preferences.filepaths.save_version=0
bpy.ops.wm.save_as_mainfile(filepath=str(EXPECTED),compress=True)
print(json.dumps({'counts':counts,'geometry':receipts},indent=2))
