//! Exact physical owner of the compiled Leech and mounted Itasca erratics.
use super::*;
use bevy::prelude::IVec2;
use crystal_core::northstar::leech_erratic as source;
#[path="leech_erratic_art.rs"]
mod art;
pub(super) use art::Erratic;
const LABEL:&str="northstar/leech-island-erratic";
const ITASCA_LABEL:&str="northstar/itasca-glacial-erratic";

pub(super) fn append(mesh:&mut TerrainMeshData,frame:&VisualWorldFrame,cells:&[&VisualTile],g:&GridGeometry,claimed:&mut[bool]){
    for (map,origin) in source::SITES {
        append_site(mesh,frame,cells,g,claimed,map,origin);
    }
}
fn append_site(mesh:&mut TerrainMeshData,frame:&VisualWorldFrame,cells:&[&VisualTile],g:&GridGeometry,claimed:&mut[bool],map:&str,origin:[i32;2]){
    let local=|t:&VisualTile|frame.scenery_grid_origin_at(t.column,t.row)+IVec2::new(t.column as i32,t.row as i32);
    let Some(tile)=cells.iter().find(|t|frame.scenery_map_at(t.column,t.row)==map&&local(t).to_array()==origin)else{return;};
    let (l,t)=(tile.column as usize,tile.row as usize);
    if l+4>g.width||t+4>g.height{return;}
    let base=mesh.footing_heights[t*g.width+l];
    for y in 0..4{for x in 0..4{
        let i=(t+y)*g.width+l+x;let a=cells[i];let s=&a.source;let q=local(a);
        if claimed[i]||mesh.authored_cells[i].is_some()
            ||(mesh.footing_heights[i]-base).abs()>0.001
            ||!source::capture(frame.scenery_map_at(a.column,a.row),&s.tileset_id,q.x,q.y,s.metatile_id,
                usize::from(s.subtile_column),usize::from(s.subtile_row),s.tile_index)
        {return;}
    }}
    let Some(stone) = art::Erratic::for_origin(origin) else { return };
    stamp(&mut mesh.solid, frame, g, [l, t], map, origin, &stone, base);
    for y in t..t+4{claimed[y*g.width+l..y*g.width+l+4].fill(true);}
    mark_authored_rect(mesh,g,[l,t,4,4],if map=="MnLakeItasca"{ITASCA_LABEL}else{LABEL});
}

