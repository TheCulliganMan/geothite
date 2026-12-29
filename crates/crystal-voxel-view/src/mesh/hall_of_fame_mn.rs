//! Native Minnesota Hall of Fame: source-authenticated dimensional projection
//! of the restored 22x14 archival room. Never changes the preferred LCD
//! artwork, movement, actor coordinates, record interactions or save identity.
use super::{GridGeometry, TerrainMeshData, VisualTile, VisualWorldFrame, append_quad,
    append_solid_quad, modeled_interiors::architecture_box};

const NAME:&str="MnLeagueHallOfFame";
const BANK:&str="mn_ely_register";
const LAYOUT:[[u16;11];7]=[
    [0;11],
    [0,0,0,4,0,0,0,4,0,0,0],
    [0,0,0,4,4,4,4,4,0,0,0],
    [0,0,0,4,4,4,4,4,0,0,0],
    [0,0,0,4,4,4,4,4,0,0,0],
    [0,0,0,4,4,4,4,4,0,0,0],
    [0,0,0,0,0,0x5e,0,0,0,0,0],
];
const WOOD: [u16;16]=[68,69,69,70,84,85,85,86,69,70,68,69,85,86,84,85];
const EXIT: [u16;16]=[144,145,146,147,148,149,150,151,208,209,210,211,212,213,214,215];

#[derive(Clone,Copy)]
pub(super) struct Cell {i:usize,x:usize,z:usize}
fn exact(frame:&VisualWorldFrame,t:&VisualTile,g:&GridGeometry)->Option<Cell>{
    if frame.map_id.as_ref()!=NAME || frame.source_map_size_core_tiles.map(|s|s.to_array())!=Some([22,14]) {return None;}
    let (c,r)=(t.column as usize,t.row as usize);
    if c>=g.width||r>=g.height{return None;}
    let (x,z)=(frame.grid_origin.x+c as i32,frame.grid_origin.y+r as i32);
    if !(0..44).contains(&x)||!(0..28).contains(&z){return None;}
    let (x,z)=(x as usize,z as usize);
    let id=LAYOUT[z/4][x/4];
    let phase=z%4*4+x%4;
    let glyph=match id {0=>5,4=>WOOD[phase],0x5e=>EXIT[phase],_=>return None};
    let s=&t.source;
    if s.tileset_id.as_ref()!=BANK||s.metatile_id!=id||s.tile_index!=glyph||
       usize::from(s.subtile_column)!=x%4||usize::from(s.subtile_row)!=z%4||(id!=0&&t.priority){return None;}
    Some(Cell{i:r*g.width+c,x,z})
}

pub(super) fn reserve(frame:&VisualWorldFrame,cells:&[&VisualTile],g:&GridGeometry,reserved:&mut[bool])->Vec<Cell>{
    if frame.map_id.as_ref()!=NAME{return Vec::new();}
    let mut out=Vec::new();
    for t in cells {
        let Some(c)=exact(frame,t,g) else{continue};
        if reserved[c.i]{continue;}
        reserved[c.i]=true;
        out.push(c);
    }
    out
}
const WALNUT:[f32;3]=[0.16,0.076,0.040];
const EDGE:[f32;3]=[0.38,0.18,0.075];
const DARK:[f32;3]=[0.072,0.035,0.031];
const GOLD:[f32;3]=[0.72,0.50,0.22];
const CREAM:[f32;3]=[0.78,0.67,0.42];
const NAVY:[f32;3]=[0.06,0.13,0.21];
const GLASS:[f32;3]=[0.18,0.35,0.47];

