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
    k.block([0.,16.,0.,31.8,0.,4.5],NAVY);
    for (lo,hi,d,color) in [(0.,1.6,5.4,DARK),(1.6,3.25,5.7,EDGE),
        (29.4,30.15,5.3,GOLD),(30.15,31.65,5.8,EDGE),(31.65,32.3,6.2,CREAM)] {
        k.block([0.,16.,lo,hi,0.,d],color);
    }
    if ![10,11].contains(&x){
        // Actual rear alcove drawings alternate gold ribs and memorial panes.
        let pillar=matches!(x,0|4|8|9|12|13|17|21);
        if pillar {
            k.block([1.2,14.8,3.5,29.1,4.5,5.2],WALNUT);
            for xx in [3.,7.,11.] {k.block([xx,xx+1.35,5.0,27.3,5.2,5.65],GOLD);}
            return;
        }
        k.block([1.4,14.6,9.2,25.4,4.5,5.0],DARK);
        k.block([2.0,14.0,9.8,24.7,5.,5.4],EDGE);
        k.block([3.2,12.8,11.,23.5,5.4,5.6],GLASS);
        k.block([4.15,11.85,12.1,22.5,5.6,5.75],NAVY);
        k.block([5.15,10.85,13.1,21.5,5.75,5.88],CREAM);
        k.block([5.8,10.2,13.9,20.8,5.88,5.99],GLASS);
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
fn archive(k:&mut Kit<'_>,x:usize,z:usize){
    // Four exact source shelf/drawer pairs on either side. The southmost
    // is a low record chest; taller shelving rises toward the north.
    let h=8.8+(10-z) as f32*1.35;
    k.block([0.15,15.85,0.,1.1,0.3,31.7],DARK);
    k.block([0.3,15.7,1.1,h-0.65,0.65,31.35],WALNUT);
    k.block([0.08,15.92,h-0.65,h,0.25,31.75],EDGE);
    k.block([0.65,15.35,h-0.65,h-0.37,29.8,31.8],GOLD);
    // Real framed drawer fronts and brass handles facing the source aisle.
    for (a,b) in [(0.8,7.65),(8.35,15.2)] {
        k.block([a,b,1.85,h*0.47,31.35,31.6],EDGE);
        k.block([a+0.45,b-0.45,2.3,h*0.47-0.45,31.6,31.75],WALNUT);
        let c=(a+b)*0.5;
        k.block([c-1.05,c+1.05,h*0.32-0.15,h*0.32+0.15,31.75,31.92],GOLD);
    }
    // A proud open shelf and varied bound volumes, below the actual top.
    k.block([0.65,15.35,h*0.53,h*0.53+0.45,28.,31.75],EDGE);
    if z==4 && matches!(x,5|16) {
        // The two actual read-station portraits are dimensional memorial
        // plaques, still clearly identified at their original positions.
        k.block([4.0,12.,h*0.56,h-1.2,31.36,31.7],GOLD);
        k.block([4.55,11.45,h*0.56+0.42,h-1.62,31.7,31.82],CREAM);
        let cy=h*0.78;
        k.ring([8.,cy+0.44],0.12,0.91,31.91,NAVY);
        k.face([[5.7,cy-1.35,31.91],[10.3,cy-1.35,31.91],
            [9.3,cy-0.15,31.91],[6.7,cy-0.15,31.91]],NAVY);
    } else {
        let hues=[[0.10,0.24,0.32],[0.18,0.34,0.39],[0.38,0.19,0.10],[0.31,0.12,0.11]];
        for j in 0..5{
            let a=1.15+j as f32*2.74;
            let y=h*0.54+0.45;
            let bh=(h-y-0.8)*(0.78+((x+z+j)%4) as f32*0.055);
            let c=hues[(x+z+j)%4];
            k.block([a,a+2.32,y,y+bh,28.6,31.25],c);
            k.block([a+0.15,a+2.17,y+0.62,y+0.87,31.25,31.37],CREAM);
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
        assert!(mesh.solid.positions.iter().any(|p|p[1]>=32.&&p[2]<8.));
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
