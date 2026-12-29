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
    // The Mothlight sheet paints the same floor as native $8a..$8d and
    // $ba..$bd. Geometry projection can replace individual glyphs with
    // donors while retaining the original texture. Address these parcels
    // on the owning map's movement grid, independent of tile family.
    const MARAIS: &[[i32; 2]] = &[
        [16, 28],
        [18, 28],
        [20, 28],
        [22, 28],
        [24, 28],
        [14, 12],
        [20, 12],
        [18, 14],
        [20, 14],
        [6, 20],
        [18, 24],
        [20, 24],
        [22, 24],
        // The native B3 mixed sand/timber parcel at (24,24) is now owned
        // by the exact cedar approach. No full lawn overlay across its boards.
        [20, 26],
        [22, 26],
        [26, 30],
        [28, 30],
        [30, 30],
        [32, 30],
    ];
    // The two Headwaters pier runs are the same ones restored by
    // northstar_leech_return. Keep the ends and the Surf edges clear.
    let map = frame.map_id.as_ref();
    let parcels = match map {
        "MnGrandMarais" => MARAIS,
        _ => crate::water_surface::fishing_pier(map),
    };
    for (index, &[x, z]) in parcels.iter().enumerate() {
        let Ok(col) = usize::try_from(2 * x - frame.grid_origin.x) else {
            continue;
        };
        let Ok(row) = usize::try_from(2 * z - frame.grid_origin.y) else {
            continue;
        };
        if col + 4 > grid.width || row + 4 > grid.height {
            continue;
        }
        let start = row * grid.width + col;
        let indices = (0..16).map(|j| start + j / 4 * grid.width + j % 4);
        if !indices
            .clone()
            .all(|i| crate::water_surface::supports_panel(frame, cells[i]))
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
            fishing::append(&panel, &mut mesh.solid, x, index + 1 == parcels.len());
            if index == 0 {
                fishing::landing(&panel, mesh, frame, cells, grid, [col, row]);
            }
        } else if z == 28 {
            panel.boardwalk(&mut mesh.solid, x);
        } else {
            panel.green(&mut mesh.solid,x,z,snow);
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

    fn deck(&self, surface: &mut SurfaceMeshData, x: i32) {
        // Six separate cedar planks per 32 px panel. The dark beam below
        // closes every joint so the illustrated nails never show through.
        let beam = [0.203, 0.097, 0.052];
        let iron = [0.15, 0.112, 0.077];
        self.timber(surface, [0., 4., 0., 0.046, 0., 4.], beam);
        for i in 0..6 {
            let a = i as f32 * (4. / 6.) + 0.014;
            let b = (i + 1) as f32 * (4. / 6.) - 0.014;
            let tone = [1., 0.93, 1.07, 0.98, 0.86, 1.04, 0.96][(i + x as usize) % 7];
            let tint = [0.48 * tone, 0.221 * tone, 0.098 * tone];
            self.timber(surface, [a, b, 0.044, 0.092, 0.11, 3.89], tint);
            for z in [0.34, 3.66] {
                let mid = (a + b) * 0.5;
                self.timber(
                    surface,
                    [mid - 0.038, mid + 0.038, 0.091, 0.102, z - 0.038, z + 0.038],
                    iron,
                );
            }
        }
        for z in [0., 3.9] {
            self.timber(
                surface,
                [0., 4., 0.044, 0.092, z, z + 0.1],
                [0.351, 0.172, 0.093],
            );
        }
    }

    fn boardwalk(&self, surface: &mut SurfaceMeshData, x: i32) {
        self.deck(surface, x);
        // Tie the rope to the lake side only. The path into town and the
        // whole north edge remain open. Leave gaps at both landing ends.
        if matches!(x, 18 | 20 | 22) {
            self.quay(surface, x);
            atlas_art::append(
                surface,
                "fence",
                self.point(2., 0.074, 3.99),
                [2. * self.u, 1.7 * self.v, 1.7 * self.v],
                0.,
            );
        }
    }

    // Continue the deck's cedar stringers onto the sloped bank. Each
    // fender lines up with a rope stanchion above. Its iron shoe disappears
    // beneath the waterline, short of the first surfable square centre.
    fn quay(&self, surface: &mut SurfaceMeshData, x: i32) {
        let cedar = [0.26, 0.109, 0.047];
        let iron = [0.059, 0.078, 0.092];
        self.timber(
            surface,
            [0., 4., -0.49, -0.04, 3.97, 6.07],
            [0.15, 0.17, 0.18],
        );
        for i in 0..2 {
            let a = 2. * i as f32;
            let tone = [0.97, 1.04, 0.92][(x as usize / 2 + i) % 3];
            self.timber(
                surface,
                [a + 0.014, a + 1.986, -0.39, 0.018, 4.02, 6.18],
                [0.49 * tone, 0.415 * tone, 0.336 * tone],
            );
        }
        self.timber(
            surface,
            [0., 4., 0.016, 0.049, 4., 6.21],
            [0.63, 0.555, 0.425],
        );
        for mid in [0., 4.] {
            if mid == 0. && x != 18 {
                continue;
            }
            self.timber(
                surface,
                [mid - 0.13, mid + 0.13, -0.48, 0.115, 6.09, 6.39],
                cedar,
            );
            self.timber(
                surface,
                [mid - 0.15, mid + 0.15, -0.108, -0.035, 6.08, 6.41],
                iron,
            );
            self.timber(
                surface,
                [mid - 0.14, mid + 0.14, 0.111, 0.14, 6.08, 6.4],
                [0.54, 0.319, 0.144],
            );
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

    fn green(&self, surface: &mut SurfaceMeshData, x: i32, z: i32,snow:bool) {
        // Shared world coordinates give adjacent lawns the same edge tint.
        let corners = [[0., 0.], [0., 4.], [4., 4.], [4., 0.]];
        let tones = corners.map(|[a, b]| {
            let t = ((x as f32 * 2. + a) * 0.34 + (z as f32 * 2. + b) * 0.59).sin();
            if snow {[0.78+t*0.016,0.87+t*0.015,0.91+t*0.012,1.]}
            else {[0.205 + t * 0.013, 0.38 + t * 0.019, 0.159 + t * 0.01, 1.]}
        });
        super::append_quad_colors(
            surface,
            corners.map(|[a, b]| self.point(a, 0.045, b)),
            [0., 1., 0.],
            [ATLAS_PAINT_UV; 4],
            tones,
        );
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
        assert!(mesh.positions.iter().any(|p| p[2] > 50. && p[1] < -2.));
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
            points
                .iter()
                .any(|&[x, y, z]| x == -96. && y > 0.3 && z == -64.)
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
