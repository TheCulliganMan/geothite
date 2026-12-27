//! Source-authenticated dimensional equipment in the Winona survey lab.
//! The western science room remains unchanged when the core room is widened.
//! Each original fixture independently resolves its complete blocked source
//! rectangle; no walkable aisle, rug, warp, live specimen or adjacent room is
//! consumed. The retired 10x12-only all-room overlay left the actual 18x12
//! release with flat atlas instruments on gray boxes.
use super::modeled_dungeons::cave_hatch::beam;
use super::modeled_interiors::architecture_box;
use super::{
    GridGeometry, SurfaceMeshData, TerrainMeshData, VisualTile, VisualWorldFrame, append_quad,
    append_top,
};
use crate::scenery_finish::ATLAS_PAINT_UV;
use bevy::prelude::Vec3;

const DARK: [f32; 3] = [0.12, 0.19, 0.21];
const ENAMEL: [f32; 3] = [0.72, 0.83, 0.80];
const STEEL: [f32; 3] = [0.36, 0.48, 0.48];
const WOOD: [f32; 3] = [0.50, 0.28, 0.14];
const BRASS: [f32; 3] = [0.82, 0.57, 0.23];
const PAPER: [f32; 3] = [0.89, 0.84, 0.67];
const TEAL: [f32; 3] = [0.11, 0.49, 0.49];

// The actual 2603 hosted atlas indexed glyphs. Verify all phases: a script
// changing even one instrument or its backing preserves the native fallback.
fn glyph(block: u16, x: usize, z: usize) -> Option<u16> {
    let a: [u16; 16] = match block {
        0x40 => [
            254, 253, 250, 249, 252, 251, 248, 247, 66, 67, 68, 69, 82, 83, 84, 85,
        ],
        0x41 => [
            246, 245, 244, 243, 242, 241, 240, 239, 10, 11, 12, 13, 26, 27, 28, 29,
        ],
        0x59 => [
            199, 198, 197, 196, 193, 192, 191, 190, 187, 186, 185, 184, 181, 180, 179, 178,
        ],
        0x5a => [
            197, 196, 195, 194, 191, 190, 189, 188, 185, 184, 183, 182, 179, 178, 177, 176,
        ],
        0x5b => [
            175, 174, 173, 172, 167, 166, 165, 160, 155, 154, 153, 152, 143, 142, 143, 142,
        ],
        0x5c => [
            171, 170, 169, 168, 159, 158, 157, 156, 151, 150, 149, 144, 143, 142, 143, 142,
        ],
        0x5d => [
            211, 210, 209, 208, 205, 204, 203, 202, 141, 140, 141, 140, 139, 138, 139, 138,
        ],
        0x5e => [
            207, 206, 137, 136, 201, 200, 135, 128, 141, 140, 141, 140, 139, 138, 139, 138,
        ],
        0x5f => [
            214, 213, 212, 214, 212, 214, 214, 213, 127, 126, 125, 124, 119, 118, 117, 116,
        ],
        0x60 => [
            214, 213, 212, 214, 212, 214, 214, 213, 123, 122, 121, 120, 115, 112, 111, 110,
        ],
        0x51 => [
            70, 71, 71, 73, 86, 87, 88, 89, 214, 213, 212, 214, 212, 214, 214, 213,
        ],
        0x56 => [
            214, 213, 212, 214, 212, 214, 214, 213, 254, 253, 250, 249, 252, 251, 248, 247,
        ],
        _ => return None,
    };
    a.get(z * 4 + x).copied()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Fixture {
    Tank,
    SurveyBench,
    WestCabinets,
    EastCabinets,
    Starter,
    Monitor,
    LocalMap,
}
#[derive(Clone, Copy)]
struct Lot {
    kind: Fixture,
    at: [usize; 2],
    blocks: &'static [u16],
    rows: [u8; 2],
}
// Coordinates in local eight-pixel cells of the unchanged western room.
const LOTS: &[Lot] = &[
    Lot {
        kind: Fixture::Tank,
        at: [0, 12],
        blocks: &[0x59, 0x5a],
        rows: [0, 4],
    },
    Lot {
        kind: Fixture::SurveyBench,
        at: [12, 12],
        blocks: &[0x5b, 0x5c],
        rows: [0, 4],
    },
    Lot {
        kind: Fixture::WestCabinets,
        at: [0, 0],
        blocks: &[0x40, 0x41],
        rows: [0, 4],
    },
    Lot {
        kind: Fixture::EastCabinets,
        at: [12, 0],
        blocks: &[0x5d, 0x5e],
        rows: [0, 4],
    },
    Lot {
        kind: Fixture::Starter,
        at: [12, 4],
        blocks: &[0x5f, 0x60],
        rows: [2, 4],
    },
    Lot {
        kind: Fixture::Monitor,
        at: [0, 4],
        blocks: &[0x51],
        rows: [0, 2],
    },
    Lot {
        kind: Fixture::LocalMap,
        at: [4, 8],
        blocks: &[0x56],
        rows: [2, 4],
    },
];
impl Lot {
    fn label(self) -> &'static str {
        match self.kind {
            Fixture::Tank => "northstar/winona-survey-tank",
            Fixture::SurveyBench => "northstar/winona-survey-bench",
            Fixture::WestCabinets | Fixture::EastCabinets => "northstar/winona-survey-cabinets",
            Fixture::Starter => "northstar/winona-starter-console",
            Fixture::Monitor | Fixture::LocalMap => "northstar/winona-survey-readings",
        }
    }
}

