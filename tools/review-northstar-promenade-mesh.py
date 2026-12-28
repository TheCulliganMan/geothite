"""Compile the exact before/current native promenade mesh routines into a
standalone receipt with a trivial mesh sink. No Cargo, renderer, or gameplay.
The generated image uses native geometry and vertex pigments only; live
wood-grain BRDF is intentionally not simulated."""
import pathlib,subprocess,re,json,sys
from PIL import Image,ImageDraw
out=pathlib.Path(sys.argv[1]);out.mkdir(parents=True,exist_ok=True);p='crates/crystal-voxel-view/src/mesh/minnesota_route_art.rs';old=subprocess.check_output(['git','show','0b848ed7:'+p],text=True);new=pathlib.Path(p).read_text()
get=lambda s:s[s.index('fn park_board('):s.index('\nfn ellipsoid(',s.index('fn park_board('))]
hdr='''mod scenery_finish {pub const TOWN_TIMBER_BASE:f32=1184.;}
#[derive(Clone,Copy)]struct IVec2{x:i32,y:i32}
#[derive(Default)]struct SurfaceMeshData {positions:Vec<[f32;3]>,uvs:Vec<[f32;2]>,colors:Vec<[f32;4]>}
fn tint(c:[f32;4],n:f32)->[f32;4]{[c[0]*n,c[1]*n,c[2]*n,c[3]]}
fn flat(m:&mut SurfaceMeshData,b:[f32;4],y:f32,c:[f32;4]) {let[w,e,n,s]=b; m.positions.extend([[w,y,n],[w,y,s],[e,y,s],[e,y,n]]);m.uvs.extend([[0.;2];4]);m.colors.extend([c;4]);}
'''
for name,src in [('before',old),('current',new)]:
 main='''fn main(){ for snow in [false,true] {let mut m=SurfaceMeshData::default();for y in 36..40 {for x in 48..68 {park_board(&mut m,[(x-48)as f32,(x-47)as f32,(y-36)as f32,(y-35)as f32],IVec2{x,y},snow);}}
 let mut area=0.;let mut tagged=0;for j in (0..m.positions.len()).step_by(4) {let a=m.positions[j];let b=m.positions[j+2]; assert!(m.positions[j..j+4].iter().all(|v|v[1]==0. && (0. ..=20.).contains(&v[0]) && (0. ..=4.).contains(&v[2]))); area+=(b[0]-a[0])*(b[2]-a[2]);if m.uvs[j]!=[0.;2]{tagged+=1;assert!(m.uvs[j..j+4].iter().all(|v|(0. ..16.).contains(&v[0])&&(1184. ..1200.).contains(&v[1])));} let c=m.colors[j];print!("{} {} {} {} {} {} {} {}\\n",snow,a[0],b[0],a[2],b[2],c[0],c[1],c[2]);}
 eprintln!("snow={snow} quads={} area={area} timber-tagged={tagged}",m.positions.len()/4);assert!((area-80.).abs()<0.01);}}
'''
 (out/f'{name}.rs').write_text(hdr+get(src)+main);subprocess.run(['rustc','--edition','2024',str(out/f'{name}.rs'),'-o',str(out/f'{name}.exe')],check=True)
 result=subprocess.run([str((out/f'{name}.exe').resolve())],capture_output=True,text=True,check=True);print(name,result.stderr.strip());(out/f'{name}-actual-geometry.txt').write_text(result.stdout)
 # exact geometry projected from top and slightly raised perspective;
 # keep source colors visible in sRGB, no fake texture.
 imgs=[]
 for snow in [False,True]:
  im=Image.new('RGB',(820,160),'#253644');d=ImageDraw.Draw(im)
  def pr(x,z):return (15+x*38+z*3,10+z*32)
  for line in result.stdout.splitlines():
   sn,w,e,n,s,r,g,b=line.split();
   if (sn=='true')!=snow:continue
   w,e,n,s,r,g,b=map(float,(w,e,n,s,r,g,b));pig=tuple(round(min(1,c)**(1/2.2)*255)for c in (r,g,b));d.polygon([pr(w,n),pr(e,n),pr(e,s),pr(w,s)],fill=pig)
  imgs.append(im)
 if name=='before':a=imgs
 else:b=imgs
sheet=Image.new('RGB',(860,700),'#142432');d=ImageDraw.Draw(sheet)
for i,(name,img) in enumerate([('Native source BEFORE summer',a[0]),('Actual source CURRENT summer (live wood material not simulated)',b[0]),('Native source BEFORE snow',a[1]),('Actual source CURRENT snow (live wood material not simulated)',b[1])]):
 y=175*i;d.text((10,y+6),name,fill='white');sheet.paste(img,(15,y+19))
sheet.save(out/'promenade-source-geometry.png')