// Draw the ground through to the irregular toe. The same metatile
// controls the grass, snow cover and actor footing at all four corners.
pub(super) fn stamp(
    out: &mut SurfaceMeshData,
    frame: &VisualWorldFrame,
    g: &GridGeometry,
    [l, t]: [usize; 2],
    map: &str,
    origin: [i32; 2],
    stone: &Erratic,
    base: f32,
) {
    let (west, _, _, _) = g.bounds(l, t);
    let (_, _, _, south) = g.bounds(l, t + 3);
    let snow = crate::minnesota::frame_snow_cover(frame, map, origin.map(|v| v as f32 + 2.)) >= 0.5;
    for y in 0..4 {
        for x in 0..4 {
            let (w, e, n, s) = g.bounds(l + x, t + y);
            let at = [[0, 0], [0, 1], [1, 1], [1, 0]].map(|[dx, dy]| [
                (origin[0] + x as i32 + dx) as f32,
                (origin[1] + y as i32 + dy) as f32,
            ]);
            append_quad_colors(
                out,
                [[w, base, n], [w, base, s], [e, base, s], [e, base, n]],
                [0., 1., 0.],
                at.map(|[u, v]| [66_000. + u, -90_000. + v]),
                at.map(|p| {
                    let mut color = new_bark::regional_lawn_vertex(map, frame.snow_ground, p);
                    let distance = (p[0] - origin[0] as f32 - 2.).hypot(p[1] - origin[1] as f32 - 2.);
                    let shade = 1. - 0.42 * (2. - distance).clamp(0., 1.);
                    for channel in &mut color[..3] {
                        *channel *= shade;
                    }
                    color
                }),
            );
        }
    }
    stone.place(out, Vec3::new(west, base, south), housewares::unit(g), snow);
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn all_three_runtime_itasca_sites_claim_their_complete_source_only(){
        use crate::mesh::tests as fixture;
        for [x,y] in source::ITASCA_ORIGINS {
            let src=source::RECIPE.into_iter().enumerate().map(|(i,g)|{
                let mut s=fixture::source_with_tile(0x86,(i%4)as u8,(i/4)as u8,g);
                s.tileset_id="mn_headwaters".into();s
            }).collect();
            let mut f=fixture::frame(4,4,src);f.map_id="MnLakeItasca".into();f.grid_origin=IVec2::new(x,y);
            let g=GridGeometry{width:4,height:4,tile_width:1.,tile_height:1.,origin_x:0.,origin_z:0.};
            let build=|f:&VisualWorldFrame|{
                let mut mesh=TerrainMeshData{authored_cells:vec![None;16],footing_heights:vec![0.;16],..Default::default()};
                let mut claimed=vec![false;16];
                append(&mut mesh,f,&f.tiles.iter().collect::<Vec<_>>(),&g,&mut claimed);(mesh,claimed)
            };
            f.snow_ground=Some(false);let(clear,c)=build(&f);assert!(c.iter().all(|v|*v));
            f.snow_ground=Some(true);let(snow,c)=build(&f);assert!(c.iter().all(|v|*v));
            assert!(snow.authored_cells.iter().all(|v|*v==Some(ITASCA_LABEL)));
            assert_eq!(snow.footing_heights,clear.footing_heights);
            assert!(snow.solid.positions.len()>clear.solid.positions.len()&&snow.solid.colors.contains(&art::SNOW));
            f.tiles[0].source.metatile_id=0x02;
            let(wrong,c)=build(&f);assert!(c.iter().all(|v|!*v));assert!(wrong.solid.positions.is_empty());
        }
    }
    #[test]fn authentic_rock_claims_only_its_16_native_cells_and_keeps_footing(){
        use crate::mesh::tests as fixture;
        let src=source::RECIPE.into_iter().enumerate().map(|(i,g)|{
            let mut s=fixture::source_with_tile(0x86,(i%4)as u8,(i/4)as u8,g);
            s.tileset_id="mn_headwaters".into();s
        }).collect();
        let mut f=fixture::frame(4,4,src);f.map_id="MnLeechLake".into();f.grid_origin=IVec2::new(100,60);
        let g=GridGeometry{width:4,height:4,tile_width:1.,tile_height:1.,origin_x:0.,origin_z:0.};
        let build=|f:&VisualWorldFrame|{
            let mut mesh=TerrainMeshData{authored_cells:vec![None;16],footing_heights:vec![0.;16],..Default::default()};
            let mut claimed=vec![false;16];
            append(&mut mesh,f,&f.tiles.iter().collect::<Vec<_>>(),&g,&mut claimed);
            (mesh,claimed)
        };
        f.snow_ground=Some(false);let (clear,claims)=build(&f);assert!(claims.iter().all(|v|*v));
        f.snow_ground=Some(true);let (snow,claims)=build(&f);assert!(claims.iter().all(|v|*v));
        assert_eq!(clear.footing_heights,snow.footing_heights);assert_eq!(snow.footing_heights,[0.;16]);
        assert!(snow.solid.positions.len()>clear.solid.positions.len());
        assert!(snow.solid.colors.contains(&art::SNOW));
        assert!(snow.authored_cells.iter().all(|v|*v==Some(LABEL)));
        f.tiles[9].source.tile_index=5;
        let (wrong,claims)=build(&f);assert!(claims.iter().all(|v|!*v));assert!(wrong.solid.positions.is_empty());
    }
}