struct Furniture<'a> {
    out: &'a mut SurfaceMeshData,
}
impl Furniture<'_> {
    fn box_(&mut self, b: [f32; 6], c: [f32; 3]) {
        architecture_box(self.out, b, c);
    }
    fn tube(&mut self, a: [f32; 3], b: [f32; 3], r: f32, c: [f32; 3]) {
        beam(
            self.out,
            Vec3::from(a),
            Vec3::from(b),
            r,
            r,
            [c[0], c[1], c[2], 1.],
        );
    }
    fn cabinets(&mut self, w: f32, depth: f32, h: f32, large: bool) {
        self.box_([1., w - 1., 0., 2., 1., depth - 1.], DARK);
        for x in (2..w as usize - 5).step_by(15) {
            let x = x as f32;
            let right = (x + 14.).min(w - 1.);
            self.box_([x, right, 2., h - 1., 1., depth - 0.7], WOOD);
            self.box_(
                [
                    x + 0.7,
                    right - 0.7,
                    h * 0.55,
                    h - 1.6,
                    depth - 0.65,
                    depth - 0.25,
                ],
                ENAMEL,
            );
            self.box_(
                [
                    x + 0.7,
                    right - 0.7,
                    3.,
                    h * 0.48,
                    depth - 0.65,
                    depth - 0.25,
                ],
                if large { WOOD } else { STEEL },
            );
            for y in [h * 0.30, h * 0.76] {
                let mid = (x + right) * 0.5;
                self.box_(
                    [mid - 1.8, mid + 1.8, y, y + 0.6, depth - 0.22, depth - 0.1],
                    BRASS,
                );
            }
        }
        self.box_([0.4, w - 0.4, h - 1., h, 0.4, depth - 0.4], ENAMEL);
    }
    fn microscope(&mut self) {
        self.box_([6., 27., 11., 12.4, 7., 23.], DARK);
        self.box_([8., 25., 12.4, 13.4, 8., 22.], ENAMEL);
        let arm = [
            [9., 13.4, 12.],
            [9., 19., 12.],
            [10., 25., 12.],
            [13., 29., 12.],
            [18., 30., 12.],
        ];
        for i in 0..arm.len() - 1 {
            self.tube(arm[i], arm[i + 1], 3.6, ENAMEL);
        }
        self.tube([18., 30., 12.], [22., 30., 12.], 4.0, STEEL);
        self.tube([22., 30., 12.], [24., 34., 16.], 3.1, ENAMEL);
        self.tube([24., 34., 16.], [25., 35.5, 17.5], 4.1, DARK);
        self.tube([20., 26., 12.], [20., 30., 12.], 4.7, DARK);
        self.tube([18.5, 23., 11.], [18.5, 26., 11.], 1.8, BRASS);
        self.tube([21.5, 24., 13.], [21.5, 26., 13.], 1.6, STEEL);
        self.box_([13., 25., 19., 20., 8., 20.], DARK);
        self.box_([16., 23., 20., 20.35, 12., 15.], TEAL);
        self.tube([9., 23., 8.8], [9., 23., 15.2], 3., BRASS);
        self.box_([15., 22., 14., 15., 11., 16.], ENAMEL);
    }
    fn vials(&mut self) {
        self.box_([33., 47., 11., 12., 5., 20.], DARK);
        self.box_([33., 47., 18., 19., 5., 7.], WOOD);
        self.box_([33., 47., 18., 19., 18., 20.], WOOD);
        for x in [33.4, 46.2] {
            self.box_([x, x + 0.7, 12., 19., 6., 19.], BRASS);
        }
        for (x, z, c, top) in [
            (36., 10., TEAL, 22.),
            (40., 10., [0.45, 0.58, 0.22], 23.),
            (44., 10., [0.66, 0.41, 0.13], 21.),
            (37., 16., [0.30, 0.52, 0.62], 20.),
            (43., 16., [0.33, 0.31, 0.57], 22.),
        ] {
            self.tube([x, 12., z], [x, top, z], 2.8, c);
            self.tube([x, top - 1., z], [x, top + 1., z], 2.1, ENAMEL);
            self.tube([x, top + 1., z], [x, top + 2., z], 2.8, DARK);
            self.box_([x - 0.9, x + 0.9, 15., 17., z + 1.2, z + 1.35], PAPER);
        }
    }
    fn notebook(&mut self) {
        self.box_([49., 61., 11., 11.8, 8., 23.], WOOD);
        self.box_([49.5, 55., 11.8, 12.5, 8.5, 22.5], PAPER);
        self.box_([55.3, 60.6, 11.8, 12.5, 8.5, 22.5], PAPER);
        for z in [11., 13., 15., 17., 19.] {
            self.box_([50.2, 54.4, 12.51, 12.63, z, z + 0.22], STEEL);
            self.box_([56., 59.8, 12.51, 12.63, z, z + 0.22], STEEL);
        }
        self.tube([61.4, 11.5, 10.], [61.4, 11.5, 20.], 0.7, BRASS);
    }
    fn starter(&mut self) {
        self.box_([1., 63., 0., 6.7, 1., 15.], WOOD);
        self.box_([0.4, 63.6, 6.7, 7.5, 0.4, 15.6], ENAMEL);
        for (i, color) in [[0.23, 0.67, 0.29], [0.88, 0.24, 0.15], [0.16, 0.46, 0.82]]
            .into_iter()
            .enumerate()
        {
            let x = 8. + 16. * i as f32;
            // Real live starter balls sit at 7.5px, never on simulated balls.
            self.box_([x - 7., x + 7., 7.30, 7.48, 1.2, 14.8], color);
            self.tube([x, 7.46, 8.], [x, 7.49, 8.], 12., DARK);
            for z in [2., 13.2] {
                self.box_([x - 5.5, x + 5.5, 7.49, 7.6, z, z + 0.35], BRASS);
            }
        }
        self.box_([50., 62., 7.5, 10., 3., 12.5], DARK);
        self.box_([51., 61., 10., 10.15, 4., 11.5], TEAL);
        for i in 0..4 {
            self.box_(
                [
                    52. + i as f32 * 2.,
                    53.4 + i as f32 * 2.,
                    10.15,
                    10.3,
                    5.,
                    10.,
                ],
                ENAMEL,
            );
        }
    }
    fn screens(&mut self, w: f32) {
        self.cabinets(w, 16., 7.5, false);
        for x in [2., 17.] {
            self.box_([x, x + 12., 7.5, 17., 1.5, 5.3], DARK);
            self.box_([x + 0.6, x + 11.4, 8.5, 15.8, 5.3, 5.5], TEAL);
            for j in 0..5 {
                self.box_(
                    [
                        x + 1. + j as f32 * 1.8,
                        x + 2.2 + j as f32 * 1.8,
                        10.,
                        10. + (j * 3 % 5) as f32,
                        5.51,
                        5.65,
                    ],
                    PAPER,
                );
            }
            self.box_([x, x + 12., 7.55, 8.3, 6.5, 12.8], STEEL);
            for i in 0..4 {
                self.box_(
                    [
                        x + 1. + i as f32 * 2.6,
                        x + 2.3 + i as f32 * 2.6,
                        8.3,
                        8.5,
                        8.,
                        11.,
                    ],
                    DARK,
                );
            }
        }
    }
}

