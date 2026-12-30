//! The Grand Marais boardwalk and the Headwaters fishing piers share cedar
//! decking. The other painted shore panels carry low grass and shore flowers.
//! All rendering is relative to the existing support surface.

mod crossings;
mod fishing;

use std::f32::consts::FRAC_PI_6;

use crate::scenery_finish::ATLAS_PAINT_UV;
use crystal_render_api::{VisualTile, VisualWorldFrame};

use super::{GridGeometry, SurfaceMeshData, TerrainMeshData, atlas_art, modeled_interiors};

pub(super) fn append(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    grid: &GridGeometry,
) {
    crossings::append(mesh, frame, cells, grid);
    waterfront(mesh, frame, cells, grid, &frame.map_id, frame.grid_origin);
    // The lantern and its landing can already be in view on the approach.
    for region in frame.source_regions.iter() {
        if region.map_id != frame.map_id
            && (region.map_id.as_ref() == "MnGrandMarais"
                || !crate::water_surface::fishing_pier(&region.map_id).is_empty())
        {
            waterfront(mesh, frame, cells, grid, &region.map_id, frame.grid_origin - region.origin);
        }
    }
}

fn waterfront(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    grid: &GridGeometry,
    map: &str,
    origin: bevy::math::IVec2,
) {
    // The Mothlight sheet paints the same floor as native $8a..$8d and
    // $ba..$bd. Geometry projection can replace individual glyphs with
    // donors while retaining the original texture. Address these parcels
    // on the owning map's movement grid, independent of tile family.
    const MARAIS: &[[i32; 2]] = &[
        [14, 28],
        [16, 28],
        [18, 28],
        [20, 28],
        [22, 28],
        [24, 28],
        // The four inland pebble panels outside the clinic and market
        // belong to the stone street. Only the shore gets a grass verge.
        [6, 20],
        [18, 24],
        [20, 24],
        [22, 24],
        // The native B3 mixed sand/timber parcel at (24,24) is now owned
        // by the exact cedar approach. No full lawn overlay across its boards.
        [20, 26],
        [22, 26],
        [26, 30],
        [30, 30],
    ];
    // The two Headwaters pier runs are the same ones restored by
    // northstar_leech_return. Keep the ends and the Surf edges clear.
    let parcels = match map {
        "MnGrandMarais" => MARAIS,
        _ => crate::water_surface::fishing_pier(map),
    };
    for (index, &[x, z]) in parcels.iter().enumerate() {
        let Ok(col) = usize::try_from(2 * x - origin.x) else {
            continue;
        };
        let Ok(row) = usize::try_from(2 * z - origin.y) else {
            continue;
        };
        if col + 4 > grid.width || row + 4 > grid.height {
            continue;
        }
        let start = row * grid.width + col;
        let indices = (0..16).map(|j| start + j / 4 * grid.width + j % 4);
        if !indices
            .clone()
            .all(|i| crate::water_surface::supports_panel(frame, map, cells[i]))
        {
            continue;
        }
        // The surface may use a shallow relief mask. Sit the sill above
        // the highest support sample without moving the player's footing.
        let base = indices
            .filter_map(|i| mesh.footing_heights.get(i).copied())
            .filter(|height| height.is_finite())
            .reduce(f32::max)
            .unwrap_or_default();
        let (west, _, north, _) = grid.bounds(col, row);
        let panel = Panel {
            west,
            north,
            base,
            u: grid.tile_width,
            v: grid.tile_height,
        };
        let snow=crate::minnesota::frame_snow_cover(frame,map,[2.*x as f32,2.*z as f32])>=0.5;
        let first=mesh.solid.positions.len();
        if map != "MnGrandMarais" {
            let tip = index + 1 == parcels.len();
            fishing::append(&panel, &mut mesh.solid, x, tip);
            panel.moorings(&mut mesh.solid, map, index, tip);
            if index == 0 {
                fishing::landing(&panel, mesh, frame, cells, grid, [col, row]);
            }
        } else if z == 28 {
            panel.boardwalk(&mut mesh.solid, x);
        } else {
            panel.edge_props(&mut mesh.solid, x, z, snow);
        }
        if snow {panel.snow_top(&mut mesh.solid,first);}
    }
}

struct Panel {
    west: f32,
    north: f32,
    base: f32,
    u: f32,
    v: f32,
}

impl Panel {
    fn point(&self, x: f32, y: f32, z: f32) -> [f32; 3] {
        [
            self.west + x * self.u,
            self.base + y * self.v,
            self.north + z * self.v,
        ]
    }

