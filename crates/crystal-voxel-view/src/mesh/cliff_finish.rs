//! Regional finishes on the final cliff faces. Keep each original triangle,
//! supporting plateau, player aperture and registered snow line intact.
use super::{GridGeometry, TerrainMeshData, mountain_flanks::iron_shelves};
use crate::profile::CellShape;
use bevy::prelude::{IVec2, Vec3};
use crystal_render_api::{VisualTile, VisualWorldFrame};

const WEST: &str = "MnR10C00R00";
const EAST: &str = "MnR10C01R00";
fn region(map: &str) -> bool {
    matches!(map, WEST | EAST | "MnDuluth" | "MnBrainerd" | "MnBemidji")
}
fn owner(
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    shapes: &[CellShape],
    g: &GridGeometry,
    p: Vec3,
    wall_like: bool,
) -> Option<Finish> {
    let x = ((p.x - g.origin_x) / g.tile_width).floor() as i32;
    let z = ((p.z - g.origin_z) / g.tile_height).floor() as i32;
    if x < 0 || z < 0 || x >= g.width as i32 || z >= g.height as i32 {
        return None;
    }
    let i = z as usize * g.width + x as usize;
    let t = cells[i];
    let map = frame.scenery_map_at(t.column, t.row);
    let local = frame.scenery_grid_origin_at(t.column, t.row) + IVec2::new(x, z);
    if !region(map) || t.priority { return None; }
    let permanent = super::outdoor_mountains::permanent(&t.source, shapes[i]);
    if matches!(map, "MnDuluth" | "MnBrainerd" | "MnBemidji") {
        // Stone paving continues up to the stair on the WALKABLE part of a
        // block. Its blocked outer half carries the retaining wall. Choose
        // the face from the final geometry and the published walking cells.
        let terrace = if map == "MnDuluth" {
            super::strata::duluth::hill_street(local, &t.source)
        } else {
            super::wooded_terraces::plaza_rim(map, local, &t.source)
        };
        if !permanent || !terrace {
            return None;
        }
        let open = super::outdoor_mountains::walking_surface(
            frame, bevy::prelude::UVec2::new(t.column, t.row),
        );
        // The three pours west of the waterfront stair occupy metatiles
        // (25..=27, 20). Local scenery coordinates have four cells per block.
        let waterfront_wall = map == "MnDuluth"
            && t.source.metatile_id == 0x72
            && (25..=27).contains(&(local.x / 4))
            && local.y / 4 == 20;
        return match (wall_like, open) {
            (true, false) if waterfront_wall => Some(Finish::CastConcrete),
            (true, false) => Some(Finish::RetainingWall),
            (false, true) if t.source.tile_index == 0x3c => Some(Finish::Promenade),
            _ => None,
        };
    }
    if permanent && iron_shelves::site(map, local.to_array(), &t.source) {
        return Some(Finish::IronShelf);
    }
    // Mixed atlas blocks have no standalone mountain archetype, but their
    // already-rendered canyon facet can carry the same real rock finish.
    // Retain exact native identity, blocked quadrant and live support; no
    // new geometry owner, cap or walk datum is created here.
    let mixed = frame.source_map_at(t.column,t.row) == map
        && frame.source_grid_origin_at(t.column,t.row) == frame.scenery_grid_origin_at(t.column,t.row)
        && iron_shelves::mixed_mine_wall_site(map,local.to_array(),&t.source);
    (wall_like
        && frame.terrace_datum.as_ref().is_some_and(|d| !d.walkable_mineral.is_empty())
        && ((permanent && iron_shelves::mine_wall_site(map,local.to_array(),&t.source)) || mixed)
        && !super::outdoor_mountains::walking_surface(frame,bevy::prelude::UVec2::new(x as u32,z as u32)))
    .then_some(Finish::Mine)
}

// Preserve original canyon coordinates and seasonal payload. A disjoint
// negative tag retains mineral projection and the gameplay body aperture.
#[derive(Clone, Copy)]
enum Finish {
    RetainingWall,
    IronShelf,
    Promenade,
    Mine,
    CastConcrete,
}

