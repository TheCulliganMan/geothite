"""CPU Blender before/after actual Verdigrim source mesh. The simple face
block-ins are studio only; native renderer owns exact animated face."""
import bpy,sys,math
from pathlib import Path
from mathutils import Vector
before,after,out=map(Path,sys.argv[sys.argv.index('--')+1:]);out.mkdir(parents=True,exist_ok=True)
def lin(c):return c/12.92 if c<=.04045 else ((c+.055)/1.055)**2.4
palette=[(255,255,255),(206,115,57),(41,107,74),(0,0,0)]
palette=[tuple(lin(x/255.)for x in p)for p in palette]
def matte(name,c):
 m=bpy.data.materials.new(name);m.use_nodes=True;b=m.node_tree.nodes.get('Principled BSDF');b.inputs['Base Color'].default_value=(*c,1);b.inputs['Roughness'].default_value=.64;return m
def ellipsoid(name,at,size,c):
 x,y,z=at;bpy.ops.mesh.primitive_uv_sphere_add(segments=24,ring_count=16,location=(x/100,-z/100,y/100));o=bpy.context.object;o.name=name;o.scale=(size[0]/100,size[2]/100,size[1]/100);o.data.materials.append(matte(name,c))
 for p in o.data.polygons:p.use_smooth=True
for label,file,face in [('before',before,[67,68,72,56,85,13,74,68,51,48,84,44,77]),('after',after,[94,72,74,84,97,18,100,73,78,77,94,73,85])]:
 bpy.ops.wm.open_mainfile(filepath=str(file.resolve()));scene=bpy.context.scene
 for ob in list(scene.objects):
  if ob.type!='MESH' or 'native_part' not in ob:continue
  me=ob.data;weights=[tuple(a.color[:3]) for a in me.color_attributes['NativePigmentWeights'].data];c=me.color_attributes.new(name='ActualStudioPigment',type='FLOAT_COLOR',domain='POINT')
  for j,a in enumerate(weights):
   w=list(a);w.append(max(0,1-sum(w)));norm=max(sum(w),1);c.data[j].color=tuple(sum(w[k]*palette[k][i]/norm for k in range(4))for i in range(3))+(1,)
  m=matte('source approved pigment',palette[2]);ns=m.node_tree.nodes;v=ns.new('ShaderNodeVertexColor');v.layer_name=c.name;m.node_tree.links.new(v.outputs['Color'],ns.get('Principled BSDF').inputs['Base Color']);me.materials.clear();me.materials.append(m)
 # Readable face proxies at the exact original/new native attachment
 # coordinates, no proxy geometry is included in the exported asset.
 y,z0,z,ny,nz,x,by,bz,jy,my,mz,ly,lz=face
 for k in [-1,1]:
  ellipsoid('Studio white eye proxy',(k*x,y,z0),(6,4,3),palette[0]);ellipsoid('Studio pupil proxy',(k*x,y,z+2),(1.55,2.8,1),palette[3]);ellipsoid('Studio brow proxy',(k*x,by,bz),(9,3,4),palette[1]);bpy.context.object.rotation_euler.y=k*math.radians(23)
 ellipsoid('Studio nose proxy',(0,ny,nz),(8,5.6,5.6),palette[3])
 if label=='before':ellipsoid('Studio lower jaw proxy',(0,ly,lz),(13,5,10),palette[2]);ellipsoid('Studio mouth proxy',(0,my,mz),(12,3,4),palette[3])
 bpy.ops.mesh.primitive_plane_add(size=20,location=(0,0,-.003));floor=bpy.context.object;floor.data.materials.append(matte('floor',(.075,.095,.112)))
 scene.render.engine='CYCLES';scene.cycles.device='CPU';scene.cycles.samples=18;scene.cycles.use_denoising=True;scene.render.threads_mode='FIXED';scene.render.threads=4;scene.view_settings.view_transform='Standard';scene.render.resolution_x=720;scene.render.resolution_y=600;scene.render.resolution_percentage=100
 scene.world.use_nodes=True;scene.world.node_tree.nodes['Background'].inputs[0].default_value=(.12,.14,.17,1);scene.world.node_tree.nodes['Background'].inputs[1].default_value=.6
 def look(o,pt):o.rotation_euler=(Vector(pt)-o.location).to_track_quat('-Z','Y').to_euler()
 for at,power,size in [((2,-3,3),110,3),((-2,-1,2),75,2.5),((0,3,2.8),115,3)]:
  bpy.ops.object.light_add(type='AREA',location=at);o=bpy.context.object;o.data.energy=power;o.data.shape='DISK';o.data.size=size;look(o,(0,0,.65))
 bpy.ops.object.camera_add(location=(2,-3,1.35));cam=bpy.context.object;scene.camera=cam;cam.data.type='ORTHO';cam.data.ortho_scale=2.40
 for view,at in [('front-quarter',(2.6,-3.5,1.75)),('side',(4,0,1.16)),('rear-quarter',(2.6,3.5,1.75))]:
  cam.location=at;look(cam,(0,0,.66));scene.render.filepath=str(out/(label+'-'+view+'.png'));bpy.ops.render.render(write_still=True)
