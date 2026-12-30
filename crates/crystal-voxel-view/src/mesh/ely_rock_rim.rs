//! Actual natural granite around the blocked native Ely inlet. Every stone
//! remains inside its source-owned 16px BUOY movement square. No new support
//! or obstruction is placed on water, paths, ice holes or map connections.
use super::*;
use bevy::prelude::IVec2;
use crystal_render_api::ely_shore_rim as rim;
const LABEL:&str="outdoor/ely-inlet-granite";
pub(super) fn append(mesh:&mut TerrainMeshData,cells:&[&VisualTile],shapes:&[CellShape],g:&GridGeometry,frame:&VisualWorldFrame,reserved:&[bool]) {
    for (i,t) in cells.iter().enumerate() {
        let s=&t.source;let snow=s.tileset_id.as_ref()==rim::FROZEN;
        if !snow && s.tileset_id.as_ref()!=rim::OPEN {continue;}
        let Some(region)=frame.source_region_at(t.column,t.row)else{continue;};
        let local=frame.grid_origin+IVec2::new(t.column as i32,t.row as i32)-region.origin;
        if local.x.rem_euclid(2)!=0||local.y.rem_euclid(2)!=0||reserved[i]||i%g.width+1>=g.width||i/g.width+1>=g.height {continue;}
        let ids=[i,i+1,i+g.width,i+g.width+1];
        if !ids.into_iter().all(|j| {let q=&cells[j].source;!reserved[j] && q.tileset_id==s.tileset_id && q.metatile_id==s.metatile_id
            && rim::site(region.map_id.as_ref(),rim::BANK,local.x+(j%g.width-i%g.width)as i32,local.y+(j/g.width-i/g.width)as i32,q.metatile_id,q.tile_index)}) {continue;}
        let (w,_,n,_)=g.bounds(i%g.width,i/g.width);
        let base=shapes[i].surface_height(g.tile_height);
        for stone in rim::stones(local.x/2,local.y/2) {
            let x=w+stone.cx*2.*g.tile_width;let z=n+stone.cy*2.*g.tile_height;
            let radius=[stone.rx*2.*g.tile_width,stone.ry*2.*g.tile_height];
            let h=stone.height*g.tile_height*1.65;let start=mesh.solid.positions.len();
            pebbles::append(&mut mesh.solid,stone.phase,[[0.42,0.40,0.35],[0.17,0.21,0.22]],|p|
                Vec3::new(x+p.x*radius[0],base+h*0.36+p.y*h,z+p.z*radius[1]));
            if snow {for j in start..mesh.solid.positions.len(){let y=mesh.solid.positions[j][1];let up=mesh.solid.normals[j][1];
                if y>base+h*0.35&&up>0.35 {mesh.solid.colors[j]=[0.78,0.86,0.89,1.];}
            }}
        }
        for j in ids {mesh.authored_cells[j]=Some(LABEL);}
    }
}

#[cfg(test)]mod tests{use super::*;use bevy::prelude::UVec2;
    #[test]fn granite_claims_only_exact_buoy_quadrants_and_caps_in_snow(){
        use crate::mesh::tests::{frame,source_with_tile};
        let a=rim::recipe(0x38).unwrap();
        for snow in [false,true]{
            let mut f=frame(4,4,(0..16).map(|i|{let mut s=source_with_tile(0x38,(i%4)as u8,(i/4)as u8,a[i].into());
                if a[i]==88{s.tileset_id=(if snow{rim::FROZEN}else{rim::OPEN}).into();}s}).collect());
            f.map_id=rim::MAP.into();f.grid_origin=IVec2::new(12,72);
            f.source_regions=vec![crystal_render_api::VisualSourceRegion{map_id:rim::MAP.into(),origin:IVec2::ZERO,size:UVec2::new(156,152)}].into();
            let g=GridGeometry{width:4,height:4,tile_width:8.,tile_height:8.,origin_x:0.,origin_z:0.};
            let cells=f.tiles.iter().collect::<Vec<_>>();let shapes=cells.iter().map(|t|shape_for_source(&t.source)).collect::<Vec<_>>();
            let mut mesh=TerrainMeshData::default();mesh.authored_cells=vec![None;16];
            append(&mut mesh,&cells,&shapes,&g,&f,&[false;16]);
            assert_eq!(mesh.authored_cells.iter().filter(|&&v|v==Some(LABEL)).count(),12);
            assert!(mesh.solid.positions.iter().all(|p|p[0]>=0.&&p[0]<=32.&&p[2]>=0.&&p[2]<=32.&&!(p[0]>=16.&&p[2]<=16.)));
            assert!(!mesh.solid.indices.is_empty());assert_eq!(mesh.solid.colors.iter().any(|&c|c==[0.78,0.86,0.89,1.]),snow);
        }
    }
}