impl Finish {
    fn mark(self, [u, v]: [f32; 2]) -> [f32; 2] {
        let offset = match self {
            Self::RetainingWall => 100_000.,
            Self::IronShelf => 200_000.,
            Self::Promenade => 300_000.,
            Self::Mine => 400_000.,
            Self::CastConcrete => 500_000.,
        };
        [u - offset, v]
    }
}

pub(super) fn finish(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    shapes: &[CellShape],
    g: &GridGeometry,
) {
    if !region(&frame.map_id) && !frame.source_regions.iter().any(|r| region(&r.map_id)) {
        return;
    }
    if cells.len() != g.width * g.height || shapes.len() != cells.len() {
        return;
    }
    let unit = g.tile_width.min(g.tile_height);
    let surface = &mut mesh.solid;
    // Index order is also the terrain's reveal order. Redirect only
    // selected triangles, without copying the entire city's index buffer.
    for first in (0..surface.indices.len()).step_by(3) {
        let ids = [0, 1, 2].map(|k| surface.indices[first + k] as usize);
        if ids.iter().any(|&i| {
            surface.uvs[i][0] >= -9000. || surface.cutaway_ranges.iter().any(|r| r.contains(&i))
        }) {
            continue;
        }
        let p = ids.map(|i| Vec3::from_array(surface.positions[i]));
        let n = (p[1] - p[0]).cross(p[2] - p[0]).normalize_or_zero();
        let center = (p[0] + p[1] + p[2]) / 3.;
        if n.length_squared() < 0.5 || n.y < -0.20 || center.y <= 0.04 * unit {
            continue;
        }
        let inside = if n.y.abs() < 0.7 {
            center - Vec3::new(n.x, 0., n.z) * unit * 0.18
        } else {
            center
        };
        let wall_like = n.y.abs() < 0.8;
        let Some(finish) = owner(frame, cells, shapes, g, inside, wall_like)
            .or_else(|| owner(frame, cells, shapes, g, center, wall_like))
        else {
            continue;
        };
        // Ordinary canyon or its registered winter counterpart only.
        if ids.iter().any(|&i| {
            let v = surface.uvs[i][1];
            !((-50_000.0..-30_000.0).contains(&v) || (-90_000.0..-70_000.0).contains(&v))
        }) {
            continue;
        }
        for (k, i) in ids.into_iter().enumerate() {
            surface.indices[first + k] = surface.positions.len() as u32;
            surface.positions.push(surface.positions[i]);
            surface.normals.push(surface.normals[i]);
            surface.colors.push(surface.colors[i]);
            surface.uvs.push(finish.mark(surface.uvs[i]));
        }
    }
}

#[cfg(test)]
#[test]
fn mineral_tag_retains_exact_source_phase() {
    for uv in [[-10500., -40000.], [-10500., -80000.]] {
        let tag = Finish::IronShelf.mark(uv);
        assert_eq!(tag, [uv[0] - 200_000., uv[1]]);
        assert_eq!(tag[0] + 200_000., uv[0]);
        assert!(tag[0] < -200_000.);
        let mine = Finish::Mine.mark(uv);
        assert_eq!(mine, [uv[0] - 400_000., uv[1]]);
        assert!(mine[0] < -400_000.);
    }
}

