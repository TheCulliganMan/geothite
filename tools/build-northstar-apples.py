"""Original Minnesota crisp apple and fermented sour cider creature, authentic lobed pomes and veined leaf arms."""
import bpy,bmesh,json,math,sys
from pathlib import Path
PI=math.pi
out=Path(sys.argv[sys.argv.index('--')+1]);out.mkdir(parents=True,exist_ok=True)
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
scene=bpy.context.scene;coll=bpy.data.collections.new('Northstar · original Minnesota apple family');scene.collection.children.link(coll)
parts=[]
def xyz(p): x,y,z=p;return(x/100,-z/100,y/100)
def native(p):return[round(p.x*100,5),round(p.z*100,5),round(-p.y*100,5)]
def pigment(w,l,d):
 w=max(0,w);l=max(0,l);d=max(0,d);s=max(1,w+l+d);return(w/s,l/s,d/s,1)
def mesh_part(species,name,joint,rows,sides,sampler,level=1):
 verts=[];colors=[];faces=[]
 for j in range(rows+1):
  for i in range(1 if j in (0,rows) else sides):
   p,c=sampler(j/rows,2*PI*i/sides);verts.append(xyz(p));colors.append(c)
 def ring(j,i):return 1+(j-1)*sides+i%sides
 for i in range(sides):
  faces.append((0,ring(1,i),ring(1,i+1)))
  for j in range(1,rows-1):faces.append((ring(j,i),ring(j+1,i),ring(j+1,i+1),ring(j,i+1)))
  faces.append((ring(rows-1,i),len(verts)-1,ring(rows-1,i+1)))
 label=f'{species} / {name} / {joint}'
 me=bpy.data.meshes.new(label);me.from_pydata(verts,[],faces);me.update()
 bm=bmesh.new();bm.from_mesh(me);bmesh.ops.recalc_face_normals(bm,faces=list(bm.faces));bm.to_mesh(me);bm.free()
 attr=me.color_attributes.new(name='NativePigmentWeights',type='FLOAT_COLOR',domain='POINT')
 for i,c in enumerate(colors):attr.data[i].color=c
 for poly in me.polygons:poly.use_smooth=True
 ob=bpy.data.objects.new(label,me);coll.objects.link(ob);ob['native_joint']=joint;ob['native_part']=name;ob['native_species']=species
 mod=ob.modifiers.new('Sculpt surface','SUBSURF');mod.levels=level;mod.render_levels=level
 bpy.context.view_layer.update();graph=bpy.context.evaluated_depsgraph_get()
 ev=ob.evaluated_get(graph);m=ev.to_mesh(preserve_all_data_layers=True,depsgraph=graph);m.calc_loop_triangles();attr=m.color_attributes['NativePigmentWeights']
 parts.append(dict(species=species,name=name,joint=joint,positions=[native(v.co)for v in m.vertices],
   normals=[[round(v.normal.x,6),round(v.normal.z,6),round(-v.normal.y,6)]for v in m.vertices],
   pigments=[[round(max(0,min(1,attr.data[i].color[k])),6)for k in range(3)]for i in range(len(m.vertices))],
   indices=[i for tri in m.loop_triangles for i in tri.vertices]))
 ev.to_mesh_clear()
 # Conserve coverage separately from actual palette; studio material color
 # is for editing only, runtime recolors all vertex pigments.
 # Studio-only materials use exact selected native RGB555 pigments.
 words={'crispip':(10813,7754),'cidermaw':(15770,16586)}
 def rgb(w):return tuple(((w>>i)&31)/31 for i in (0,5,10))
 light,dark=map(rgb,words[species]);mat=bpy.data.materials.new(label);mat.diffuse_color=(*light,1);mat.use_nodes=True
 nodes=mat.node_tree.nodes;links=mat.node_tree.links;attr=nodes.new('ShaderNodeVertexColor');attr.layer_name='NativePigmentWeights';sep=nodes.new('ShaderNodeSeparateColor');links.new(attr.outputs['Color'],sep.inputs[0])
 channels=[]
 for j,c in enumerate(((1,1,1),light,dark)):
  scale=nodes.new('ShaderNodeVectorMath');scale.operation='SCALE';scale.inputs[0].default_value=c;links.new(sep.outputs[j],scale.inputs['Scale']);channels.append(scale.outputs['Vector'])
 add=nodes.new('ShaderNodeVectorMath');add.operation='ADD';links.new(channels[0],add.inputs[0]);links.new(channels[1],add.inputs[1])
 add2=nodes.new('ShaderNodeVectorMath');add2.operation='ADD';links.new(add.outputs['Vector'],add2.inputs[0]);links.new(channels[2],add2.inputs[1]);links.new(add2.outputs['Vector'],nodes.get('Principled BSDF').inputs['Base Color']);nodes.get('Principled BSDF').inputs['Roughness'].default_value=.65;me.materials.append(mat)

