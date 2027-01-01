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
#[path = "hall_of_fame_mn/gallery.rs"]
mod gallery;
use gallery::archive;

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
    if group(8,2,6,2) {
        make(mesh,8,2,gallery::register);
    }
    for z in [4,6,8,10] {
        for x in (1..=5).chain(16..=20) {
            if group(x,z,1,2) { make(mesh,x,z,archive); }
            if z==4 && matches!(x,5|16) && group(x,z,1,2) {
                make(mesh,x,z,gallery::portrait);
            }
        }
        for x in [2,18] {
            if group(x,z,2,2) { make(mesh,x,z,gallery::award); }
        }
    }
    for z in 0..14 {
        for x in 0..22 {
            if group(x,z,1,1)&&(z>=12||x==0||x==21)&&LAYOUT[z/2][x/2]==0 {
                make(mesh,x,z,gallery::wall);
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
        }
        assert!(top(&front)<top(&west) && top(&west)>20. && top(&front)>17.);
        assert!(top(&outer)<top(&west), "inset trophy dais leaves the end books visible");
        let mut display = TerrainMeshData::default();
        gallery::award(&mut Kit { mesh:&mut display,g:&g,origin:[0.,0.] },2,4);
        assert!(top(&display.solid)>top(&west));
        assert!(display.solid.positions.iter().all(|p| (0.0..=32.).contains(&p[0])
            && (0.0..=32.).contains(&p[2]) && p[1]>=18.));
        for (m, sign) in [(&west, 1.), (&east, -1.)] {
            // The box builder shades the two directions by 0.91 and 0.80.
            let pulls = m.positions.iter().zip(&m.normals).zip(&m.colors)
                .filter(|((p, n), c)| {
                    p[1] < 14. && sign * n[0] > 0.9 && c[0] > 0.75
                        && (p[0] == 0. || p[0] == 16.)
                }).count();
            assert!(pulls >= 16, "drawer pulls must face the aisle");
        }
        let side_books = |m: &super::super::SurfaceMeshData, right: bool| {
            // Count the spines inside the case, excluding the flat navy
            // trim on the outer award tiers and the case's top molding.
            m.positions.iter().zip(&m.normals).zip(&m.colors).filter(|((p,n),c)| {
                (if right { p[0] > 15.6 && n[0] > 0.9 } else { p[0] < 0.4 && n[0] < -0.9 })
                    && (15.0..23.0).contains(&p[1]) && (2.0..30.0).contains(&p[2])
                    && c[2] > c[0] * 1.4 && c[2] > 0.15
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