struct Kit<'a>{mesh:&'a mut TerrainMeshData,g:&'a GridGeometry,origin:[f32;2]}
impl Kit<'_>{
    fn point(&self,p:[f32;3])->[f32;3]{[
        self.origin[0]+p[0]*self.g.tile_width/8.,
        p[1]*self.g.tile_height/8.,
        self.origin[1]+p[2]*self.g.tile_height/8.,
    ]}
    fn block(&mut self,b:[f32;6],color:[f32;3]){
        let a=self.point([b[0],b[2],b[4]]);
        let d=self.point([b[1],b[3],b[5]]);
        architecture_box(&mut self.mesh.solid,[a[0],d[0],a[1],d[1],a[2],d[2]],color);
    }
    fn face(&mut self,p:[[f32;3];4],color:[f32;3]){
        let points=p.map(|v|self.point(v));
        append_solid_quad(&mut self.mesh.solid,points,[0.,0.,1.],[color[0],color[1],color[2],1.]);
    }
    fn ring(&mut self,c:[f32;2],inner:f32,outer:f32,z:f32,color:[f32;3]){
        for i in 0..32 {
            let at=|j:usize,r:f32| {
                let angle=j as f32*std::f32::consts::TAU/32.;
                [c[0]+r*angle.cos(),c[1]+r*angle.sin(),z]
            };
            self.face([at(i,inner),at(i,outer),at(i+1,outer),at(i+1,inner)],color);
        }
    }
}
fn rear_wall(k:&mut Kit<'_>,x:usize){
    // Continuous physical walnut and slate memorial wall, source row 0.
    k.block([0.,16.,0.,42.4,0.,4.5],NAVY);
    for (lo,hi,d,color) in [(0.,1.6,5.4,DARK),(1.6,3.25,5.7,EDGE),
        (32.5,33.25,5.3,GOLD),(33.25,35.1,5.8,WALNUT),(35.1,35.65,6.2,CREAM),(35.65,39.35,5.45,EDGE),(39.35,40.05,5.95,GOLD),(40.05,41.9,6.1,WALNUT),(41.9,42.4,6.4,CREAM)] {
        k.block([0.,16.,lo,hi,0.,d],color);
    }
    // Continuous cornice above the real rear archive wall, not new pillars.
    k.block([1.2,14.8,36.05,38.95,5.45,5.75],DARK);
    k.block([1.55,14.45,36.4,38.6,5.75,5.89],WALNUT);
    k.block([2.0,14.0,36.83,38.17,5.89,5.99],EDGE);
    if ![10,11].contains(&x){
        // Actual rear alcove drawings alternate gold ribs and memorial panes.
        let pillar=matches!(x,0|4|8|9|12|13|17|21);
        if pillar {
            k.block([1.2,14.8,3.5,32.5,4.5,5.2],WALNUT);
            k.block([0.85,15.15,3.35,4.55,4.65,6.25],EDGE);
            k.block([0.85,15.15,30.65,32.5,4.65,6.25],EDGE);
            k.block([1.3,14.7,4.55,5.0,5.0,5.9],GOLD);
            k.block([1.3,14.7,30.2,30.65,5.0,5.9],GOLD);
            for xx in [3.,7.,11.] {
                k.block([xx-0.32,xx+1.65,5.0,30.2,5.2,5.52],DARK);
                k.block([xx,xx+1.35,5.3,29.9,5.52,5.94],GOLD);
                k.block([xx+0.24,xx+0.44,6.0,29.2,5.94,6.05],CREAM);
            }
            return;
        }
        k.block([1.4,14.6,9.2,25.4,4.5,5.0],DARK);
        k.block([2.0,14.0,9.8,24.7,5.,5.4],EDGE);
        k.block([3.2,12.8,11.,23.5,5.4,5.6],GLASS);
        k.block([4.15,11.85,12.1,22.5,5.6,5.75],NAVY);
        k.block([5.15,10.85,13.1,21.5,5.75,5.88],CREAM);
        k.block([5.8,10.2,13.9,20.8,5.88,5.99],GLASS);
        // Inset gilt mount and little raised portrait silhouette,
        // matching the original framed memorial rather than glass tiles.
        k.block([1.8,14.2,9.35,9.9,5.02,5.86],GOLD);
        k.block([2.2,13.8,24.15,24.72,5.40,5.92],GOLD);
        k.block([2.75,3.0,10.45,23.95,5.43,5.82],GOLD);
        k.block([13.0,13.25,10.45,23.95,5.43,5.82],GOLD);
        k.block([7.08,8.92,17.25,19.6,5.99,6.10],CREAM);
        k.block([6.35,9.65,14.75,17.25,5.99,6.08],NAVY);
        k.block([7.1,8.9,14.35,15.35,6.08,6.14],GOLD);
    }
}
fn emblem(k:&mut Kit<'_>){
    // The original centered golden open-record insignia, not a new symbol.
    k.block([1.8,30.2,6.8,28.7,6.,7.1],DARK);
    k.block([2.8,29.2,7.7,27.65,7.1,7.55],GOLD);
    k.block([3.4,28.6,8.3,27.05,7.55,7.8],NAVY);
    k.ring([16.,17.6],8.0,9.1,7.92,GOLD);
    k.ring([16.,17.6],7.1,7.35,7.94,CREAM);
    for x in [10.1,16.1] {
        k.block([x,x+5.7,12.65,22.15,7.95,8.25],GOLD);
        k.block([x+0.4,x+5.3,13.2,21.7,8.25,8.47],CREAM);
        for y in [15.,17.1,19.2] {k.block([x+0.9,x+4.8,y,y+0.24,8.47,8.55],EDGE);}
    }
    k.block([15.78,16.22,12.6,22.3,8.1,8.65],WALNUT);
}
/// The original LCD archive is a row of actual full-height record cabinetry with
/// blue volumes above deep drawers, not a bank of shallow office desks. Keep all geometry inside its
/// exact 16x32 source pair and leave the lowered timber plinth visible around
/// each cabinet. The inner faces are separately detailed toward the court.
fn archive(k:&mut Kit<'_>,x:usize,z:usize){
    let frontness=(z-4) as f32/6.;
    let inward=matches!(x,5|16);
    let base_h=12.8-frontness*2.45;
    let shelf_h=base_h+if inward {9.6-frontness*1.1}else{12.8-frontness*1.8};
    let books=[
        [0.045,0.105,0.17],[0.08,0.19,0.29],[0.13,0.29,0.38],
        [0.075,0.14,0.23],[0.21,0.13,0.09],[0.12,0.23,0.29],
    ];

    // Separate raised base and substantial drawer carcass. A small setback around every
    // exact source pair reads as a real furniture joint, not a walking gap.
    k.block([0.20,15.80,0.,0.72,0.35,31.65],DARK);
    k.block([0.46,15.54,0.72,1.18,0.70,31.30],EDGE);
    k.block([0.66,15.34,1.18,base_h-0.50,1.0,28.8],WALNUT);
    k.block([0.34,15.66,base_h-0.50,base_h,0.70,29.6],WALNUT);
    k.block([0.82,15.18,base_h-0.27,base_h-0.06,29.50,29.82],GOLD);

    // Thin inset trim breaks up the polished structural return.
    for (a,b) in [(0.86,1.10),(14.90,15.14)]{
        k.block([a,b,base_h,base_h+0.075,1.3,29.0],GOLD);
    }
    k.block([1.10,14.90,base_h,base_h+0.075,28.75,29.0],GOLD);
    // The archive's lower drawers are genuinely framed, with a recessed
    // panel, tiny brass label, keyhole, and projecting handle. The south face
    // is visible above the next lower row at the natural south camera.
    for (j,(a,b)) in [(0.95,7.69),(8.31,15.05)].into_iter().enumerate(){
        k.block([a,b,1.66,base_h-0.72,28.75,29.04],DARK);
        k.block([a+0.18,b-0.18,1.93,base_h-0.90,29.04,29.22],EDGE);
        k.block([a+0.58,b-0.58,2.28,base_h-1.24,29.22,29.40],WALNUT);
        let c=(a+b)*0.5;
        k.block([c-1.18,c+1.18,base_h-2.15,base_h-1.56,29.4,29.59],GOLD);
        k.block([c-0.73,c+0.73,base_h-2.0,base_h-1.70,29.59,29.69],CREAM);
        k.block([c-0.16,c+0.16,2.45,2.79,29.40,29.55],DARK);
        if (x+z+j)%3==0 {
            k.block([a+0.88,a+1.26,2.3,base_h-1.34,29.41,29.54],EDGE);
        }
    }

    // A proper open shelf: only the rear backing rises full height. Books
    // are individually solid, with visible spines, cap bands and staggered
    // ends; the rest of the lower top remains at a human writing height.
    let back=3.0;
    let lip=14.8;
    k.block([0.73,15.27,base_h,shelf_h-0.65,1.50,back],WALNUT);
    k.block([0.74,15.26,base_h+0.09,shelf_h-0.45,back,back+0.22],DARK);
    for (a,b) in [(0.70,1.43),(14.57,15.30)] {
        k.block([a,b,base_h,shelf_h-0.20,1.65,lip],EDGE);
    }
    // Narrow roof returns above the actual book spines with dark bevel,
    // raised inset veneer, gold bead and thin edge moulding.
    k.block([0.55,15.45,shelf_h-0.88,shelf_h-0.58,1.25,lip+0.2],DARK);
    k.block([0.38,15.62,shelf_h-0.58,shelf_h-0.31,1.12,lip+0.44],WALNUT);
    k.block([0.22,15.78,shelf_h-0.31,shelf_h-0.14,0.98,lip+0.65],EDGE);
    k.block([0.50,15.50,shelf_h-0.14,shelf_h,1.24,lip+0.34],DARK);
    k.block([1.08,14.92,shelf_h,shelf_h+0.08,1.85,lip-0.32],WALNUT);
    for (a,b) in [(0.81,1.08),(14.92,15.19)]{
        k.block([a,b,shelf_h,shelf_h+0.06,1.55,lip-0.02],GOLD);
    }
    for z in [1.45,lip-0.07]{
        k.block([0.81,15.19,shelf_h,shelf_h+0.065,z,z+0.16],GOLD);
    }
    for i in 0..5{
        let z=2.2+i as f32*2.1;
        let c=if (x+z as usize+i)%2==0{EDGE}else{WALNUT};
        k.block([1.55,14.40,shelf_h+0.08,shelf_h+0.11,z,z+0.035],c);
    }

    k.block([0.90,15.10,shelf_h-0.65,shelf_h-0.42,lip+0.08,lip+0.40],GOLD);
    k.block([1.0,15.0,base_h+0.03,base_h+0.38,back,lip+0.2],DARK);
    k.block([1.0,15.0,base_h+0.30,base_h+0.53,lip-0.50,lip+0.2],GOLD);
    // Slim architectural stiles and inset walnut grain keep even the
    // enlarged archival cases from reading as anonymous rectangular blocks.
    for x in [0.82,14.85] {
        k.block([x,x+0.31,base_h+0.2,shelf_h-0.75,lip-0.05,lip+0.26],GOLD);
    }
    for (a,b) in [(1.23,7.42),(8.58,14.77)] {
        for y in [2.12,base_h-1.08] {
            k.block([a,b,y,y+0.14,29.40,29.45],EDGE);
        }
    }
    // Many slender archival volumes, just as the restored source's long
    // indigo rows. The deep dark gap behind each binding and the raised
    // gold label are actual shelf geometry, not another broad blue slab.
    // Reduce saturated exposed front covers and let walnut dominate.
    for j in 0..10 {
        let left=1.52+j as f32*1.28;
        let width=0.95+((x+z+j)%3) as f32*0.09;
        let bottom=base_h+0.53;
        let height=(shelf_h-bottom-0.64)*(0.70+((x*3+z+j)%4) as f32*0.055);
        let depth=lip-1.05-((x+j)%3) as f32*0.22;
        let c=books[(x+z+j)%books.len()];
        k.block([left,left+width,bottom,bottom+height,back+1.45,depth],c);
        k.block([left+0.08,left+width-0.09,bottom+0.55,bottom+0.72,depth,depth+0.09],GOLD);
        k.block([left+0.10,left+width-0.10,bottom+height-1.28,bottom+height-0.70,depth,depth+0.09],CREAM);
        k.block([left+0.12,left+width-0.12,bottom+height-0.47,bottom+height-0.29,depth,depth+0.09],GOLD);
        if j%3==0 {
            k.block([left+0.18,left+width-0.13,bottom+height,bottom+height+0.09,back+1.72,depth-0.27],CREAM);
        }
    }
    // Archive catalogues on the actual drawer top. A few plaques and open
    // ledgers, not identical blocks on every cabinet. Their recessed placement
    // leaves the burgundy court visible in front of both archive banks.
    if z==4 && inward {
        k.block([4.0,12.0,base_h,base_h+0.60,22.0,28.4],GOLD);
        k.block([4.45,11.55,base_h+0.60,base_h+0.73,22.45,27.95],CREAM);
        // Small dark portrait inlaid flat on the inclined record table.
        k.block([7.0,9.0,base_h+0.73,base_h+0.84,23.1,24.8],NAVY);
        k.block([6.1,9.9,base_h+0.73,base_h+0.84,24.8,26.65],GLASS);
    } else if (x+z/2)%3==0 {
        for (a,b) in [(2.0,7.55),(7.85,13.4)] {
            k.block([a,b,base_h,base_h+0.30,22.25,28.75],WALNUT);
            k.block([a+0.25,b-0.25,base_h+0.30,base_h+0.43,22.58,28.34],CREAM);
            for dz in [23.0,24.6,26.2,27.4] {
                k.block([a+0.65,b-0.48,base_h+0.43,base_h+0.48,dz,dz+0.13],EDGE);
            }
        }
    } else if (x+z)%4==0 {
        // Bound records stacked parallel to the shelf, still below its cap.
        for (a,b,ya,yb,c) in [
            (3.0,12.9,base_h,base_h+0.60,books[1]),
            (3.45,12.4,base_h+0.60,base_h+1.07,books[4]),
        ] {
            k.block([a,b,ya,yb,22.3,28.2],c);
            k.block([a+0.3,b-0.3,ya+0.10,yb-0.10,28.20,28.36],CREAM);
        }
    }

    if inward {
        // The original cabinets surround the center court. Their most
        // visible faces must be inward: west +X, east -X. Mirror only this
        // local x extrusion. All details stay within the wall footprint.
        let side=|k:&mut Kit<'_>,lo:f32,hi:f32,y0:f32,y1:f32,z0:f32,z1:f32,c:[f32;3]|{
            let (a,b)=if x==5{(16.-hi,16.-lo)}else{(lo,hi)};
            k.block([a,b,y0,y1,z0,z1],c);
        };
        // Inward-facing shallow drawer fronts and horizontal brass handles.
        for (a,b) in [(1.9,10.45),(11.25,19.2),(19.95,28.20)] {
            side(k,0.44,0.65,1.65,base_h-0.65,a,b,DARK);
            side(k,0.28,0.44,1.9,base_h-0.83,a+0.2,b-0.2,EDGE);
            side(k,0.14,0.28,2.24,base_h-1.17,a+0.56,b-0.56,WALNUT);
            let c=(a+b)*0.5;
            side(k,0.05,0.14,base_h-2.08,base_h-1.56,c-1.10,c+1.10,GOLD);
            side(k,0.02,0.05,base_h-1.96,base_h-1.67,c-0.65,c+0.65,CREAM);
        }
        if z==4 {
            // Actual innermost drawer on each side contains a trainer portrait.
            side(k,0.05,0.40,2.05,base_h-0.48,20.1,28.35,DARK);
            side(k,0.02,0.05,2.44,base_h-0.84,20.47,27.98,GOLD);
            side(k,0.012,0.02,2.84,base_h-1.22,20.88,27.57,GLASS);
            side(k,0.006,0.012,3.12,base_h-2.55,22.15,26.3,CREAM);
            side(k,0.002,0.006,base_h-3.1,base_h-1.65,23.3,25.15,CREAM);
        }
        // Blue bound-volume ends above each inner drawer, readable across
        // the aisle even when the main shelf faces away from the camera.
        side(k,0.16,0.70,base_h+0.35,shelf_h-0.55,2.2,14.0,DARK);
        side(k,0.08,0.44,base_h+0.16,base_h+0.52,1.85,14.4,GOLD);
        side(k,0.10,0.42,shelf_h-0.72,shelf_h-0.42,1.9,14.4,EDGE);
        for j in 0..9 {
            let a=2.40+j as f32*1.24;
            let bh=(shelf_h-base_h-1.15)*(0.70+((x+z+j)%3) as f32*0.075);
            side(k,0.08,0.35,base_h+0.56,base_h+0.56+bh,a,a+0.96,books[(z+j+1)%books.len()]);
            side(k,0.04,0.08,base_h+1.08,base_h+1.26,a+0.10,a+0.88,GOLD);
            side(k,0.025,0.04,base_h+bh-0.78,base_h+bh-0.24,a+0.10,a+0.88,CREAM);
        }
    }
}
fn record_stand(k:&mut Kit<'_>,x:usize,_:usize){
    // The restored 2D floor has its original gold record counters here.
    k.block([0.3,15.7,0.,1.15,0.8,15.2],DARK);
    k.block([0.6,15.4,1.15,8.6,1.35,14.65],WALNUT);
    k.block([0.25,15.75,8.6,9.45,0.6,15.4],EDGE);
    k.block([1.1,14.9,8.75,9.02,15.4,15.68],GOLD);
    k.block([2.,14.,2.1,7.3,14.65,14.88],NAVY);
    k.block([2.65,13.35,2.65,6.75,14.88,15.01],EDGE);
    if x==12 || x==10 {
        k.block([3.15,12.85,9.45,10.0,3.4,10.8],WALNUT);
        for (a,b) in [(3.6,7.9),(8.1,12.4)]{
            k.block([a,b,10.0,10.35,3.7,10.5],CREAM);
            for z in [5.0,6.5,8.0,9.5]{k.block([a+0.5,b-0.45,10.35,10.4,z,z+0.18],EDGE);}
        }
    }
}
fn plinth(k:&mut Kit<'_>,x:usize,z:usize){
    // Only original native W cells along the map edge. The front is a
    // low cutaway; rear-side passages remain open at the real warp.
    if z>=12 {
        if z==13 {k.block([0.,16.,-1.,1.6,12.,16.],WALNUT);k.block([0.,16.,1.6,2.05,11.7,16.],GOLD);}
    }else if x==0||x==21{
        let (l,r)=if x==0{(0.,2.8)}else{(13.2,16.)};
        let h=6.5-2.8*z as f32/14.;
        k.block([l,r,-1.,h-0.6,0.,16.],WALNUT);
        k.block([l,r,h-0.6,h,0.,16.],GOLD);
    }
}