from mathutils import Vector
def clamp(v):return max(0.,min(1.,v))
def wave(t):return max(0.,math.sin(PI*t))
def smoothstep(v):v=clamp(v);return v*v*(3-2*v)
def curve(species,name,joint,rows,sides,control,width,depth,colour):
 # Piecewise smooth Catmull-Rom path and parallel transported transverse frame.
 control=[Vector(p) for p in control]
 def center(t):
  x=clamp(t)*(len(control)-1);i=min(len(control)-2,int(x));u=x-i
  a,b,c,d=control[max(i-1,0)],control[i],control[i+1],control[min(i+2,len(control)-1)]
  return .5*((2*b)+(-a+c)*u+(2*a-5*b+4*c-d)*u*u+(-a+3*b-3*c+d)*u*u*u)
 frames=[];prev=None
 for j in range(rows+1):
  t=j/rows;p=center(t);tangent=(center(min(1,t+.002))-center(max(0,t-.002))).normalized()
  if prev is None:
   lateral=tangent.cross(Vector((0,0,1))).normalized()
   if lateral.length<.5:lateral=tangent.cross(Vector((1,0,0))).normalized()
  else:
   lateral=prev.rotation_difference(tangent)@lateral
   lateral=(lateral-tangent*lateral.dot(tangent)).normalized()
  normal=lateral.cross(tangent).normalized();frames.append((p,lateral.copy(),normal));prev=tangent
 def sample(t,a):
  p,lateral,normal=frames[round(t*rows)];u=math.cos(a);f=math.sin(a);r=wave(t)**.48
  r*=1+.025*(.5+.5*math.cos(8*a+13*t))**3
  return tuple(p+r*(width(t)*u*lateral+depth(t)*f*normal)),colour(t,u,f)
 mesh_part(species,name,joint,rows,sides,sample,0)