#[cfg(test)]
#[test]
fn native_mixed_mine_wall_material_keeps_grass_stair_floor_and_hop_phases() {
    use crate::mesh::tests::{frame, source_with_tile};
    use bevy::prelude::{IVec2, UVec2};
    // Native private drawings, verified with all four original collision roles.
    // Only the blocked WALL quadrant has the rock finish; the authentic
    // grass, walking floor, staircase and every D7 hop remain untouched.
    let mut wall_count=0;
    let mut other_count=0;
    for (bx,bz,b,art,mask) in [
        (20,4,0xa5,[227,227,242,242,227,227,242,242,227,227,242,242,227,227,242,242],0b1010),
        (20,5,0xa5,[227,227,242,242,227,227,242,242,227,227,242,242,227,227,242,242],0b1010),
        (11,4,0xa7,[240,240,227,227,240,240,227,227,240,240,227,227,240,240,227,227],0b0101),
        (11,5,0xa7,[240,240,227,227,240,240,227,227,240,240,227,227,240,240,227,227],0b0101),
        (12,6,0xa8,[227,227,227,227,227,227,227,227,244,244,244,244,244,244,244,244],0b1100),
        (13,6,0xa8,[227,227,227,227,227,227,227,227,244,244,244,244,244,244,244,244],0b1100),
        (14,6,0xa8,[227,227,227,227,227,227,227,227,244,244,244,244,244,244,244,244],0b1100),
        (15,6,0xa8,[227,227,227,227,227,227,227,227,244,244,244,244,244,244,244,244],0b1100),
        (16,6,0xa6,[241,241,241,241,241,241,241,241,244,244,97,98,244,244,97,98],0b0100),
        (9,7,0xa9,[241,241,242,242,241,241,242,242,241,241,241,241,241,241,241,241],0b0010),
        (12,10,0xd7,[241,241,241,241,241,241,241,241,241,241,241,241,76,76,76,76],0),
    ] {
        for (phase,glyph) in art.into_iter().enumerate() {
            let c=(phase%4) as u8;let r=(phase/4) as u8;
            let pos=[bx*4+c as i32,bz*4+r as i32];
            let mut src=source_with_tile(b,c,r,glyph);src.tileset_id="mn_iron_descent_thaw".into();
            let wall=mask & (1 << (2*(r/2)+c/2)) != 0;
            assert_eq!(iron_shelves::mixed_mine_wall_site(WEST,pos,&src),wall,"{b:x} {phase}");
            if wall {wall_count+=1;} else {other_count+=1;}
            let mut wrong=src.clone();wrong.tile_index^=1;
            assert!(!iron_shelves::mixed_mine_wall_site(WEST,pos,&wrong));
            assert!(!iron_shelves::mixed_mine_wall_site(EAST,pos,&src));
            assert!(!iron_shelves::mixed_mine_wall_site(WEST,[pos[0]+48,pos[1]],&src));
            assert!(!iron_shelves::mine_wall_site(WEST,pos,&src),"no new physical relief owner");
        }
    }
    assert_eq!((wall_count, other_count),(72,104));
    // The authenticated new ridge_steps A6 projection owns the same four
    // lower-left wall phases, without adding physical relief ownership.
    let mut projected_count=0;
    for r in 0..4u8 { for c in 0..4u8 {
        let p=[64+i32::from(c),24+i32::from(r)];
        let src=source_with_tile(0x72,c,r,0x4c);
        let wall = r>=2 && c<2;
        assert_eq!(iron_shelves::mixed_mine_wall_site(WEST,p,&src),wall);
        assert!(!iron_shelves::mine_wall_site(WEST,p,&src));
        assert!(!iron_shelves::mixed_mine_wall_site(WEST,[20+i32::from(c),40+i32::from(r)],&src));
        assert!(!iron_shelves::mixed_mine_wall_site(WEST,[48+i32::from(c),40+i32::from(r)],&src));
        let cap=source_with_tile(0x71,c,r,0x3c);
        assert!(!iron_shelves::mixed_mine_wall_site(WEST,p,&cap));
        let mut tread=source_with_tile(0xa6,c,r,97);
        tread.tileset_id="mn_ridge_tread".into();
        assert!(!iron_shelves::mixed_mine_wall_site(WEST,p,&tread));
        let mut wrong=src.clone();wrong.tile_index=0x3c;
        assert!(!iron_shelves::mixed_mine_wall_site(WEST,p,&wrong));
        wrong=src.clone();wrong.subtile_column^=1;
        assert!(!iron_shelves::mixed_mine_wall_site(WEST,p,&wrong));
        projected_count+=usize::from(iron_shelves::mixed_mine_wall_site(WEST,p,&src));
    }}
    assert_eq!(projected_count,4);
    let mut f=frame(4,4,(0..16).map(|i| {
        let mut s=source_with_tile(0xa8,(i%4)as u8,(i/4)as u8,if i<8{227}else{244});
        s.tileset_id="mn_iron_descent_thaw".into();s
    }).collect());
    f.map_id=WEST.into();f.grid_origin=IVec2::new(48,24);
    f.terrace_datum=Some(std::sync::Arc::new(crystal_render_api::VisualTerraceDatum {
        origin:f.grid_origin,size:UVec2::splat(4),levels:vec![[0.;4];16].into(),
        water_barriers:Default::default(),walkable_mineral:(0..8).map(|i|f.grid_origin+IVec2::new(i%4,i/4)).collect::<Vec<_>>().into(),open_water:None,
    }));
    let g=GridGeometry{width:4,height:4,tile_width:8.,tile_height:8.,origin_x:0.,origin_z:0.};
    let draw=|f:&VisualWorldFrame,original:&TerrainMeshData| {
        let cells=f.tiles.iter().collect::<Vec<_>>();
        let shapes=cells.iter().map(|t|crate::profile::shape_for_source(&t.source)).collect::<Vec<_>>();
        let mut m=original.clone();finish(&mut m,f,&cells,&shapes,&g);m
    };
    for (snow,phase) in [(false,-40_000.),(true,-80_000.)] {
        f.snow_ground=Some(snow);
        let mut original=TerrainMeshData{footing_heights:vec![12.;16],authored_cells:vec![None;16],..Default::default()};
        for (p,n) in [
            ([[0.,0.,16.],[0.,0.,24.],[0.,16.,24.],[0.,16.,16.]],[-1.,0.,0.]),
            ([[0.,0.,0.],[0.,0.,8.],[0.,16.,8.],[0.,16.,0.]],[-1.,0.,0.]),
            ([[0.,16.,16.],[0.,16.,24.],[8.,16.,24.],[8.,16.,16.]],[0.,1.,0.]),
        ] {
            super::append_quad_colors(&mut original.solid,p,n,[[-10_500.,phase];4],[[0.35,0.245,0.12,1.];4]);
        }
        let after=draw(&f,&original);
        assert_eq!(after.footing_heights,original.footing_heights);
        assert_eq!(after.authored_cells,original.authored_cells);
        assert_eq!(after.solid.indices.len(),original.solid.indices.len());
        for (j,(&a,&b)) in original.solid.indices.iter().zip(&after.solid.indices).enumerate() {
            let (a,b)=(a as usize,b as usize);
            assert_eq!(after.solid.positions[b],original.solid.positions[a]);
            assert_eq!(after.solid.normals[b],original.solid.normals[a]);
            assert_eq!(after.solid.colors[b],original.solid.colors[a]);
            assert_eq!(after.solid.uvs[b],if j<6{Finish::Mine.mark(original.solid.uvs[a])}else{original.solid.uvs[a]});
        }
        let mut no_datum=f.clone();no_datum.terrace_datum=None;
        assert_eq!(draw(&no_datum,&original).solid,original.solid);
        let mut walk=f.clone();let origin=walk.grid_origin;
        std::sync::Arc::make_mut(walk.terrace_datum.as_mut().unwrap()).walkable_mineral=(0..16).map(|i|origin+IVec2::new(i%4,i/4)).collect::<Vec<_>>().into();
        assert_eq!(draw(&walk,&original).solid,original.solid);
    }
}

