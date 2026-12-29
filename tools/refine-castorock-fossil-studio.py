"""Sculpt the four existing Castorock fossil ribs and stone anatomy in its editable source.

Run in a disposable checkout of the original Castorock.blend, Blender CPU only:
  blender -b art/minnesota-studio/southern-rivers/Castorock.blend --factory-startup \
    --disable-autoexec -t 1 --python-exit-code 1 --python tools/refine-castorock-fossil-studio.py
Then export only Castorock with tools/build-northstar-figures.py.
"""
from pathlib import Path
import json

import bpy
import numpy as np

EXPECTED=Path(__file__).resolve().parents[1]/'art/minnesota-studio/southern-rivers/Castorock.blend'
assert Path(bpy.data.filepath).resolve()==EXPECTED
scene=bpy.context.scene
assert not scene.get('northstar_castorock_fossil_cleavage'), 'Refuse repeated source deformation'
scene.frame_set(1)
collection=next(c for c in scene.collection.children if c.name.casefold()=='castorock')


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
    node=tree.nodes.get('Fossil cleavage pigment')
    if node: return
    node=tree.nodes.new('ShaderNodeVertexColor');node.name='Fossil cleavage pigment';node.label='Pigment on the real fossil facets';node.layer_name='Pigment'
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


def rib(obj):
    base,center,half,q,keys=source(obj);idx=int(obj.name.split('.')[1]) if '.'in obj.name else 0
    theta=np.arctan2(q[:,0],q[:,2]);r=np.linalg.norm(q[:,[0,2]],axis=1);phi=np.abs(theta)
    # Four real interlocking rib courses follow the torso. A staggered
    # sequence of angular limestone plates follows each transverse arch.
    # The internal radius and low tip are kept on the existing Core.
    breaks=np.array([0.,.70+.07*((idx%2)*2-1),1.39-.10*(idx%2),2.09+.08*(idx%2),2.85])
    sector=np.clip(np.searchsorted(breaks,phi,side='right')-1,0,len(breaks)-2)
    left,right=breaks[sector],breaks[sector+1];mid=(left+right)/2.
    polygon=np.cos((right-left)/2.)/np.maximum(.25,np.cos(phi-mid))
    outside=smooth((r-.72)/.26)*smooth((2.78-phi)/.34)
    # True stepped fractures cut across the raised rib surfaces. Each
    # narrow notch is a shallow closed-surface depression, not a new gap.
    d=np.min(np.abs(phi[:,None]-breaks[1:-1]),axis=1)
    fault=np.exp(-((d/.080)**2))*outside
    # The central slab stands just proud of its two beveled course margins.
    # Recess only those outer margins; buried inner ribs keep full breadth.
    margin=smooth((np.abs(q[:,1])-.46)/.54)
    gain=1.+outside*(polygon-1.+.045+.11*(1.-margin))-.077*fault
    shaped=q.copy();shaped[:,0]*=gain;shaped[:,2]*=gain
    shaped[:,1]*=1.-.18*outside
    # Stagger each stone course rather than leaving identical painted bands.
    shaped[:,1]+=.105*outside*np.sin(theta*2.25+idx*.82)
    new=center+shaped*half
    result=set_geometry(obj,base,new,keys)
    # Darken only actual cut grooves and the rear bevel, not half the arch.
    edge=obj.data.attributes['Edge 1']
    for a,v in zip(edge.data,q[:,1]-.39):a.value=float(v)
    light=np.clip(.42+.38*np.cos(mid)+.15*((sector+idx)%2),0.,1.)
    dark,bright=rgb('766047'),rgb('ddc5a3')
    color=dark+(bright-dark)*light[:,None]
    dark_cut=np.maximum(.83*fault,.78*margin*outside)
    color=color*(1.-dark_cut[:,None])+rgb('493c30')*dark_cut[:,None]
    set_color(obj,color)
    result.update(outer_surface_fraction=float((outside>.5).mean()),fault_vertices=int((fault>.3).sum()),max_radial_gain=float(gain.max()))
    return result