for sour,species in enumerate(('crispip','cidermaw')):
    # Actual five-lobed pome. The stem basin sinks into the crown,
    # underside has a calyx recess and shoulder cheeks inflate on mature
    # Cidermaw; microgeometry follows real lenticels and softened fruit.
    def pome(t,a):
        u,f=math.cos(a),math.sin(a);r=wave(t)**.54
        lobes=math.cos(5*a+.37)
        pits=(.5+.5*math.cos(19*a+8*t))**8*(.5+.5*math.cos(46*t-2*a))**8
        dents=(.4 if not sour else 1.1)*(.5+.5*math.cos(9*a+12*t))**7
        rr=r*(34+5*t+1.9*lobes-dents-.5*pits)
        x=rr*u*(1+.08*sour*smoothstep((.56-t)*3))
        yy=15+61*t+5*r*lobes*smoothstep((t-.74)*4)-4*r*lobes*smoothstep((.22-t)*4)-11*smoothstep((t-.82)*5.56)+3*smoothstep((.16-t)*6.25)
        z=rr*.89*f
        # Face stays slightly flattened at original native eye/jaw planes;
        # all fruit highlights and freckles are intrinsic vertex pigment.
        glint=math.exp(-((t-.74)/.17)**2-((a-.63)/.37)**2)
        blush=.12*smoothstep((-f-.1)*2.5)+.20*pits+.17*sour
        if sour:
            ferment=(.5+.5*math.cos(8*a+10*t))**7*(.5+.5*math.cos(15*t-a))**7
            blush=clamp(blush+.42*ferment)
        white=.70*glint+.07*pits
        return (x,yy,z),pigment(white,.96*(1-blush)*(1-white),.92*blush)
    mesh_part(species,'five-lobed dimpled ripe pome','head',48,52,pome,0)
    # Calyx under the apple as five tiny curled integrated sepal blades.
    for j in range(5):
        a=j*2*PI/5
        ctrl=[(0,19,0),(5*math.cos(a),14,5*math.sin(a)),(10*math.cos(a),17,10*math.sin(a))]
        curve(species,'curled basal calyx sepal','head',17,15,ctrl,lambda t:3.5-1.9*t,lambda t:2.0-.9*t,lambda t,u,f:pigment(.035,.22,.93))
    # Real branching woody petiole and two broad leaf blades sit attached
    # inside stem basin; sour mature leaf tips roll into a curling crest.
    stemcolor=lambda t,u,f:pigment(.04,.14,.95)
    curve(species,'curved woody apple stem petiole','crest',30,23,[(0,65,0),(-3,78,-2),(-8,94,-4)],lambda t:5.5-3*t,lambda t:5.0-2.8*t,stemcolor)
    curve(species,'independent leaf petiole','crest_right',24,20,[(0,63,0),(-3,75,0),(-3,84,0)],lambda t:4.2-2*t,lambda t:3.6-1.8*t,stemcolor)
    def leafmesh(owner,ctrl,width):
        pts=[Vector(p) for p in ctrl]
        def center(t):
            x=clamp(t)*(len(pts)-1);i=min(len(pts)-2,int(x));u=x-i
            a,b,c,d=pts[max(i-1,0)],pts[i],pts[i+1],pts[min(i+2,len(pts)-1)]
            return .5*(2*b+(-a+c)*u+(2*a-5*b+4*c-d)*u*u+(-a+3*b-3*c+d)*u*u*u)
        rows=30;frames=[];prev=None
        for j in range(rows+1):
            t=j/rows;p=center(t);tan=(center(min(1,t+.002))-center(max(0,t-.002))).normalized()
            if prev is None:
                side=tan.cross(Vector((0,0,1))).normalized()
                if side.length<.5:side=tan.cross(Vector((1,0,0))).normalized()
            else:
                side=prev.rotation_difference(tan)@side
                side=(side-tan*side.dot(tan)).normalized()
            frames.append((p,side.copy(),side.cross(tan).normalized()));prev=tan
        def sample(t,a):
            u,f=math.cos(a),math.sin(a);r=wave(t)**.62*(1.1-.32*t)
            p,side,norm=frames[round(t*rows)]
            vein=math.exp(-(u/.10)**2)
            branch=(.5+.5*math.cos((t-.14*abs(u))*48))**12*smoothstep((abs(u)-.10)*5)
            serration=1+.07*math.cos(13*PI*t)
            p=p+side*(r*width*u*serration)+norm*(r*f*(2.8+.8*vein+.3*branch)+r*width*.24*u*u)
            lighter=.35*vein+.12*branch+.1*smoothstep(f)
            return tuple(p),pigment(.08*vein,.33*lighter,.95*(1-lighter*.58))
        mesh_part(species,'veined curved apple leaf blade',owner,rows,24,sample,0)
    leafmesh('crest',[(0,66,-1),(-9,72,-5),(-19,78,-12),( -24,77,-16)],7.5)
    leafmesh('crest_right',[(-3,77,0),(8,87,0),(24,96 if not sour else 93,3),(32,96 if not sour else 87,3)],10.5)
    for side in [-1,1]:
        foot='foot_left' if side<0 else 'foot_right';arm='left' if side<0 else 'right'
        curve(species,'rooted apple sprout leg',foot,24,22,[(side*12,23,1),(side*16,15,5),(side*20,7,9)],lambda t:8-2.5*t,lambda t:6.7-1.7*t,stemcolor)
        def pad(t,a):
            u,f=math.cos(a),math.sin(a);r=wave(t)**.45
            return (side*21+11*r*u+side*t*2,1+15*t,9+16*r*f),pigment(.03,.13,.92)
        mesh_part(species,'broad rooted outer apple foot',foot,25,24,pad,0)
        if sour:
            # The mature sprite carries curling dark outer leaf blades
            # beyond the rosy pressure cheeks. Bring the real articulated
            # blades forward and upward around the cheeks, not miniature
            # wedges lost behind the pome.
            leafmesh(arm,[(side*14,42,2),(side*29,27,11),(side*43,19,24),(side*53,29,27)],9.4)
        else:
            leafmesh(arm,[(side*14,42,2),(side*26,36,5),(side*41,26,8),(side*53,21,10)],11.5)
        if sour:
            # Two inflated fermented cheeks with scattered small true
            # pressure-bubble relief and darker purple fissures. Each
            # remains on original animated arm, matching native recipe.
            def cheek(t,a):
                u,f=math.cos(a),math.sin(a);r=wave(t)**.50
                # Distinct raised fermentation cells on the cheek itself.
                # The approved sprite has warm pink pressure cheeks with
                # visible white bubble rims, not two smooth purple fists.
                # Each cell is a broad continuous bump in the closed mesh.
                sites=[(.31,.90,.23,.115),(.54,1.70,.28,.135),
                       (.73,1.02,.20,.105),(.43,2.48,.19,.10),
                       (.64,3.03,.23,.10),(.47,4.72,.20,.105)]
                if side<0: sites=[(v,PI-ang,aw,tw) for v,ang,aw,tw in sites]
                bubbles=0.;rim=0.;shine=0.
                for v,ang,aw,tw in sites:
                    delta=math.atan2(math.sin(a-ang),math.cos(a-ang))
                    d=math.sqrt((delta/aw)**2+((t-v)/tw)**2)
                    bubbles=max(bubbles,math.exp(-1.6*d*d))
                    rim=max(rim,math.exp(-((d-.70)/.24)**2))
                    # White glint follows the top/inner edge of each
                    # actual raised cell, rather than a random dot texture.
                    shine=max(shine,math.exp(-((delta+.20*aw)/(.44*aw))**2-((t-v-.37*tw)/(.37*tw))**2))
                crease=(.5+.5*math.cos(5*a-3*t))**8
                x=side*34+r*(16+2.5*bubbles-1.0*crease)*u
                yy=20+39*t
                z=17+r*(16+3.0*bubbles-1.4*crease)*f
                shade=clamp(.42-.24*smoothstep((f+.2)*1.1)+.20*crease+.12*rim)
                white=clamp(.52*rim+.79*shine)
                return (x,yy,z),pigment(white,.97*(1-shade)*(1-white),.95*shade*(1-white))
            mesh_part(species,'inflated fermentation pressure cheek',arm,35,36,cheek,0)
            # Two small gas bubbles emerge as an actual attached curled
            # sprig on each cheek (no floating ungrounded mesh islands).
            for i in range(2):
                ctrl=[(side*(40+i*4),45+i*4,17),(side*(46+i*4),50+i*5,18),(side*(48+i*4),55+i*6,16)]
                curve(species,'small connected fermentation foam curl',arm,20,18,ctrl,lambda t:2.8+1.1*math.sin(PI*t),lambda t:2.5+1.0*math.sin(PI*t),lambda t,u,f:pigment(.32+.52*smoothstep((t-.35)*2.2),.26*(1-smoothstep((t-.35)*2.2)),.58*(1-smoothstep((t-.35)*2.2))))
scene['source']='Original Minnesota MN_053/054 crisp pome and fermentation cheeks: real five-lobed apple shoulder, native peel lenticels, carved stem dimple, leaf veins and attached sour foam; dynamic native face and joint owners preserved.'
(out/'apple-family.json').write_text(json.dumps(dict(schema=1,parts=parts),separators=(',',':'))+'\n',encoding='utf8')
bpy.ops.wm.save_as_mainfile(filepath=str((out/'apple-family.blend').resolve()),compress=True)
print('parts',len(parts),'vertices',sum(len(p['positions'])for p in parts),'triangles',sum(len(p['indices'])//3 for p in parts))