pub(super) fn append(mesh:&mut TerrainMeshData,g:&GridGeometry,owned:&[Cell],claimed:&mut[bool]){
    if owned.is_empty(){return;}
    let mut occupied=[[false;44];28];
    let mut at=[[None;44];28];
    for c in owned {
        if claimed[c.i]||mesh.authored_cells[c.i].is_some(){continue;}
        occupied[c.z][c.x]=true;at[c.z][c.x]=Some(c.i);
        claimed[c.i]=true;mesh.authored_cells[c.i]=Some("northstar/hall-of-fame");
        mesh.footing_heights[c.i]=0.;
        let (w,e,n,s)=g.bounds(c.i%g.width,c.i/g.width);
        let (u,v)=(c.x as f32*8.,c.z as f32*8.);
        let chart=|x,z|[84050.+x,32528.+z];
        append_quad(&mut mesh.solid,[[w,0.,n],[w,0.,s],[e,0.,s],[e,0.,n]],[0.,1.,0.],
            [chart(u,v),chart(u,v+8.),chart(u+8.,v+8.),chart(u+8.,v)],[1.;4]);
    }
    let group=|x:usize,z:usize,w:usize,h:usize| {
        (z*2..(z+h)*2).all(|r|(x*2..(x+w)*2).all(|c|occupied[r][c]))
    };
    let make=|mesh:&mut TerrainMeshData,x:usize,z:usize,model:fn(&mut Kit<'_>,usize,usize)| {
        let i=at[z*2][x*2].expect("complete native hall group");
        let (w,_,n,_)=g.bounds(i%g.width,i/g.width);
        let first=mesh.solid.positions.len();
        let mut k=Kit {mesh,g,origin:[w,n]};
        model(&mut k,x,z);
        k.mesh.solid.cutaway_ranges.push(first..k.mesh.solid.positions.len());
    };
    for x in 0..22 {
        if group(x,0,1,1){make(mesh,x,0,|k,x,_|rear_wall(k,x));}
    }
    if group(10,0,2,1){make(mesh,10,0,|k,_,_|emblem(k));}
    for z in [2,3] {
        for x in 10..14 {
            if group(x,z,1,1){make(mesh,x,z,record_stand);}
        }
    }
    for z in [4,6,8,10]{
        for x in (1..=5).chain(16..=20){
            if group(x,z,1,2){make(mesh,x,z,archive);}
        }
    }
    for z in 2..14 {
        for x in 0..22 {
            if group(x,z,1,1)&&(z>=12||x==0||x==21)&&LAYOUT[z/2][x/2]==0 {
                make(mesh,x,z,plinth);
            }
        }
    }
}