/// Source-resolved local geometry. All unrelated material claims stay intact.
/// Never require a full viewport: the current (18x12) annex leaves the old
/// (10x12) western fixture coordinates untouched, including cropped views.
pub(super) fn append(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    g: &GridGeometry,
    claimed: &mut [bool],
    buildings: &[bool],
    casino: &[bool],
    furniture: &[bool],
) {
    if frame.map_id.as_ref() != "MnWinonaFieldStation"
        || !frame
            .source_map_size_core_tiles
            .is_some_and(|s| matches!(s.to_array(), [10, 12] | [18, 12]))
        || cells.len() != g.width * g.height
        || mesh.authored_cells.len() != cells.len()
    {
        return;
    }
    for &lot in LOTS {
        let Ok(x) = usize::try_from(lot.at[0] as i32 - frame.grid_origin.x) else {
            continue;
        };
        let Ok(z) = usize::try_from(lot.at[1] as i32 - frame.grid_origin.y) else {
            continue;
        };
        let width = lot.blocks.len() * 4;
        if x + width > g.width || z + 4 > g.height {
            continue;
        }
        if !(0..4).all(|dy| {
            (0..width).all(|dx| {
                let i = (z + dy) * g.width + x + dx;
                let t = cells[i];
                let s = &t.source;
                frame.source_map_at(t.column, t.row) == "MnWinonaFieldStation"
                    && s.tileset_id.as_ref() == "mn_echo_survey"
                    && s.metatile_id == lot.blocks[dx / 4]
                    && usize::from(s.subtile_column) == dx % 4
                    && usize::from(s.subtile_row) == dy
                    && glyph(s.metatile_id, dx % 4, dy) == Some(s.tile_index)
                    && (!(lot.rows[0]..lot.rows[1]).contains(&(dy as u8))
                        || !(claimed[i]
                            || buildings[i]
                            || casino[i]
                            || furniture[i]
                            || mesh.authored_cells[i].is_some()))
            })
        }) {
            continue;
        }
        let front = z + usize::from(lot.rows[0]);
        let (west, _, north, _) = g.bounds(x, front);
        let scale = [g.tile_width / 8., g.tile_height / 8., g.tile_height / 8.];
        if lot.kind == Fixture::Tank {
            super::northstar_room_relief::hatchery::append_survey_tank(mesh, [west, north], scale);
        } else {
            let first = mesh.solid.positions.len();
            let mut f = Furniture {
                out: &mut mesh.solid,
            };
            match lot.kind {
                Fixture::SurveyBench => {
                    f.cabinets(64., 32., 11., false);
                    f.microscope();
                    f.vials();
                    f.notebook();
                }
                Fixture::WestCabinets | Fixture::EastCabinets => {
                    f.cabinets(64., 32., 17., true);
                    // Rear portrait/map remains its authentic atlas art, now
                    // upright on the framed wall rather than plastered flat.
                    f.box_([1., 63., 17., 33., 1.5, 3.4], WOOD);
                    f.box_([0.4, 63.6, 32.6, 34., 0.8, 4.1], BRASS);
                    f.box_([0.6, 63.4, 17., 18.2, 0.8, 4.1], BRASS);
                    for x in [0.6, 31.6, 62.2] {
                        f.box_([x, x + 1., 18., 33., 0.8, 4.1], BRASS);
                    }
                }
                Fixture::Starter => f.starter(),
                Fixture::Monitor => f.screens(32.),
                Fixture::LocalMap => {
                    f.cabinets(32., 16., 7.5, false);
                    f.box_([1., 31., 7.5, 17., 1.5, 4.], WOOD);
                }
                Fixture::Tank => unreachable!(),
            }
            for p in &mut mesh.solid.positions[first..] {
                p[0] = west + p[0] * scale[0];
                p[1] *= scale[1];
                p[2] = north + p[2] * scale[2];
            }
            mesh.solid.uvs[first..].fill(ATLAS_PAINT_UV);
            if lot.kind != Fixture::Starter {
                mesh.solid
                    .cutaway_ranges
                    .push(first..mesh.solid.positions.len());
                if matches!(lot.kind, Fixture::WestCabinets | Fixture::EastCabinets) {
                    mesh.camera_wall_solid_ranges.push((
                        first..mesh.solid.positions.len(),
                        [0., 1., north + 2. * g.tile_height],
                    ));
                }
            }
            if matches!(
                lot.kind,
                Fixture::WestCabinets | Fixture::EastCabinets | Fixture::LocalMap
            ) {
                let first = mesh.textured.positions.len();
                let n = if lot.kind == Fixture::LocalMap {
                    width
                } else {
                    8
                };
                let [bottom, top, face] = if lot.kind == Fixture::LocalMap {
                    [8., 16.7, 4.05]
                } else {
                    [18.3, 32.5, 4.15]
                };
                for dy in 0..2 {
                    for dx in 0..n {
                        let a = 1.8 + dx as f32 * (n as f32 * 8. - 3.6) / n as f32;
                        let b = 1.8 + (dx + 1) as f32 * (n as f32 * 8. - 3.6) / n as f32;
                        let high = top - dy as f32 * (top - bottom) / 2.;
                        let low = high - (top - bottom) / 2.;
                        let (u, v, s, t) = g.uv(x + dx, front + dy);
                        append_quad(
                            &mut mesh.textured,
                            [
                                [a, low, face],
                                [b, low, face],
                                [b, high, face],
                                [a, high, face],
                            ]
                            .map(|p| {
                                [
                                    west + p[0] * scale[0],
                                    p[1] * scale[1],
                                    north + p[2] * scale[2],
                                ]
                            }),
                            [0., 0., 1.],
                            [[u, t], [v, t], [v, s], [u, s]],
                            [1.; 4],
                        );
                    }
                }
                mesh.textured
                    .cutaway_ranges
                    .push(first..mesh.textured.positions.len());
                if lot.kind != Fixture::LocalMap {
                    mesh.camera_wall_textured_ranges.push((
                        first..mesh.textured.positions.len(),
                        [0., 1., north + 2. * g.tile_height],
                    ));
                }
            }
        }
        // Ground under equipment stays coherent if a cutaway removes it.
        // A real donor is nearby lab-floor glyph, never a painted instrument.
        let donor = cells.iter().find(|t| {
            t.source.tileset_id.as_ref() == "mn_echo_survey"
                && t.source.metatile_id == 0x53
                && t.source.tile_index == 214
        });
        for dy in lot.rows[0]..lot.rows[1] {
            for dx in 0..width {
                let i = (z + usize::from(dy)) * g.width + x + dx;
                if let Some(donor) = donor {
                    let (w, e, n, s) = g.bounds(x + dx, z + usize::from(dy));
                    append_top(
                        &mut mesh.textured,
                        [w, e, n, s],
                        0.,
                        g.uv(donor.column as usize, donor.row as usize),
                    );
                }
                claimed[i] = true;
                mesh.authored_cells[i] = Some(lot.label());
            }
        }
        bevy::log::info!("northstar dimensional Winona survey lot: {:?}", lot.kind);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::tests::{frame, source_with_tile};
    use bevy::prelude::{IVec2, UVec2};
    #[test]
    fn authentic_expanded_lab_owns_only_complete_blocked_lots() {
        let grid = GridGeometry {
            width: 40,
            height: 28,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: -16.,
            origin_z: -16.,
        };
        // Old west five-block room remains at its original coordinates after
        // the right annex. The native 2603 exact layout is retained.
        let old = [
            [0x40, 0x41, 0x4e, 0x5d, 0x5e],
            [0x51, 0x52, 0x53, 0x5f, 0x60],
            [0x53, 0x56, 0x53, 0x61, 0x62],
            [0x59, 0x5a, 0x4b, 0x5b, 0x5c],
            [0x53, 0x53, 0x4c, 0x53, 0x53],
            [0x53, 0x53, 0x4d, 0x53, 0x53],
        ];
        let mut f = frame(
            40,
            28,
            (0usize..40 * 28)
                .map(|i| {
                    let (x, z) = (i % 40, i / 40);
                    let (block, px, pz) = if x >= 2 && z >= 2 && x < 22 && z < 26 {
                        let (x, z) = (x - 2, z - 2);
                        (old[z / 4][x / 4], x % 4, z % 4)
                    } else {
                        (0x53, x % 4, z % 4)
                    };
                    let mut s = source_with_tile(
                        block,
                        px as u8,
                        pz as u8,
                        glyph(block, px, pz).unwrap_or(214),
                    );
                    s.tileset_id = "mn_echo_survey".into();
                    s
                })
                .collect(),
        );
        f.map_id = "MnWinonaFieldStation".into();
        f.source_map_size_core_tiles = Some(UVec2::new(18, 12));
        f.grid_origin = IVec2::splat(-2);
        let run = |frame: &VisualWorldFrame, blocked: Option<usize>| {
            let mut mesh = TerrainMeshData {
                authored_cells: vec![None; 40 * 28],
                footing_heights: vec![0.; 40 * 28],
                ..Default::default()
            };
            let mut c = vec![false; 40 * 28];
            let mut other = c.clone();
            if let Some(i) = blocked {
                other[i] = true;
            }
            append(
                &mut mesh,
                frame,
                &frame.tiles.iter().collect::<Vec<_>>(),
                &grid,
                &mut c,
                &other,
                &vec![false; 40 * 28],
                &vec![false; 40 * 28],
            );
            (mesh, c)
        };
        let (mesh, c) = run(&f, None);
        assert_eq!(c.iter().filter(|&&v| v).count(), 32 * 4 + 16 + 8 + 8);
        assert_eq!(mesh.hatchery_swimmers.len(), 3);
        assert!(mesh.scenery.len() >= 5);
        assert!(mesh.solid.positions.iter().any(|p| p[1] > 34.));
        assert!(mesh.footing_heights.iter().all(|&h| h == 0.));
        for (i, claimed) in c.iter().enumerate() {
            if *claimed {
                let x = i % 40 - 2;
                let z = i / 40 - 2;
                assert!(LOTS.iter().any(|lot| {
                    (lot.at[0]..lot.at[0] + lot.blocks.len() * 4).contains(&x)
                        && (lot.at[1] + usize::from(lot.rows[0])
                            ..lot.at[1] + usize::from(lot.rows[1]))
                            .contains(&z)
                }));
                assert!(mesh.authored_cells[i].is_some());
            }
        }
        let tank = 14 * 40 + 2;
        assert_eq!(
            run(&f, Some(tank)).0.hatchery_swimmers.len(),
            0,
            "prior owner wins"
        );
        f.tiles[tank].source.tile_index ^= 1;
        let (changed, remaining) = run(&f, None);
        assert_eq!(
            changed.hatchery_swimmers.len(),
            0,
            "changed drawing falls back"
        );
        assert_eq!(
            remaining.iter().filter(|&&v| v).count(),
            c.iter().filter(|&&v| v).count() - 32
        );
    }
}