def block(obj,amount,face=False,foot=False):
    base,center,half,q,keys=source(obj)
    # Irregular, broad-cut mineral surfaces with beveled edges. The original
    # shape-key displacement, sole and face sockets stay on their own rig.
    idx=int(obj.name.split('.')[1]) if '.'in obj.name else 0
    seed=sum(ord(c) for c in obj.name.split('.')[0])+idx%2
    rng=np.random.default_rng(seed);planes=[];support=[]
    for axis in range(3):
        for sign in (-1,1):
            v=rng.uniform(-.11,.11,3);v[axis]=sign;planes.append(v);support.append(1.)
    for a,b in [(0,1),(0,2),(1,2)]:
        for sa in (-1,1):
            for sb in (-1,1):
                v=np.zeros(3);v[a]=sa;v[b]=sb;planes.append(v);support.append(rng.uniform(1.48,1.69))
    for a in (-1,1):
        for b in (-1,1):
            for c in (-1,1):planes.append([a,b,c]);support.append(rng.uniform(1.98,2.16))
    planes=np.array(planes);support=np.array(support);dot=q@(planes/support[:,None]).T
    target=q/np.maximum(dot.max(axis=1),.0001)[:,None]
    # Preserve exact local extremal bounds, so plates stay seated in the
    # original shoulder and upper shell instead of becoming detached props.
    b0,b1=target.min(0),target.max(0);target=-1.+2.*(target-b0)/(b1-b0)
    mix=np.full(len(q),amount)
    if face:
        # Crown's front contains eye rims and bite sockets: preserve the
        # engraved expression untouched while cleaving the rear crown.
        mix*=smooth((q[:,1]+.24)/.72)
    if foot:
        mix*=smooth((q[:,2]+1.)/.65)
    new=base+mix[:,None]*(center+half*target-base)
    result=set_geometry(obj,base,new,keys,disable_subsurf=not face)
    facing=planes/np.linalg.norm(planes,axis=1,keepdims=True)
    light=np.clip(.48+.35*facing[:,2]-.08*facing[:,1]+.05*facing[:,0],0.,1.)
    shades=rgb('685440')+(rgb('d0bba1')-rgb('685440'))*light[:,None]
    peak=dot.max(axis=1,keepdims=True);w=np.exp(np.clip((dot-peak)/.05,-30.,0.));color=(w@shades)/w.sum(axis=1,keepdims=True)
    if face:
        original=np.array([tuple(c.color)[:3]for c in obj.data.color_attributes['Pigment'].data]);color=original+(color-original)*mix[:,None]
    set_color(obj,color)
    return result


def slate(obj):
    base,center,half,q,keys=source(obj)
    u=(q[:,1]+1.)/2.;dorsal=smooth((q[:,2]+.10)/.65);active=smooth((u-.10)/.18)
    # Actual solid slate tail: three skewed bedding planes cut across the
    # broad paddle. Root stays untouched and all motion remains with Tail.
    breaks=np.array([.30,.55,.78]);faults=np.abs(u[:,None]-breaks[None,:]-.035*q[:,0,None]*np.array([1,-1,1])[None,:]);fault=np.exp(-((faults.min(axis=1)/.024)**2))*dorsal*active
    new=base.copy();new[:,2]-=.075*fault
    new[:,0]*=1.-.055*active*np.abs(np.sin(np.pi*4*u))
    result=set_geometry(obj,base,new,keys,disable_subsurf=False)
    rock=rgb('826b53')+(rgb('bda78a')-rgb('826b53'))*dorsal[:,None]
    color=rock*(1.-.78*fault[:,None])+rgb('463b30')*.78*fault[:,None]
    set_color(obj,color);return result


def ivory(obj):
    base,center,half,q,keys=source(obj);r=np.linalg.norm(q[:,:2],axis=1)
    axis=np.max(np.abs(q[:,:2]),axis=1)/np.maximum(r,.00001)
    square=1./np.maximum(axis,.5)
    # Distal petrified incisors retain the rooted original pivots and bite
    # animation. Short broad chisel corners replace a uniformly round tusk.
    tip=smooth((.25-q[:,2])/.88)
    new=base.copy();new[:,:2]=center[:2]+(base[:,:2]-center[:2])*(1.+.16*tip[:,None]*(square[:,None]-1.))
    new[:,2]+=.035*tip*np.abs(q[:,0])**2
    return set_geometry(obj,base,new,keys)


receipts=[];counts={}
for obj in collection.all_objects:
    if obj.type!='MESH':continue
    label=obj.name.split('.')[0]
    if label=='Rib':entry=rib(obj)
    elif label=='Core':entry=block(obj,.34)
    elif label in ('Boulder','Plate'):entry=block(obj,.84)
    elif label=='Crown':entry=block(obj,.67,face=True)
    elif label in ('Pad','Toe'):entry=block(obj,.43,foot=True)
    elif label=='Slate':entry=slate(obj)
    elif label=='Ivory':entry=ivory(obj)
    else:continue
    counts[label]=counts.get(label,0)+1;receipts.append(entry)
assert counts=={'Core':1,'Rib':4,'Boulder':4,'Plate':2,'Pad':4,'Toe':12,'Slate':1,'Crown':1,'Ivory':2},counts
scene['northstar_castorock_fossil_cleavage']='Four original articulated rib courses, real fractured mineral planes and preserved source bite and sole motion'
bpy.context.preferences.filepaths.save_version=0
bpy.ops.wm.save_as_mainfile(filepath=str(EXPECTED),compress=True)
print(json.dumps({'counts':counts,'geometry':receipts},indent=2))
