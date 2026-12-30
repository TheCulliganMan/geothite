use super::{GridGeometry, SurfaceMeshData, TerrainMeshData, append_quad_colors};
use crate::profile::CellShape;
use bevy::prelude::IVec2;
use crystal_render_api::{VisualTile, VisualWorldFrame};

#[path = "prairie_rails.rs"]
mod rails;

/// Board runs on Shiner Lake and the prairie river, including the crossing
/// that spans the source-map seam. Exclude the animated water half.
pub(crate) fn deck_position(map: &str, p: IVec2, block: u16, glyph: u16) -> Option<IVec2> {
    let (bx, bz) = (p.x.div_euclid(4), p.y.div_euclid(4));
    if map == "MnR15C00R00" && bz == 7 && (68..82).contains(&p.x) {
        // The native pier has two repeated middle planking blocks, then
        // two floor timber columns on the third drawing. Never consume
        // the original x82 sill or x83 approach. The prior linear block
        // arithmetic dropped the second $8c and the $8d plank end.
        let expected = match bx { 17 => 0x8b, 18 | 19 => 0x8c, 20 => 0x8d, _ => return None };
        let board = crystal_core::northstar::shiner::dock(block)?;
        let i = p.y.rem_euclid(4) * 4 + p.x.rem_euclid(4);
        return (block == expected && glyph == u16::from(board[i as usize]))
            .then_some(p - IVec2::new(68, 28));
    }
    let (first, row, ox, oz, carry) = match map {
        // Actual d4 native trainer Lyle stands on the optional pier, not
        // the longer crossing. C7/C8 share the board glyphs but have
        // WATER + ordinary FLOOR quadrants, rather than bridge permissions.
        "MnR16C00R00" if (6..=9).contains(&bx) && (7..=8).contains(&bz) => {
            (0xc7, bz - 7, 24, 30, 0)
        }
        "MnR16C00R00" if (5..=12).contains(&bx) && (11..=12).contains(&bz) => {
            (0xca, bz - 11, 20, 46, 0)
        }
        "MnR16C00R00" if bx == 31 && (14..=15).contains(&bz) => (0xca, bz - 14, 124, 58, 0),
        "MnR16C01R00" if bx == 0 && (14..=15).contains(&bz) => (0xca, bz - 14, 0, 58, 4),
        _ => return None,
    };
    if block != first + row as u16 {
        return None;
    }
    let x = p.x.rem_euclid(4);
    let y = p.y.rem_euclid(4);
    let expected = match (row, y) {
        (0, 2) => 215,
        (0, 3) => 211 + x as u16,
        (1, 0) => 219 + (x % 2) as u16,
        (1, 1) => 217,
        _ => return None,
    };
    (glyph == expected).then_some(IVec2::new(p.x - ox + carry, p.y - oz))
}

fn top(mesh: &mut SurfaceMeshData, b: [f32; 4], y: f32, c: [f32; 4], uv: [[f32; 2]; 4]) {
    let [w, e, n, s] = b;
    append_quad_colors(
        mesh,
        [[w, y, n], [w, y, s], [e, y, s], [e, y, n]],
        [0., 1., 0.],
        uv,
        [c; 4],
    );
}

/// Three boards per source square. Each spans the four cells between
/// stringers. Keep the grain in deck coordinates even on a distant map
/// row. Thin joints are integrated over the pixel footprint in the shader.
pub(super) fn cell(mesh: &mut SurfaceMeshData, b: [f32; 4], p: IVec2, snow: bool) {
    let [w, e, n, s] = b;
    let wood = if snow { [0.69, 0.76, 0.79] } else { [0.49, 0.326, 0.181] };
    let along = crate::scenery_finish::DECK_TIMBER_BASE + p.y.rem_euclid(4) as f32 * 2.1;
    for i in 0..3 {
        let course = p.x * 3 + i;
        let age = 0.84 + 0.017 * (course * 37).rem_euclid(17) as f32;
        let color = [wood[0] * age, wood[1] * age, wood[2] * age, 1.];
        let across = course.rem_euclid(42) as f32 / 3.;
        let a = w + (e - w) * i as f32 / 3.;
        let d = w + (e - w) * (i + 1) as f32 / 3.;
        let uv = [[0., 0.], [0., 1.], [1., 1.], [1., 0.]]
            .map(|[x, z]| [across + x / 3., along + z * 2.1]);
        top(mesh, [a, d, n, s], 0., color, uv);
    }
}