    fn timber(
        &self,
        surface: &mut SurfaceMeshData,
        [x, end, y, top, z, back]: [f32; 6],
        tint: [f32; 3],
    ) {
        let [w, lo, n] = self.point(x, y, z);
        let [e, hi, s] = self.point(end, top, back);
        let start = surface.uvs.len();
        modeled_interiors::architecture_box(surface, [w, e, lo, hi, n, s], tint);
        surface.uvs[start..].fill(ATLAS_PAINT_UV);
    }

    /// Seat the hardware on the native pile caps. The only fitting inside
    /// the fishing lane is the compass inlay, flush with the board crest.
    fn moorings(&self, surface: &mut SurfaceMeshData, map: &str, index: usize, tip: bool) {
        use bevy::math::{Quat, Vec3};

        use super::housewares::Suite;

        let unit = Vec3::new(self.u, self.v, self.v) / 8.;
        let mut place = |node, x, y, z, scale: f32, turn| {
            let at = Vec3::from_array(self.point(x, y, z));
            Suite::Keelson.attach(surface, node, at, unit * scale, turn);
        };
        if map == "MnBoundaryWaters" {
            // Rope around alternate pile caps. Leave the two landing lanes clear.
            let back = Quat::from_rotation_y(std::f32::consts::PI);
            if tip || index % 2 == 1 {
                place("Hitch", 2., 0., -0.06, 1., back);
            }
            if index % 3 == 0 {
                place("Hitch", 2., 0., 4.06, 1., Quat::IDENTITY);
            }
            return;
        }
        let leech = map == "MnLeechLake";
        let lamp = if leech { "Cranberry" } else { "SeaGlass" };
        for (z, turn) in [(-0.06, Quat::from_rotation_y(std::f32::consts::PI)), (4.06, Quat::IDENTITY)] {
            let light = if tip || (index == 0 && z < 0.) { lamp } else { "Hitch" };
            place(light, 2., 0., z, 1., turn);
        }
        if tip {
            place("Bearing", 2., 0.018, 2., 0.82, Quat::IDENTITY);
        } else if index == usize::from(leech) {
            place("Ring", 2., 0.06, 4.24, 0.61, Quat::IDENTITY);
        } else if index == 2 {
            place("SwimSteps", 1., 0., 4.04, 1., Quat::IDENTITY);
        }
    }

    fn boardwalk(&self, surface: &mut SurfaceMeshData, x: i32) {
        use bevy::math::{Quat, Vec3};
        use super::housewares::Suite;

        // One 32-pixel bay per dry plot. The ring is outboard of the clear
        // walking strip. Fender lines lead to the water below the joists.
        let unit = Vec3::new(self.u, self.v, self.v) / 8.;
        let mut place = |name, a, d| {
            let at = Vec3::from_array(self.point(a, 0., d));
            Suite::Keelson.attach(surface, name, at, unit, Quat::IDENTITY);
        };
        place("Plank", 2., 4.);
        if x == 14 {
            place("Bearing", 3., 3.);
        }
        if matches!(x, 18 | 20 | 22) {
            place("Crib", 2., 4.);
            place("Pile", 0., 4.);
            if x == 22 {
                place("Pile", 4., 4.);
            }
            place(if x == 20 { "Ring" } else { "Fender" }, 2., 4.);
        }
    }

    // Coast decking, rail caps, bench seats and the dry upper faces of
    // the surveyed pier rocks carry powder. Keep faces under the water,
    // vertical timber grain, metal hardware and real lamp glow intact.
    fn snow_top(&self,surface:&mut SurfaceMeshData,first:usize) {
        for i in first..surface.positions.len() {
            let p=surface.positions[i];
            if p[1]<self.base-0.005*self.v||surface.normals[i][1]<0.72
                ||surface.uvs[i]!=ATLAS_PAINT_UV{continue}
            let grain=((p[0]/self.u*0.38+p[2]/self.v*0.63).sin()+1.)*0.5;
            let cover=[0.82+grain*0.065,0.89+grain*0.04,0.93+grain*0.025];
            for c in 0..3{surface.colors[i][c]=surface.colors[i][c]*0.20+cover[c]*0.80;}
        }
    }