#[cfg(test)]
#[test]
fn mine_wall_strata_tags_only_original_blocked_faces_in_both_seasons() {
    use crate::mesh::tests::{frame, source_with_tile};
    use bevy::prelude::{IVec2, UVec2};
    let mut f = frame(
        4,
        4,
        (0..16)
            .map(|i| {
                source_with_tile(
                    0x72,
                    (i % 4) as u8,
                    (i / 4) as u8,
                    if i / 4 < 2 { 60 } else { 76 },
                )
            })
            .collect(),
    );
    f.map_id = WEST.into();
    f.grid_origin = IVec2::new(76, 32);
    // Native $a0 donor $72 at block (19,8), original upper two rows
    // FLOOR and lower two WALL. No new cap or actor height is admitted.
    f.terrace_datum = Some(std::sync::Arc::new(
        crystal_render_api::VisualTerraceDatum {
            origin: f.grid_origin,
            size: UVec2::new(4, 4),
            levels: vec![[0.; 4]; 16].into(),
            water_barriers: Default::default(),
            walkable_mineral: (0..8)
                .map(|i| f.grid_origin + IVec2::new(i % 4, i / 4))
                .collect::<Vec<_>>()
                .into(),
            open_water: None,
        },
    ));
    let g = GridGeometry {
        width: 4,
        height: 4,
        tile_width: 8.,
        tile_height: 8.,
        origin_x: 0.,
        origin_z: 0.,
    };
    let draw = |frame: &VisualWorldFrame, original: &TerrainMeshData| {
        let cells = frame.tiles.iter().collect::<Vec<_>>();
        let shapes = cells
            .iter()
            .map(|t| crate::profile::shape_for_source(&t.source))
            .collect::<Vec<_>>();
        let mut m = original.clone();
        finish(&mut m, frame, &cells, &shapes, &g);
        m
    };
    for (snow, phase) in [(false, -40_000.), (true, -80_000.)] {
        f.snow_ground = Some(snow);
        let mut original = TerrainMeshData {
            footing_heights: vec![16.; 16],
            authored_cells: vec![None; 16],
            ..Default::default()
        };
        for (p, n) in [
            (
                [[0., 0., 16.], [0., 0., 24.], [0., 16., 24.], [0., 16., 16.]],
                [-1., 0., 0.],
            ),
            (
                [[0., 16., 0.], [0., 16., 8.], [8., 16., 8.], [8., 16., 0.]],
                [0., 1., 0.],
            ),
            (
                [
                    [0., 16., 16.],
                    [0., 16., 24.],
                    [8., 16., 24.],
                    [8., 16., 16.],
                ],
                [0., 1., 0.],
            ),
        ] {
            super::append_quad_colors(
                &mut original.solid,
                p,
                n,
                [[-10_500., phase]; 4],
                [[0.35, 0.245, 0.12, 1.]; 4],
            );
        }
        let finished = draw(&f, &original);
        assert_eq!(finished.footing_heights, original.footing_heights);
        assert_eq!(finished.authored_cells, original.authored_cells);
        assert_eq!(finished.solid.indices.len(), original.solid.indices.len());
        for (count, (&before, &after)) in original
            .solid
            .indices
            .iter()
            .zip(&finished.solid.indices)
            .enumerate()
        {
            let (before, after) = (before as usize, after as usize);
            assert_eq!(
                original.solid.positions[before],
                finished.solid.positions[after]
            );
            assert_eq!(
                original.solid.normals[before],
                finished.solid.normals[after]
            );
            assert_eq!(original.solid.colors[before], finished.solid.colors[after]);
            assert_eq!(
                finished.solid.uvs[after],
                if count < 6 {
                    Finish::Mine.mark(original.solid.uvs[before])
                } else {
                    original.solid.uvs[before]
                }
            );
        }
        let mut no_datum = f.clone();
        no_datum.terrace_datum = None;
        assert_eq!(draw(&no_datum, &original).solid, original.solid);
        let mut wrong = f.clone();
        wrong.tiles[8..12]
            .iter_mut()
            .for_each(|t| t.source.tile_index = 0xff);
        assert_eq!(draw(&wrong, &original).solid, original.solid);
        // A repacked map may retain the old pixels but grant new walking
        // permission. The authenticated live support list takes precedence.
        let mut walk = f.clone();
        let origin = walk.grid_origin;
        let datum = std::sync::Arc::make_mut(walk.terrace_datum.as_mut().unwrap());
        datum.walkable_mineral = (0..16)
            .map(|i| origin + IVec2::new(i % 4, i / 4))
            .collect::<Vec<_>>()
            .into();
        assert_eq!(draw(&walk, &original).solid, original.solid);
    }
}

