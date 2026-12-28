#!/usr/bin/env python3
"""Source-authenticate the real State Fair grandstand against a verified external pack.
Compiles the exact production module against minimal geometry recording stubs; it
does not run Cargo or claim a native rendered receipt. Tests real atlas courses,
door, and parcel bounds, plus foreign/clipped/mutated-negative cases.
"""
import argparse, hashlib, importlib.util, json, pathlib, subprocess, tempfile
ROOT=pathlib.Path(__file__).resolve().parents[1]
spec=importlib.util.spec_from_file_location('reader',ROOT/'tools/check-park-scenery-source.py')
reader=importlib.util.module_from_spec(spec);spec.loader.exec_module(reader)
PRE=r"""
#![allow(dead_code)]
type Paint=[f32;3];
#[derive(Clone,Copy,PartialEq,Eq)] enum Style{Fair}
use Style::Fair;
#[derive(Clone,Copy)] struct Facade{left:usize,top:usize,width:usize,height:usize,roof_rows:usize,door:usize,double:bool,west_sign:bool,style:Style}
#[derive(Clone)] struct Source{tileset_id:String,metatile_id:u16,subtile_column:u8,subtile_row:u8,tile_index:u16}
#[derive(Clone)] struct VisualTile{source:Source,column:u32,row:u32}
struct GridGeometry{width:usize,height:usize,tile_width:f32,tile_height:f32,origin_x:f32,origin_z:f32}
impl GridGeometry{fn bounds(&self,x:usize,y:usize)->(f32,f32,f32,f32){(x as f32,x as f32+1.,y as f32,y as f32+1.)}}
#[derive(Default)] struct SurfaceMeshData{positions:Vec<[f32;3]>}
#[derive(Default)] struct TerrainMeshData{solid:SurfaceMeshData,snow_ground:Option<bool>}
struct Vec2;impl Vec2{fn new(_:f32,_:f32)->Self{Self}}
struct Structure<'a>{surface:&'a mut SurfaceMeshData,grid:&'a GridGeometry,west:f32,south:f32}
impl Structure<'_>{
fn block(&mut self,x:[f32;2],y:[f32;2],d:[f32;2],_c:Paint){
assert!(x[0]<x[1]&&y[0]<y[1]&&d[0]<d[1]);for _face in 0..3{for a in x{for b in y{for c in d{self.surface.positions.push([a,b,-c]);}}}}
}
fn panel(&mut self,points:[[f32;3];4],_c:Paint){self.surface.positions.extend(points.map(|[x,y,d]|[x,y,-d]));}
}
mod northstar{use super::*;#[derive(Default)]pub(super) struct Paintings{pub surface:SurfaceMeshData}
impl Paintings{pub fn link_reveal(&mut self,_:&mut TerrainMeshData,_:usize,_:usize,_:Vec2){}}}
mod minnesota{pub fn snow_at(ground:Option<bool>,_:&str,_:[f32;2])->f32{if ground.unwrap_or(false){1.}else{0.}}}
mod minnesota_skyline{use super::*;pub fn append(_:&mut SurfaceMeshData,_:&str,_:[i32;2],_:[f32;3],_:f32){}}
mod modeled_interiors{}
mod mesh{
pub(super) fn mark_authored_rect(_:&mut super::TerrainMeshData,_:&super::GridGeometry,_:[usize;4],_:&str){}
mod architecture{use super::super::*;const fn R(id:u16)->u16{id}
use super::mark_authored_rect;
fn course(cells:&[&VisualTile],grid:&GridGeometry,owner:&str,left:usize,top:usize,blocks:&[u16])->bool{
if owner!="MnStateFairgrounds"||left+blocks.len()*4>grid.width||top+4>grid.height{return false}
blocks.iter().enumerate().all(|(i,id)|(0..4).all(|y|(0..4).all(|x|{
let s=&cells[(top+y)*grid.width+left+i*4+x].source;
s.tileset_id=="mn_state_fair_native"&&s.metatile_id==*id&&s.subtile_column==x as u8&&s.subtile_row==y as u8
})))}
"""
POST=r"""
#[test]fn exact_real_pack() {
let cells=fixture();let g=GridGeometry{width:28,height:8,tile_width:1.,tile_height:1.,origin_x:0.,origin_z:0.};
let refs=cells.iter().collect::<Vec<_>>();
let site=fair_grandstand::locate(&refs,&g,refs[0],"MnStateFairgrounds").expect("exact native pack parcel");
assert!(fair_grandstand::applies("MnStateFairgrounds",[11,17],site));
assert_eq!(site.door,2);
assert!(fair_grandstand::locate(&refs,&g,refs[0],"OtherFair").is_none());
for bad in [0,27,56,170,223]{
 let mut modified=cells.clone();modified[bad].source.metatile_id^=1;
 let refs=modified.iter().collect::<Vec<_>>();
 assert!(fair_grandstand::locate(&refs,&g,refs[0],"MnStateFairgrounds").is_none());
}
let mut modified=cells.clone();modified[6*28+2].source.tile_index^=1;
let refs=modified.iter().collect::<Vec<_>>();
assert!(fair_grandstand::locate(&refs,&g,refs[0],"MnStateFairgrounds").is_none());
for snow in [false,true]{let mut mesh=TerrainMeshData{snow_ground:Some(snow),..Default::default()};let mut p=northstar::Paintings::default();fair_grandstand::append(&mut mesh,&g,site,&mut p);}
}
}}
"""
def main():
 p=argparse.ArgumentParser();p.add_argument('--pack',type=pathlib.Path,required=True);p.add_argument('--receipt',type=pathlib.Path);args=p.parse_args()
 pack=reader.load(args.pack);raw=pack['data']['maps']['MnStateFairgrounds'];bank=raw['attributes']['tileset_name'];w=raw['attributes']['width'];blocks=raw['blocks'];layout=pack['runtime_files'][f'data/tilesets/{bank}_metatiles.bin']
 courses=[list(blocks[y*w+5:y*w+12]) for y in (7,8)]
 assert courses==[[0x8e,0x8f,0x90,0x91,0x92,0x8f,0x93],[0x94,0x95,0x95,0x95,0x95,0x96,0x97]]
 c=pack['data']['tilesets'][bank]['collision'];roles=[c[f'{b:02x}'] for line in courses for b in line]
 assert sum(r.count('DOOR') for r in roles)==1 and sum(r.count('WALL') for r in roles)==55
 assert c[f'{blocks[9*w+5]:02x}'][1]=='FLOOR'
 warp=next(x for x in raw['events']['warps'] if x['x']==11 and x['y']==17);assert warp['target_map']=='MN_FAIR_GRANDSTAND'
 module=(ROOT/'crates/crystal-voxel-view/src/mesh/minnesota_architecture/fair_grandstand.rs').as_posix()
 rows=[]
 for y in range(8):
  for x in range(28):
   b=courses[y//4][x//4];tile=layout[b*16+(y%4)*4+x%4]
   rows.append(f'VisualTile{{column:{x},row:{y},source:Source{{tileset_id:"{bank}".into(),metatile_id:{b},subtile_column:{x%4},subtile_row:{y%4},tile_index:{tile}}}}}')
 code=PRE+f'#[path="{module}"] mod fair_grandstand;\nfn fixture()->Vec<VisualTile>{{vec!['+','.join(rows)+']}\n'+POST
 with tempfile.TemporaryDirectory() as tmp:
  root=pathlib.Path(tmp);rs=root/'check.rs';exe=root/'check.exe';rs.write_text(code)
  subprocess.run(['rustc','--edition=2024','--test',str(rs),'-o',str(exe)],check=True);subprocess.run([str(exe)],check=True)
 receipt={'pack_sha256':hashlib.sha256(args.pack.read_bytes()).hexdigest(),'map':'MnStateFairgrounds','bank':bank,'map_metatile_origin':[5,7],'source_pixel_origin':[160,224],'source_cell_dimensions':[28,8],'source_course_hex':[[f'{b:02x}' for b in line]for line in courses],'collision':{'WALL':55,'DOOR':1,'concourse_11_18':'FLOOR'},'entrance':warp,'actual_baseline_source':'bce64515cc01ee5de87a5fa5d03cc6a031880079','actual_baseline_pair':['review-fair-grandstand-exterior/fair-grandstand-exterior-2d.png','review-fair-grandstand-exterior/fair-grandstand-exterior-2.5d.png'],'test_scope':'production source module compiled with geometry recording stubs; native render pending'}
 if args.receipt:args.receipt.parent.mkdir(parents=True,exist_ok=True);args.receipt.write_text(json.dumps(receipt,indent=2)+'\n')
 print('PASS exact real source 224 glyphs, 55 WALL + 1 DOOR; actual native warp; ownership and geometry checks')
if __name__=='__main__':main()
