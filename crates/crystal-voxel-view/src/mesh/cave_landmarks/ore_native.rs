//! Ore Gallery's real native inlays. Unlike the generic cave decorations,
//! no geometry is invented on an unmarked 2D source wall.
use bevy::math::{Quat, Vec3};
use crystal_render_api::{VisualTile, VisualWorldFrame};
use crystal_core::northstar::ore_cave_source::{self as source, Face, Kind};
use crate::mesh::cave_formations::{Kit, Mount, face};
use crate::mesh::{GridGeometry, SurfaceMeshData, TerrainMeshData};

fn exact(frame:&VisualWorldFrame,cells:&[&VisualTile],g:&GridGeometry,site:&source::Site)
    ->Option<(usize,usize)> {
    let x=usize::try_from(site.block[0]*4-frame.grid_origin.x).ok()?;
    let z=usize::try_from(site.block[1]*4-frame.grid_origin.y).ok()?;
    if frame.map_id.as_ref()!=source::ROOM || x+4>g.width || z+4>g.height
        || cells.len()!=g.width*g.height {return None;}
    let signature=source::signature(site.id)?;
    (0..16).all(|i|{
        let s=&cells[(z+i/4)*g.width+x+i%4].source;
        s.tileset_id.as_ref()=="cave" && s.metatile_id==site.id
            && s.subtile_column==i as u8%4 && s.subtile_row==i as u8/4
            && s.tile_index==signature[i]
    }).then_some((x,z))
}

fn plate(out:&mut SurfaceMeshData, center:Vec3, radius:Vec3, phase:f32, tint:Vec3) {
    // Broken, broad faceted ironstone nodule seated inside the wall: an
    // irregular perimeter and shallow crystalline relief, not a tall shaft.
    let rim:[Vec3;7]=std::array::from_fn(|i| {
        let a=i as f32*std::f32::consts::TAU/7.+phase;
        let n=0.84+0.16*(i as f32*2.4+phase).sin();
        center+Vec3::new(a.cos()*radius.x*n,a.sin()*radius.y*n,-radius.z*0.45)
    });
    let crest=center+Vec3::new(radius.x*0.12,-radius.y*0.17,radius.z);
    for i in 0..7 {
        let a=rim[i]; let b=rim[(i+1)%7];
        face(out,[a,b,crest],tint*(0.77+0.08*(i%4) as f32));
    }
}

fn seam(out:&mut SurfaceMeshData, span:f32, phase:f32) {
    let stone=Vec3::new(0.17,0.068,0.075);
    let oxide=Vec3::new(0.32,0.13,0.095);
    let ore=Vec3::new(0.055,0.42,0.27);
    for i in 0..6 {
        let t=i as f32/5.;
        let x=(t-0.5)*span;
        let y=1.02+0.88*t+0.17*(i as f32*2.4+phase).sin();
        let z=0.06+0.05*(phase+i as f32).cos();
        plate(out,Vec3::new(x,y,z),Vec3::new(span*0.21,0.38,0.15),
            phase+t,stone.lerp(oxide,t));
        if i%2==0 || i==3 {
            plate(out,Vec3::new(x-0.04,y+0.1,z+0.09),Vec3::new(span*0.095,0.14,0.13),
                phase+t+0.4,ore*(0.8+0.2*t));
            plate(out,Vec3::new(x+0.13,y-0.11,z+0.07),Vec3::new(span*0.059,0.09,0.095),
                phase+t+0.9,Vec3::new(0.23,0.66,0.46));
        }
    }
}