#[cfg(test)]
#[test]
fn exact_native_shelf_finish_preserves_source_ownership_and_actor_feet() {
    use crate::mesh::tests::{frame, source_with_tile};
    let mut f = frame(
        4,
        4,
        (0..16)
            .map(|i| source_with_tile(0x71, (i % 4) as u8, (i / 4) as u8, 60))
            .collect(),
    );
    f.map_id = EAST.into();
    f.grid_origin = IVec2::new(4, 36);
    let g = GridGeometry {
        width: 4,
        height: 4,
        tile_width: 8.,
        tile_height: 8.,
        origin_x: 0.,
        origin_z: 0.,
    };
    let mut original = TerrainMeshData {
        footing_heights: vec![16.; 16],
        authored_cells: vec![None; 16],
        ..Default::default()
    };
    for (p, n) in [
        (
            [[0., 0., 0.], [0., 0., 8.], [0., 16., 8.], [0., 16., 0.]],
            [-1., 0., 0.],
        ),
        (
            [[0., 16., 0.], [0., 16., 8.], [8., 16., 8.], [8., 16., 0.]],
            [0., 1., 0.],
        ),
    ] {
        super::append_quad_colors(
            &mut original.solid,
            p,
            n,
            [[-10500., -40000.]; 4],
            [[0.35, 0.245, 0.12, 1.]; 4],
        );
    }
    let original_positions = original.solid.positions.clone();
    let draw = |view: &VisualWorldFrame| {
        let cells = view.tiles.iter().collect::<Vec<_>>();
        let shapes = cells
            .iter()
            .map(|t| crate::profile::shape_for_source(&t.source))
            .collect::<Vec<_>>();
        let mut m = original.clone();
        finish(&mut m, view, &cells, &shapes, &g);
        m
    };
    f.snow_ground = Some(false);
    let clear = draw(&f);
    f.snow_ground = Some(true);
    let snow = draw(&f);
    assert_eq!(clear.footing_heights, original.footing_heights);
    assert_eq!(snow.footing_heights, original.footing_heights);
    assert_eq!(clear.authored_cells, original.authored_cells);
    assert_eq!(clear.solid.positions, snow.solid.positions);
    assert_eq!(clear.solid.indices, snow.solid.indices);
    assert_eq!(clear.solid.colors, snow.solid.colors);
    assert_eq!(clear.solid.uvs, snow.solid.uvs);
    assert_eq!(
        clear.solid.positions[..original_positions.len()],
        original_positions
    );
    assert_eq!(clear.solid.indices.len(), original.solid.indices.len());
    for (old, new) in original.solid.indices.iter().zip(&clear.solid.indices) {
        assert_eq!(
            original.solid.positions[*old as usize],
            clear.solid.positions[*new as usize]
        );
        assert_eq!(
            original.solid.normals[*old as usize],
            clear.solid.normals[*new as usize]
        );
        assert_eq!(
            original.solid.colors[*old as usize],
            clear.solid.colors[*new as usize]
        );
        assert_eq!(
            clear.solid.uvs[*new as usize],
            Finish::IronShelf.mark(original.solid.uvs[*old as usize])
        );
    }
    assert!(clear.solid.positions.iter().all(|p| p[0] >= 0.
        && p[1] >= 0.
        && p[1] <= 16.
        && p[2] >= 0.
        && p[2] <= 8.));
    f.tiles.iter_mut().for_each(|t| t.source.tile_index = 0xff);
    let changed = draw(&f);
    assert_eq!(changed.solid, original.solid);
}
