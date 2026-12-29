//! Admit the clock shop only at its exact southern Winona warp.
use crystal_core::northstar::winona_lots::{self, MART_ORIGIN};

use super::*;
use crate::mesh::housewares::{self, Prop, Suite};

const MAP: &str = "MnWinona";

fn parts(snow: bool) -> [Prop; 5] {
    let season = if snow { "BluffshopSnow" } else { "BluffshopBloom" };
    [
        Prop::new(Suite::Bluffshop, "Bluffshop", [0.; 3]),
        Prop::new(Suite::Bluffshop, season, [0.; 3]),
        Prop::new(Suite::Bluffshop, "MarketDial", [14.56, 39.84, -2.821]),
        Prop::new(Suite::Provisions, "storeHarvest", [40.057, 5.357, -4.982]).turned(-0.086, 0.593),
        Prop::new(Suite::Provisions, "storePreserves", [48.37, 5.359, -5.892]).turned(0.087, 0.647),
    ]
}

fn plot(frame: &VisualWorldFrame, cells: &[&VisualTile], g: &GridGeometry) -> Option<[usize; 2]> {
    let t = cells.iter().find(|t| {
        let p = frame.scenery_grid_origin_at(t.column, t.row);
        frame.scenery_map_at(t.column, t.row) == MAP
            && [p.x + t.column as i32, p.y + t.row as i32] == MART_ORIGIN
    })?;
    let (l, t) = (t.column as usize, t.row as usize);
    if l + 8 > g.width
        || t + 8 > g.height
        || ![true, false].into_iter().all(|snow| parts(snow).iter().all(Prop::ready))
    {
        return None;
    }
    (0..8)
        .all(|y| {
            (0..8).all(|x| {
                let t = cells[(t + y) * g.width + l + x];
                let s = &t.source;
                let o = frame.scenery_grid_origin_at(t.column, t.row);
                frame.scenery_map_at(t.column, t.row) == MAP
                    && o.x + t.column as i32 == MART_ORIGIN[0] + x as i32
                    && o.y + t.row as i32 == MART_ORIGIN[1] + y as i32
                    && s.tileset_id.as_ref() == winona_lots::BANK
                    && winona_lots::mart(x, y) == Some((s.metatile_id, s.tile_index))
                    && s.subtile_column as usize == x % 4
                    && s.subtile_row as usize == y % 4
            })
        })
        .then_some([l, t])
}
pub(super) fn reserve(
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    g: &GridGeometry,
    reserved: &mut [bool],
) {
    let Some([l, t]) = plot(frame, cells, g) else {
        return;
    };
    if (0..8).any(|y| (0..8).any(|x| reserved[(t + y) * g.width + l + x])) {
        return;
    }
    for y in t..t + 8 {
        reserved[y * g.width + l..y * g.width + l + 8].fill(true);
    }
}
pub(super) fn append(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    g: &GridGeometry,
    claimed: &mut [bool],
) {
    let Some([l, t]) = plot(frame, cells, g) else {
        return;
    };
    if (0..8).any(|y| {
        (0..8).any(|x| {
            let i = (t + y) * g.width + l + x;
            claimed[i] || mesh.authored_cells.get(i).is_some_and(Option::is_some)
        })
    }) {
        return;
    }
    let (west, _, north, _) = g.bounds(l, t);
    let (_, east, _, south) = g.bounds(l + 7, t + 7);
    let snow = crate::minnesota::frame_snow_cover(frame, MAP, [14., 46.]) >= 0.5;
    super::super::append_solid_quad(
        &mut mesh.solid,
        [[west, 0., north], [west, 0., south], [east, 0., south], [east, 0., north]],
        [0., 1., 0.],
        if snow { [0.83, 0.89, 0.93, 1.] } else { [0.4, 0.38, 0.32, 1.] },
    );
    let start = mesh.solid.positions.len();
    shell(&mut mesh.solid, g, Vec3::new(west, 0., south), snow);
    let range = start..mesh.solid.positions.len();
    mesh.coverage_fade_ranges.push(range.clone());
    mesh.solid.cutaway_ranges.push(range.clone());
    mesh.depth_coverage_solid_ranges.push(range.clone());
    let (x, _, z, _) = g.bounds(l + 3, t + 7);
    mesh.rigid_buildings
        .push(super::super::rigid_buildings::Building {
            vertices: range,
            doorway: Vec2::new(x, z),
        });
    for y in t..t + 8 {
        claimed[y * g.width + l..y * g.width + l + 8].fill(true);
    }
    super::super::mark_authored_rect(mesh, g, [l, t, 8, 8], "northstar/winona-mart");
}

fn shell(out: &mut SurfaceMeshData, grid: &GridGeometry, anchor: Vec3, snow: bool) {
    let unit = housewares::unit(grid);
    for part in parts(snow) {
        part.install(out, anchor, unit);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shell_stays_inside_authentic_plot() {
        let g = GridGeometry {
            width: 8,
            height: 8,
            tile_width: 1.,
            tile_height: 1.,
            origin_x: 0.,
            origin_z: 0.,
        };
        for snow in [false, true] {
            let mut o = SurfaceMeshData::default();
            shell(&mut o, &g, Vec3::new(0., 0., 8.), snow);
            assert!(o.positions.iter().all(|p| p[0] >= 0.
                && p[0] <= 8.
                && p[1] >= 0.
                && p[1] < 6.5
                && p[2] >= 0.
                && p[2] <= 8.));
            assert!(o.normals.iter().flatten().all(|p| p.is_finite()));
        }
    }
    #[test]
    fn complete_native_glyphs_claim_only_this_address() {
        use crate::mesh::tests as fixture;
        let mut ss = vec![];
        for y in 0..8 {
            for x in 0..8 {
                let (b, v) = winona_lots::mart(x, y).expect("inside the Mart");
                let mut s = fixture::source_with_tile(b, (x % 4) as u8, (y % 4) as u8, v);
                s.tileset_id = "johto_glacier_rail".into();
                ss.push(s);
            }
        }
        let mut f = fixture::frame(8, 8, ss);
        f.map_id = MAP.into();
        f.grid_origin = bevy::prelude::IVec2::new(12, 40);
        let g = GridGeometry {
            width: 8,
            height: 8,
            tile_width: 1.,
            tile_height: 1.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let mut r = vec![false; 64];
        reserve(&f, &f.tiles.iter().collect::<Vec<_>>(), &g, &mut r);
        assert!(r.iter().all(|x| *x));
        let mut m = TerrainMeshData {
            authored_cells: vec![None; 64],
            ..Default::default()
        };
        let mut c = vec![false; 64];
        append(&mut m, &f, &f.tiles.iter().collect::<Vec<_>>(), &g, &mut c);
        assert!(c.iter().all(|x| *x));
        assert_eq!(m.rigid_buildings.len(), 1);
        f.tiles[1].source.tile_index = 0;
        let mut r = vec![false; 64];
        reserve(&f, &f.tiles.iter().collect::<Vec<_>>(), &g, &mut r);
        assert!(!r.contains(&true));
    }
}