    fn edge_props(&self, surface: &mut SurfaceMeshData, x: i32, z: i32, snow: bool) {
        // The native cobbles, sand and turf already meet along this edge.
        // The bench sits along the joint between lawns, parallel to the
        // deck. Leave both ends and the full north-south approach open.
        if z == 26 && matches!(x, 20 | 22) {
            let (key, a, size, yaw) = if x == 20 {
                ("lamp", 0.1, 1.75, FRAC_PI_6)
            } else {
                ("bench", 2., 1.92, 0.)
            };
            atlas_art::append(
                surface,
                key,
                self.point(a, 0.044, 3.98),
                [size * self.u, size * self.v, size * self.v],
                yaw,
            );
        }
        // Low wildflowers hug the outside corners of the sea wall.
        if !snow && matches!(
            (x, z),
            (6, 20) | (18, 24) | (22, 24) | (20, 26) | (26, 30) | (30, 30)
        ) {
            let side = if z >= 26 { 3.55 } else { 0.46 };
            for (a, size) in [(0.77, 1.14), (1.69, 0.94), (3.34, 1.10)] {
                atlas_art::append(
                    surface,
                    "flowers",
                    self.point(a, 0.056, side),
                    [size * self.u, size * 1.36 * self.v, size * self.v],
                    a,
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::tests as fixture;
    use bevy::prelude::{IVec2, UVec2};

    #[test]
    fn pier_powder_is_only_on_upper_authored_surfaces_and_does_not_change_support() {
        let panel=Panel{west:0.,north:0.,base:0.,u:8.,v:8.};
        let mut surface=SurfaceMeshData::default();
        panel.timber(&mut surface,[0.,1.,0.,0.12,0.,1.],[0.36,0.2,0.11]);
        panel.timber(&mut surface,[0.,1.,-0.8,-0.5,0.,1.],[0.36,0.2,0.11]);
        let positions=surface.positions.clone();
        let before=surface.colors.clone();
        panel.snow_top(&mut surface,0);
        assert_eq!(surface.positions,positions);
        for (i,p) in positions.iter().enumerate(){
            if p[1]>=0.&&surface.normals[i][1]>=0.72{assert_ne!(surface.colors[i],before[i]);}
            else {assert_eq!(surface.colors[i],before[i]);}
        }
    }

    // Actual hosted shore, movement squares x=14..33 and y=24..31. The
    // lighthouse sits above the unmodified landing at (15, 29).
    fn harbor() -> VisualWorldFrame {
        let rows = [
            [0xb1, 0xb2, 0x8a, 0x8b, 0x02, 0xb3, 0xad, 0x02, 0x05, 0x05],
            [0xb5, 0xb6, 0x01, 0x02, 0x8b, 0xb7, 0xb8, 0x02, 0x02, 0x3c],
            [0xb9, 0xba, 0xbb, 0xbc, 0xbd, 0xba, 0xb8, 0x02, 0x02, 0x02],
            [0xa3, 0xbf, 0xc0, 0xc1, 0xa3, 0x55, 0x8a, 0x8c, 0x8d, 0x8b],
        ];
        let mut sources = Vec::new();
        for z in 0..16 {
            for x in 0..40 {
                let block = rows[z / 4][x / 4];
                let glyph = match block {
                    0xb9..=0xbd => [0x47, 0x46, 0x46, 0x45][z % 4],
                    0x8a => {
                        [6, 6, 6, 6, 6, 6, 6, 6, 0xd8, 0xd9, 6, 6, 0xdb, 6, 6, 6][z % 4 * 4 + x % 4]
                    }
                    _ => 6,
                };
                let mut s = fixture::source_with_tile(block, (x % 4) as u8, (z % 4) as u8, glyph);
                s.tileset_id = "mn_marais_shore".into();
                sources.push(s);
            }
        }
        let mut frame = fixture::frame(40, 16, sources);
        frame.map_id = "MnGrandMarais".into();
        frame.grid_origin = IVec2::new(28, 48);
        frame.source_map_size_core_tiles = Some(UVec2::new(40, 38));
        frame
    }

    fn render(frame: &VisualWorldFrame) -> TerrainMeshData {
        let g = GridGeometry {
            width: 40,
            height: 16,
            origin_x: -160.,
            origin_z: -64.,
            tile_width: 8.,
            tile_height: 8.,
        };
        let mut mesh = TerrainMeshData {
            footing_heights: vec![0.; 640],
            ..Default::default()
        };
        mesh.footing_heights[9 * 40 + 10] = 0.02;
        let original = mesh.footing_heights.clone();
        append(
            &mut mesh,
            frame,
            &frame.tiles.iter().collect::<Vec<_>>(),
            &g,
        );
        assert_eq!(mesh.footing_heights, original);
        mesh
    }

    #[test]
    fn quay_fenders_and_lamps_leave_the_boardwalk_open() {
        let mesh = render(&harbor()).solid;
        assert!(mesh.positions.iter().any(|p| p[2] > 47. && p[1] < -2.));
        assert!(mesh.positions.iter().all(|p| p[2] < 50. || p[1] >= 0.));
        assert!(
            crate::city_lights::collect(&mesh)
                .iter()
                .any(|lamp| lamp.position.y > 24. && lamp.position.z.abs() < 5.)
        );
        for &[_, y, z] in &mesh.positions {
            if (5.0..27.0).contains(&z) {
                assert!(y < 1., "a prop crosses the walking lane");
            }
        }
    }

    #[test]
    fn headwaters_piles_leave_the_fishing_lane_open() {
        for (map, start, count) in [("MnMilleLacs", [20, 22], 5), ("MnLeechLake", [34, 20], 4)] {
            let mut frame = harbor();
            frame.map_id = map.into();
            frame.grid_origin = IVec2::from_array(start) * 2;
            frame.source_map_size_core_tiles = Some(UVec2::new(64, 48));
            for tile in &mut frame.tiles {
                tile.source.tileset_id = "mn_headwaters".into();
                tile.source.metatile_id = 0x88;
            }
            let deck = render(&frame).solid;
            for i in 0..count {
                let center = -144. + 32. * i as f32;
                assert!(
                    deck.positions
                        .iter()
                        .any(|p| (p[0] - center).abs() < 2. && p[1] < -8.)
                );
            }
            for &[x, y, z] in &deck.positions {
                // The end fascia projects less than one source pixel below
                // the walking surface. No new board or post extends past it.
                let end = -160. + count as f32 * 32.;
                assert!((-160.0..=end + 1.).contains(&x));
                if x > end {
                    assert!(y < 0.7);
                }
                if (-60.0..-36.0).contains(&z) {
                    assert!(y < 1., "fishing lane obstructed on {map}");
                }
            }
        }
    }

    #[test]
    fn fishing_landing_stones_require_a_dry_west_bank_and_stay_out_of_the_channel() {
        let mut frame = harbor();
        frame.map_id = "MnMilleLacs".into();
        frame.grid_origin = IVec2::new(36, 40);
        for tile in &mut frame.tiles {
            tile.source.tileset_id = "mn_headwaters".into();
            tile.source.metatile_id = 0x88;
        }
        let dry = render(&frame).solid;
        for row in 8..12 {
            frame.tiles[row * 40 + 4].source =
                fixture::source_with_tile(0x35, 0, (row % 4) as u8, 0x14);
        }
        let shore = render(&frame).solid;
        let mut stones = shore.positions.iter().filter(|p| p[2] > 4.).peekable();
        assert!(stones.peek().is_some());
        assert!(stones.all(|p| (p[0] + 128.).abs() < 8.));
        for row in 8..12 {
            frame.tiles[row * 40 + 3].source =
                fixture::source_with_tile(0x35, 3, (row % 4) as u8, 0x14);
        }
        assert_eq!(render(&frame).solid, dry);
    }

    #[test]
    fn native_and_repacked_landing_have_identical_boards_and_ropes() {
        let mut frame = harbor();
        let result = render(&frame);
        let points = &result.solid.positions;
        // Each of five panels spans 32 world units along the seawall.
        for n in 0..5 {
            let middle = -112. + 32. * n as f32;
            assert!(
                points
                    .iter()
                    .any(|&[x, y, z]| (x - middle).abs() < 16. && y > 0.7 && z > 0. && z < 32.)
            );
            if (1..=3).contains(&n) {
                assert!(
                    points
                        .iter()
                        .any(|&[x, y, z]| (x - middle).abs() < 16. && y > 6. && z > 30.)
                );
            }
        }
        assert!(
            !points.iter().any(|&[x, y, z]| x == -96. && y > 0.3 && z == -64.),
            "a flat lawn patch must not hide the shore cobbles"
        );
        for tile in &mut frame.tiles {
            if (0xba..=0xbd).contains(&tile.source.metatile_id) {
                tile.source.metatile_id = 0x8a + (tile.source.metatile_id - 0xba);
                if tile.column % 2 == 0 {
                    tile.source = fixture::source_with_tile(1, 0, 0, 6);
                }
            }
        }
        assert_eq!(render(&frame).solid.positions, *points);
        frame.map_id = "MnWinona".into();
        assert!(render(&frame).solid.positions.is_empty());
    }
}