pub(super) fn append(mesh:&mut TerrainMeshData,frame:&VisualWorldFrame,cells:&[&VisualTile],g:&GridGeometry)->Vec<Vec3> {
    let mut lights=Vec::new();
    if mesh.authored_cells.len()!=g.width*g.height {return lights;}
    let wall=Some("cave:exterior-rock");
    for site in source::SITES {
        let Some((x,z))=exact(frame,cells,g,site) else {continue;};
        if !(0..16).all(|i|mesh.authored_cells[(z+i/4)*g.width+x+i%4]==wall) {continue;}
        let (w,_,n,_)=g.bounds(x,z);
        let unit=g.tile_height;
        let forward=match site.face {
            Face::South=>Vec3::Z,Face::North=>-Vec3::Z,Face::East=>Vec3::X,Face::West=>-Vec3::X};
        let tangent=Vec3::Y.cross(forward);
        let center=Vec3::new(w+2.*g.tile_width,0.,n+2.*unit);
        let anchor=center+forward*2.*unit+tangent*site.offset*unit;
        // At least one cell on the intended face must still be exposed.
        let open=(0..4).any(|i|{
            let (a,b)=match site.face {
                Face::North=>(x as i32+i,z as i32-1),
                Face::South=>(x as i32+i,z as i32+4),
                Face::East=>(x as i32+4,z as i32+i),
                Face::West=>(x as i32-1,z as i32+i)};
            a>=0&&b>=0&&a<g.width as i32&&b<g.height as i32
                && mesh.authored_cells[b as usize*g.width+a as usize]!=wall
        });
        if !open {continue;}
        let out=&mut mesh.solid;
        let start=out.positions.len();
        match site.kind {
            Kind::Ore => seam(out,if site.id==0x63 {1.40}else{2.62},site.block[0] as f32*0.73),
            Kind::Lantern => {
                let bracket = Mount {
                    root: anchor,
                    scale: Vec3::new(0.82, 0.709, 0.76) * unit,
                    turn: Quat::from_rotation_y(forward.x.atan2(forward.z)),
                    light: Vec3::new(0.20, 1., 0.60),
                };
                if bracket.place(out, Kit::Ironworks, "PumpLight") {
                    let light = anchor / unit + Vec3::Y * 1.83 + forward * 0.4;
                    lights.push(light);
                    mesh.room_lights.push(super::model_light(
                        light, forward, super::Feature::Lantern, unit,
                    ));
                }
                // The entire bracket already has one wall-space cutaway.
                continue;
            }
        }
        for p in &mut out.positions[start..] {
            let v=Vec3::from_array(*p);
            *p=(anchor+(tangent*v.x+Vec3::Y*v.y+forward*v.z)*unit).to_array();
        }
        for n in &mut out.normals[start..] {
            let v=Vec3::from_array(*n);
            *n=(tangent*v.x+Vec3::Y*v.y+forward*v.z).to_array();
        }
        out.cutaway_ranges.push(start..out.positions.len());
    }
    lights
}


#[cfg(test)]
mod tests {
    use super::*;
    use bevy::math::{IVec2,UVec2};
    use crystal_render_api::VisualTileSource;
    #[test]
    fn exact_native_ore_lantern_sources_replace_false_columns_and_keep_voids() {
        let g=GridGeometry{width:6,height:6,tile_width:8.,tile_height:8.,origin_x:0.,origin_z:0.};
        for site in source::SITES {
            let signature=source::signature(site.id).unwrap();
            let mut frame=VisualWorldFrame{map_id:source::ROOM.into(),
                grid_origin:IVec2::new(site.block[0]*4-1,site.block[1]*4-1),
                source_map_size_core_tiles:Some(UVec2::new(32,48)),
                tiles:(0..36).map(|i|{
                    let (x,z)=(i%6,i/6);
                    let original=(1..5).contains(&x)&&(1..5).contains(&z);
                    let (id,local_x,local_z,glyph)=if original {(site.id,x-1,z-1,
                        signature[((z-1)*4+x-1) as usize])} else {(0,0,0,1)};
                    VisualTile{column:x,row:z,texture:Default::default(),animation_frames:None,
                        priority:false,source:VisualTileSource{tileset_id:"cave".into(),metatile_id:id,
                        tile_index:glyph,subtile_column:local_x as u8,subtile_row:local_z as u8}}
                }).collect(),..Default::default()};
            let actual=crate::mesh::cave_enclosure::void_cells(&frame,&g);
            assert_eq!(actual.len(),16);
            let mut donor=frame.clone();
            for &i in &actual {
                donor.tiles[i].source.metatile_id=0x50;
                donor.tiles[i].source.tile_index=0x16;
            }
            assert_eq!(crate::mesh::cave_enclosure::void_cells(&donor,&g),actual);
            let mut claims=vec![None;36];
            for &i in &actual {claims[i]=Some("cave:exterior-rock");}
            let render=|f:&VisualWorldFrame|{
                let mut mesh=TerrainMeshData{authored_cells:claims.clone(),footing_heights:vec![0.;36],
                    ..Default::default()};
                let cells=f.tiles.iter().collect::<Vec<_>>();
                super::super::finish(&mut mesh,f,&cells,&g);
                assert_eq!(mesh.footing_heights,vec![0.;36]);
                assert_eq!(mesh.authored_cells,claims);
                mesh.solid
            };
            let detail=render(&frame);
            assert!(!detail.positions.is_empty(),"{site:?}");
            assert_eq!(detail.cutaway_ranges.len(),1);
            assert!(detail.positions.iter().all(|p|p[1]>=0. && p[1]<4.*g.tile_height));
            assert!(detail.normals.iter().all(|&n|Vec3::from_array(n).is_normalized()));
            assert!(render(&donor).positions.is_empty(),"no imaginary posts on former plain donor");
            frame.tiles[actual[0]].source.tile_index=0x16;
            assert!(render(&frame).positions.is_empty(),"altered authentic inlay must veto detail");
        }
    }
}