pub(super) fn append(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    t: &VisualTile,
    g: &GridGeometry,
    index: usize,
    shape: CellShape,
) -> bool {
    if mesh.authored_cells[index].is_some()
        || !matches!(shape, CellShape::Flat | CellShape::PlaneAt { height: 0. })
    {
        return false;
    }
    let map = frame.scenery_map_at(t.column, t.row);
    let shiner = map == "MnR15C00R00";
    if shiner && (t.priority || t.animation_frames.is_some()
        || frame.source_map_at(t.column,t.row)!=map
        || frame.source_grid_origin_at(t.column,t.row)!=frame.scenery_grid_origin_at(t.column,t.row)) {
        return false;
    }
    let bank = if shiner { "mn_shiner_narrows" } else { "mn_prairie_headwaters" };
    if t.source.tileset_id.as_ref() != bank {
        return false;
    }
    let p =
        frame.scenery_grid_origin_at(t.column, t.row) + IVec2::new(t.column as i32, t.row as i32);
    let src = &t.source;
    if src.subtile_column != p.x.rem_euclid(4) as u8 || src.subtile_row != p.y.rem_euclid(4) as u8 {
        return false;
    }
    let Some(deck) = deck_position(map, p, src.metatile_id, src.tile_index) else {
        return false;
    };
    let winter = crate::minnesota::frame_snow_cover(frame, map, [p.x as f32, p.y as f32]) >= 0.5;
    let bounds = g.bounds(index % g.width, index / g.width).into();
    cell(&mut mesh.solid, bounds, deck, winter);
    if matches!(src.metatile_id, 0xca | 0xcb) && matches!(deck.y, 0 | 3) {
        // The source split leaves the neighboring river tile intact.
        // Keep a mismatched or clipped panel free of projecting geometry.
        let neighbor = if deck.y == 0 {
            index.checked_sub(g.width)
        } else {
            index.checked_add(g.width)
        };
        if let Some(edge) = neighbor.and_then(|i| frame.tiles.get(i))
            && frame.scenery_map_at(edge.column, edge.row) == map
            && edge.source.tileset_id.as_ref() == "johto"
            && edge.source.metatile_id == 0x35
            && edge.source.tile_index == 0x14
            && edge.source.subtile_column == src.subtile_column
            && edge.source.subtile_row == if deck.y == 0 { 1 } else { 2 }
        {
            rails::append(&mut mesh.solid, bounds, deck, p.y < 58, winter);
        }
    }
    mesh.authored_cells[index] = Some(if shiner {
        "northstar/shiner-fishing-pier"
    } else if matches!(src.metatile_id, 0xc7 | 0xc8) {
        "northstar/prairie-fishing-pier"
    } else {
        "northstar/prairie-timber-deck"
    });
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn original_shiner_pier_repeated_middle_and_land_end_exclude_sill_and_approach() {
        use crate::mesh::tests::{frame, source_with_tile};
        let map = "MnR15C00R00";
        let g=GridGeometry {width:1,height:1,tile_width:8.,tile_height:8.,origin_x:0.,origin_z:0.};
        let mut totals=[0usize;4];
        for x in 68..84 { for z in 28..32 {
            let slot=(x/4-17) as usize;
            let block=[0x8b,0x8c,0x8c,0x8d][slot];
            let c=(x%4) as u8; let r=(z%4) as u8;
            let glyph=u16::from(crystal_core::northstar::shiner::dock(block).unwrap()[usize::from(r)*4+usize::from(c)]);
            let p=IVec2::new(x,z);
            let expected=x<82;
            assert_eq!(deck_position(map,p,block,glyph),expected.then_some(p-IVec2::new(68,28)));
            assert_eq!(deck_position(map,p,block,glyph^1),None);
            assert_eq!(deck_position("MnR16C00R00",p,block,glyph),None);
            let mut src=source_with_tile(block,c,r,glyph);
            src.tileset_id="mn_shiner_narrows".into();
            let mut f=frame(1,1,vec![src]); f.map_id=map.into(); f.grid_origin=p; f.snow_ground=Some(false);
            let build=|f:&VisualWorldFrame, shape:CellShape| {
                let mut m=TerrainMeshData {authored_cells:vec![None],footing_heights:vec![0.],..Default::default()};
                let result=append(&mut m,f,&f.tiles[0],&g,0,shape);
                assert_eq!(m.footing_heights,vec![0.]);
                (result,m)
            };
            let (replaced,clear)=build(&f,CellShape::Flat);
            assert_eq!(replaced,expected);
            if expected {
                totals[slot]+=1;
                assert_eq!(clear.authored_cells,vec![Some("northstar/shiner-fishing-pier")]);
                assert!(clear.solid.positions.iter().all(|p| p[1]==0.));
                f.snow_ground=Some(true);
                let (yes,snow)=build(&f,CellShape::Flat);
                assert!(yes); assert_eq!(snow.solid.positions,clear.solid.positions);
                assert_ne!(snow.solid.colors,clear.solid.colors);
                f.tiles[0].priority=true;
                assert!(!build(&f,CellShape::Flat).0);
                f.tiles[0].priority=false;
                assert!(!build(&f,CellShape::ShoreBand).0);
            } else {
                assert!(clear.solid.positions.is_empty());
                assert_eq!(glyph,if x==82 {109} else if z==30 {57} else {35});
            }
        }}
        assert_eq!(totals,[16,16,16,8]);
        assert_eq!(deck_position(map,IVec2::new(76,28),0x8d,100),None);
        assert_eq!(deck_position(map,IVec2::new(80,28),0x8c,100),None);
    }
    #[test]
    fn prairie_native_blooms_have_exact_floor_phases_and_volume() {
        use crate::mesh::tests::{frame, source_with_tile};
        let mut sources = Vec::new();
        for z in 0..4 {
            for x in 0..4 {
                let flower = matches!((x, z), (1, 1) | (3, 1) | (0, 2) | (2, 2));
                let mut s = source_with_tile(4, x, z, if flower { 3 } else { 5 });
                s.tileset_id = "mn_prairie_headwaters".into();
                assert_eq!(crate::flower::flower_shape(&s).is_some(), flower);
                sources.push(s);
            }
        }
        let mut f = frame(4, 4, sources);
        f.map_id = "MnR16C00R00".into();
        let g = GridGeometry {
            width: 4,
            height: 4,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let mut model = SurfaceMeshData::default();
        assert!(super::super::minnesota_gardens::animated_flower(
            &mut model,
            &f,
            &f.tiles[5],
            &g,
            0.
        ));
        assert!(model.positions.iter().any(|p| p[1] > 0.25));
        assert!(
            model
                .positions
                .iter()
                .all(|p| p[0] >= 8. && p[0] <= 16. && p[2] >= 8. && p[2] <= 16.)
        );
        assert!(model.uvs.iter().all(|uv| uv[0] == 86000.));
        assert!(!super::super::minnesota_gardens::animated_flower(
            &mut model,
            &f,
            &f.tiles[0],
            &g,
            0.
        ));
    }
    #[test]
    fn witnessed_lyle_pier_uses_c7_c8_and_excludes_every_wet_cell() {
        let mut found = 0;
        for z in 28..36 {
            for x in 24..40 {
                let row = (z - 28) / 4;
                let sub = z % 4;
                let glyph = match (row, sub) {
                    (0, 2) => 215,
                    (0, 3) => 211 + x % 4,
                    (1, 0) => 219 + x % 2,
                    (1, 1) => 217,
                    _ => 20,
                };
                let got = deck_position(
                    "MnR16C00R00",
                    IVec2::new(x, z),
                    0xc7 + row as u16,
                    glyph as u16,
                );
                assert_eq!(got.is_some(), (30..34).contains(&z));
                found += usize::from(got.is_some());
            }
        }
        assert_eq!(found, 64);
        assert_eq!(
            deck_position("MnR16C00R00", IVec2::new(24, 32), 0xc8, 219),
            Some(IVec2::new(0, 2))
        );
        assert!(deck_position("MnR16C00R00", IVec2::new(24, 32), 0xcb, 219).is_none());
    }
    #[test]
    fn prairie_bridge_preserves_native_deck_and_water_halves_across_seam() {
        for x in 20..52 {
            for z in 44..52 {
                let row = (z - 44) / 4;
                let sub = z % 4;
                let glyph = match (row, sub) {
                    (0, 2) => 215,
                    (0, 3) => 211 + x % 4,
                    (1, 0) => 219 + x % 2,
                    (1, 1) => 217,
                    _ => 20,
                };
                let got = deck_position(
                    "MnR16C00R00",
                    IVec2::new(x, z),
                    0xca + row as u16,
                    glyph as u16,
                );
                assert_eq!(got.is_some(), (46..50).contains(&z));
            }
        }
        assert_eq!(
            deck_position("MnR16C00R00", IVec2::new(127, 58), 0xca, 215),
            Some(IVec2::new(3, 0))
        );
        assert_eq!(
            deck_position("MnR16C01R00", IVec2::new(0, 58), 0xca, 215),
            Some(IVec2::new(4, 0))
        );
        assert!(deck_position("MnR16C00R00", IVec2::new(20, 46), 0xca, 211).is_none());
        assert!(deck_position("MnR16C00R00", IVec2::new(16, 46), 0xca, 215).is_none());
        for snow in [false, true] {
            let mut mesh = SurfaceMeshData::default();
            cell(&mut mesh, [0., 8., 0., 8.], IVec2::new(3, 1), snow);
            assert!(mesh.positions.iter().all(|p| p[0] >= 0.
                && p[0] <= 8.
                && p[1] == 0.
                && p[2] >= 0.
                && p[2] <= 8.));
            let mut area = 0.;
            for face in mesh.indices.chunks_exact(3) {
                let a = bevy::prelude::Vec3::from_array(mesh.positions[face[0] as usize]);
                let b = bevy::prelude::Vec3::from_array(mesh.positions[face[1] as usize]);
                let c = bevy::prelude::Vec3::from_array(mesh.positions[face[2] as usize]);
                area += (b - a).cross(c - a).length() * 0.5;
            }
            assert!((area - 64.).abs() < 0.001);
        }
    }
}