pub(super) fn owns_view(frame:&VisualWorldFrame,cells:&[&VisualTile],g:&GridGeometry,mesh:&TerrainMeshData)->bool{
    if frame.map_id.as_ref()!=NAME{return false;}
    let expected=cells.iter().filter(|t|{
        let x=frame.grid_origin.x+t.column as i32;let z=frame.grid_origin.y+t.row as i32;
        (0..44).contains(&x)&&(0..28).contains(&z)
    }).collect::<Vec<_>>();
    !expected.is_empty()&&expected.into_iter().all(|t|exact(frame,t,g).is_some_and(|c|
        mesh.authored_cells.get(c.i).copied().flatten()==Some("northstar/hall-of-fame")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::prelude::{IVec2,UVec2};
    use crate::mesh::tests::{frame,source_with_tile};
    #[test]
    fn archives_have_readable_mirrored_inward_cabinetry_and_tall_stepped_tops(){
        let g=GridGeometry{width:2,height:4,tile_width:8.,tile_height:8.,origin_x:0.,origin_z:0.};
        let make=|x,z|{
            let mut mesh=TerrainMeshData::default();
            let mut kit=Kit{mesh:&mut mesh,g:&g,origin:[0.,0.]};
            archive(&mut kit,x,z);
            mesh.solid
        };
        let west=make(5,4);let east=make(16,4);let front=make(5,10);let outer=make(2,4);
        let top=|m:&super::super::SurfaceMeshData|m.positions.iter().map(|p|p[1]).fold(0.,f32::max);
        for m in [&west,&east,&front,&outer]{
            assert!(m.positions.iter().all(|p|p[0]>=0.&&p[0]<=16.&&p[1]>=0.&&p[2]>=0.&&p[2]<=32.));
            assert!(m.positions.iter().any(|p|p[1]==0.));
            let drawer=m.positions.iter().zip(&m.normals).zip(&m.colors)
                .filter(|((p,n),c)|p[2]>29.4&&n[2]>0.9&&c[0]>c[2]*1.6&&c[0]>0.45).count();
            assert!(drawer>=16,"visible real drawer handles and labels");
            let cap=m.positions.iter().filter(|p|p[1]>top(m)-0.8).map(|p|p[2]).fold(0.,f32::max);
            assert!(cap<16.,"the raised shelf cap must not cover the entire body");
        }
        assert!(top(&west)<top(&outer)&&top(&front)<top(&west)&&top(&west)>20.&&top(&outer)>25.&&top(&front)>17.);
        let side_books=|m:&super::super::SurfaceMeshData,right:bool|{
            m.positions.iter().zip(&m.normals).zip(&m.colors).filter(|((p,n),c)|{
                (if right{p[0]>15.6&&n[0]>0.9}else{p[0]<0.4&&n[0] < -0.9})
                    && p[1]>11.&&p[2]<21.&&c[2]>c[0]*1.4&&c[2]>0.15
            }).count()
        };
        assert!(side_books(&west,true)>=12);
        assert!(side_books(&east,false)>=12);
        assert_eq!(side_books(&outer,true),0,"only the authentic inward faces need these extra volumes");
    }

    #[test]
    fn ceremonial_runner_overlap_keeps_the_full_gold_border_clear_at_the_throat() {
        // The GPU chart uses this precise kind-22 signed-edge recipe.
        // Preserve the source rectangle and the entry extent, while
        // keeping the full 6.4-unit gold braid away from its center.
        let shader=include_str!("../voxel_surface.wesl");
        assert_eq!(shader.matches("min(runner.y+18.,64.-runner.y)").count(),1);
        let edge=|x:f32,y:f32,overlap:f32| {
            let main=(x-112.).min(240.-x).min((y-64.).min(160.-y));
            let runner=(x-160.).min(192.-x).min((y-160.+overlap).min(224.-y));
            main.max(runner)
        };
        assert_eq!(edge(176.,160.,0.),0.);
        assert_eq!(edge(176.,160.,18.),16.);
        for z in 150..168 {assert!(edge(176.,z as f32,18.)>6.4);}
        assert_eq!(edge(176.,224.,18.),0.);
        assert!(edge(159.,180.,18.)<0.);
    }
    #[test]
    fn restored_native_hall_room_owns_every_exact_square_and_keeps_warp_level(){
        let g=GridGeometry{width:44,height:28,tile_width:8.,tile_height:8.,origin_x:0.,origin_z:0.};
        let mut f=frame(44,28,(0..44*28).map(|i|{
            let (x,z)=(i%44,i/44);
            let id=LAYOUT[z/4][x/4];let q=z%4*4+x%4;
            let glyph=match id{0=>5,4=>WOOD[q],0x5e=>EXIT[q],_=>unreachable!()};
            let mut s=source_with_tile(id,(x%4) as u8,(z%4) as u8,glyph);
            s.tileset_id=BANK.into();s
        }).collect());
        f.map_id=NAME.into();f.source_map_size_core_tiles=Some(UVec2::new(22,14));
        f.grid_origin=IVec2::ZERO;f.boundary_warps=vec![IVec2::new(10,13),IVec2::new(11,13)].into();
        let refs=f.tiles.iter().collect::<Vec<_>>();
        let mut reserved=vec![false;44*28];
        let owned=reserve(&f,&refs,&g,&mut reserved);
        assert_eq!(owned.len(),44*28);
        let mut mesh=TerrainMeshData{authored_cells:vec![None;44*28],footing_heights:vec![0.;44*28],..Default::default()};
        append(&mut mesh,&g,&owned,&mut vec![false;44*28]);
        assert!(owns_view(&f,&refs,&g,&mesh));
        assert!(mesh.footing_heights.iter().all(|h|*h==0.));
        assert!(mesh.textured.positions.is_empty());
        assert_eq!(mesh.solid.uvs.iter().filter(|v|(84050.0..84900.0).contains(&v[0])&&(32528.0..33552.0).contains(&v[1])).count(),44*28*4);
        assert!(mesh.solid.positions.iter().all(|p|p.iter().all(|v|v.is_finite())&&p[0]>=0.&&p[0]<=352.&&p[2]>=0.&&p[2]<=224.));
        assert!(mesh.solid.positions.iter().any(|p|p[1]>=42.&&p[2]<8.));
        // High geometry must never enter a native FLOOR or active warp.
        for p in mesh.solid.positions.iter().filter(|p|p[1]>0.05){
            // Vertices on a shared exact boundary may touch an adjacent
            // floor; their interior footprint must stay in a wall block.
            let adjacent=[-0.001f32,0.001].iter().any(|dx|[-0.001f32,0.001].iter().any(|dz|{
                let x=((p[0]+dx)/32.).floor().clamp(0.,10.) as usize;
                let z=((p[2]+dz)/32.).floor().clamp(0.,6.) as usize;
                LAYOUT[z][x]==0
            }));
            assert!(adjacent,"physical archive escaped source wall {p:?}");
        }
        f.tiles[4*44+4].source.tile_index=6;
        let changed=f.tiles.iter().collect::<Vec<_>>();
        assert!(!owns_view(&f,&changed,&g,&mesh));
    }
}
