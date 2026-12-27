"""CPU source-mesh comparison (before and after); native live eyes excluded."""
import bpy,sys
from pathlib import Path
from mathutils import Vector
before,after,out=(Path(p).resolve() for p in sys.argv[sys.argv.index('--')+1:]);out.mkdir(parents=True,exist_ok=True)
pal=[(255,255,255),(140,189,198),(49,82,140),(0,0,0)]
def lin(c):return c/12.92 if c<=.04045 else ((c+.055)/1.055)**2.4
pal=[tuple(lin(v/255) for v in a) for a in pal]
def matte(c):
 m=bpy.data.materials.new('actual source pigment');m.use_nodes=True;b=m.node_tree.nodes.get('Principled BSDF');b.inputs['Base Color'].default_value=(*c,1);b.inputs['Roughness'].default_value=.64;return m
def look(o,p):o.rotation_euler=(Vector(p)-o.location).to_track_quat('-Z','Y').to_euler()
for label,filename in [('before',before),('after',after)]:
 bpy.ops.wm.open_mainfile(filepath=str(filename.resolve()));scene=bpy.context.scene
 for ob in list(scene.objects):
  if ob.type!='MESH' or ob.get('native_species')!='barbelisk':
   bpy.data.objects.remove(ob,do_unlink=True);continue
  me=ob.data;weights=[tuple(a.color[:3]) for a in me.color_attributes['NativePigmentWeights'].data];c=me.color_attributes.new(name='StudioNativePigment',type='FLOAT_COLOR',domain='POINT')
  for i,a in enumerate(weights):
   w=list(a)+[max(0,1-sum(a))];c.data[i].color=tuple(sum(w[k]*pal[k][j] for k in range(4))for j in range(3))+(1,)
  m=matte(pal[2]);n=m.node_tree.nodes.new('ShaderNodeVertexColor');n.layer_name=c.name;m.node_tree.links.new(n.outputs['Color'],m.node_tree.nodes.get('Principled BSDF').inputs['Base Color']);me.materials.clear();me.materials.append(m)
 scene.render.engine='CYCLES';scene.cycles.device='CPU';scene.cycles.samples=16;scene.cycles.use_denoising=True;scene.render.threads_mode='FIXED';scene.render.threads=4;scene.view_settings.view_transform='Standard'
 scene.world.use_nodes=True;scene.world.node_tree.nodes['Background'].inputs[0].default_value=(.11,.13,.16,1);scene.world.node_tree.nodes['Background'].inputs[1].default_value=.65
 for at,power,size in [((2,-3,3),125,3),((-2,-1,2),70,2.5),((0,3,2.8),95,3)]:
  bpy.ops.object.light_add(type='AREA',location=at);o=bpy.context.object;o.data.energy=power;o.data.shape='DISK';o.data.size=size;look(o,(0,0,.45))
 bpy.ops.object.camera_add(location=(3,-3,1.5));cam=bpy.context.object;scene.camera=cam;cam.data.type='ORTHO';cam.data.ortho_scale=2.5
 scene.render.resolution_x=720;scene.render.resolution_y=450;scene.render.resolution_percentage=100
 for view,at in [('front-quarter',(3,-3.0,1.45)),('side',(4,0,1.05)),('rear-quarter',(3,3,1.45))]:
  cam.location=at;look(cam,(0,.12,.45));scene.render.filepath=str(out/(label+'-'+view+'.png'));bpy.ops.render.render(write_still=True)

