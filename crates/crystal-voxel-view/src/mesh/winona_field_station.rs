//! Survey instruments and map frames on complete, authenticated lots.
//! The eastern annex extends the original ten-tile western room.

use bevy::prelude::Vec3;
use crystal_render_api::timber::Pane;

use super::housewares::{Prop, Suite};
use super::{
    GridGeometry, SurfaceMeshData, TerrainMeshData, VisualTile, VisualWorldFrame, append_quad,
    append_top,
};

// The actual 2603 hosted atlas indexed glyphs. Verify all phases: a script
// changing even one instrument or its backing preserves the native fallback.
fn glyph(block: u16, x: usize, z: usize) -> Option<u16> {
    let a: [u16; 16] = match block {
        0x00 => [0; 16], // exact native WALL phases of the expanded east wing only
        0x4e => [
            238, 237, 236, 235, 234, 233, 232, 231, 214, 213, 212, 214, 212, 214, 214, 213,
        ],
        0x61 => [
            109, 108, 107, 106, 103, 102, 101, 100, 214, 213, 212, 214, 212, 214, 214, 213,
        ],
        0x62 => [
            105, 104, 16, 16, 99, 98, 230, 229, 214, 213, 212, 214, 212, 214, 214, 213,
        ],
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
    MorningLake,
    Tank,
    SurveyBench,
    WestCabinets,
    EastCabinets,
    Starter,
    Monitor,
    LocalMap,
    AnnexMapCabinet,
    AnnexRadio,
    AnnexEquipment,
    AnnexCupboard,
    AnnexChart,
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
        kind: Fixture::MorningLake,
        at: [8, 0],
        blocks: &[0x4e],
        rows: [0, 2],
    },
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
    // Actual 1227 service-interiors plan's five complete raw $00 WALL
    // blocks. Their Classic motifs are unique positions, not donor roles.
    Lot {
        kind: Fixture::AnnexMapCabinet,
        at: [20, 0],
        blocks: &[0x00],
        rows: [0, 4],
    },
    Lot {
        kind: Fixture::AnnexRadio,
        at: [24, 0],
        blocks: &[0x00],
        rows: [0, 4],
    },
    Lot {
        kind: Fixture::AnnexEquipment,
        at: [28, 0],
        blocks: &[0x00],
        rows: [0, 4],
    },
    Lot {
        kind: Fixture::AnnexCupboard,
        at: [32, 0],
        blocks: &[0x00],
        rows: [0, 4],
    },
    Lot {
        kind: Fixture::AnnexChart,
        at: [24, 8],
        blocks: &[0x00],
        rows: [0, 4],
    },
];
impl Lot {
    fn annex(self) -> bool {
        matches!(
            self.kind,
            Fixture::AnnexMapCabinet
                | Fixture::AnnexRadio
                | Fixture::AnnexEquipment
                | Fixture::AnnexCupboard
                | Fixture::AnnexChart
        )
    }
    fn label(self) -> &'static str {
        match self.kind {
            Fixture::MorningLake => "northstar/winona-lake-window",
            Fixture::Tank => "northstar/winona-survey-tank",
            Fixture::SurveyBench => "northstar/winona-survey-bench",
            Fixture::WestCabinets | Fixture::EastCabinets => "northstar/winona-survey-cabinets",
            Fixture::Starter => "northstar/winona-starter-console",
            Fixture::Monitor | Fixture::LocalMap => "northstar/winona-survey-readings",
            Fixture::AnnexMapCabinet => "northstar/winona-annex-map",
            Fixture::AnnexRadio => "northstar/winona-annex-radio",
            Fixture::AnnexEquipment => "northstar/winona-annex-equipment",
            Fixture::AnnexCupboard => "northstar/winona-annex-cupboard",
            Fixture::AnnexChart => "northstar/winona-annex-chart",
        }
    }
}

/// The three cradles are deliberately hollow. Each live ball belongs to
/// its own object event, seated at the native survey support of 7.5 units.
fn lab_pieces(kind: Fixture) -> Vec<Prop> {
    let center = [0.; 3];
    let (suite, node) = match kind {
        Fixture::SurveyBench => return vec![
            Prop::new(Suite::Laboratory, "Research", center),
            Prop::new(Suite::Revival, "Optics", [-17.5, 11., 4.]).turned(0., 0.84),
        ],
        Fixture::WestCabinets => (Suite::SurveyWall, "ReceiverBay"),
        Fixture::EastCabinets => (Suite::SurveyWall, "SampleBay"),
        Fixture::Starter => (Suite::FieldTables, "Selection"),
        Fixture::Monitor => (Suite::Laboratory, "Screens"),
        Fixture::LocalMap => (Suite::Laboratory, "Readings"),
        Fixture::AnnexMapCabinet => (Suite::Annex, "WallChart"),
        Fixture::AnnexRadio => (Suite::Annex, "Wireless"),
        Fixture::AnnexEquipment => (Suite::GearLockers, "Coat"),
        Fixture::AnnexCupboard => (Suite::GearLockers, "Stores"),
        Fixture::AnnexChart => (Suite::Annex, "Drafting"),
        Fixture::Tank | Fixture::MorningLake => return Vec::new(),
    };
    vec![Prop::new(suite, node, center)]
}

/// Retain the walkable floor as the fallback for a cropped or edited rug.
/// The thin woven top never affects footing, priority or the landing to its east.
fn runner(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    g: &GridGeometry,
    col: usize,
    row: usize,
    unit: Vec3,
) {
    if row + 2 > g.height || col + 6 > g.width {
        return;
    }
    for dy in 0..2 {
        for dx in 0..6 {
            let i = (row + dy) * g.width + col + dx;
            let t = cells[i];
            let s = &t.source;
            if t.priority || mesh.authored_cells[i].is_some()
                || frame.source_map_at(t.column, t.row) != "MnWinonaFieldStation"
                || s.tileset_id.as_ref() != "mn_echo_survey"
                || s.metatile_id != 0x61 + (dx / 4) as u16
                || usize::from(s.subtile_column) != dx % 4
                || usize::from(s.subtile_row) != dy
                || glyph(s.metatile_id, dx % 4, dy) != Some(s.tile_index)
            {
                return;
            }
        }
    }
    let (x, _, z, _) = g.bounds(col, row);
    let root = Vec3::new(x, 0., z) + unit * Vec3::new(24., 0., 8.);
    Prop::new(Suite::FieldTables, "Runner", [0.; 3]).install(&mut mesh.solid, root, unit);
}

/// Add only a surface inlay to the dry, walkable area south of the drafting table.
fn survey_rose(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    g: &GridGeometry,
    occupied: impl Fn(usize) -> bool,
) {
    let Ok(x) = usize::try_from(22 - frame.grid_origin.x) else {
        return;
    };
    let Ok(z) = usize::try_from(12 - frame.grid_origin.y) else {
        return;
    };
    if x + 12 > g.width || z + 8 > g.height {
        return;
    }
    for dy in 0..8 {
        for dx in 0..12 {
            let i = (z + dy) * g.width + x + dx;
            let t = cells[i];
            if occupied(i)
                || t.priority
                || mesh.authored_cells[i].is_some()
                || frame.source_map_at(t.column, t.row) != "MnWinonaFieldStation"
                || !matches!(floor_style(&t.source), Some(LabFloor::Annex))
                || usize::from(t.source.subtile_column) != (dx + 2) % 4
                || usize::from(t.source.subtile_row) != dy % 4
            {
                return;
            }
        }
    }
    let (west, _, north, _) = g.bounds(x, z);
    let unit = super::housewares::unit(g);
    let center = Vec3::new(west, 0., north) + unit * Vec3::new(48., 0., 32.);
    Prop::new(Suite::SurveySeal, "Rose", [0.; 3]).install(&mut mesh.solid, center, unit);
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
    let expanded = frame.source_map_size_core_tiles.is_some_and(|s| s.to_array() == [18, 12]);
    if expanded {
        survey_rose(mesh, frame, cells, g, |i| {
            claimed[i] || buildings[i] || casino[i] || furniture[i]
        });
    }
    for &lot in LOTS {
        if lot.annex() && !expanded {
            continue;
        }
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
        } else if lot.kind == Fixture::MorningLake {
            let pane = Pane { view: "lakeView2x1", width: 2, column: 0 };
            let Some(opening) = super::mothlight::windows::assemble(pane) else {
                continue;
            };
            let first = mesh.solid.positions.len();
            let unit = Vec3::from_array(scale);
            let at = Vec3::new(west, 0., north) + unit * Vec3::new(16., 0., 8.);
            opening.place(&mut mesh.solid, at, unit, bevy::prelude::Quat::IDENTITY);
            let range = first..mesh.solid.positions.len();
            mesh.solid.cutaway_ranges.push(range.clone());
            mesh.camera_wall_solid_ranges.push((range, [0., 1., north + 2. * g.tile_height]));
        } else {
            let parts = lab_pieces(lot.kind);
            if !parts.iter().all(Prop::ready) {
                continue;
            }
            let unit = Vec3::from_array(scale);
            let pivot = Vec3::new(west, 0., north)
                + unit * Vec3::new(width as f32 * 4., 0., f32::from(lot.rows[1] - lot.rows[0]) * 4.);
            if lot.kind == Fixture::Starter {
                runner(mesh, frame, cells, g, x, front + 2, unit);
            }
            let first = mesh.solid.positions.len();
            for part in parts {
                part.install(&mut mesh.solid, pivot, unit);
            }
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
        if matches!(lot.kind, Fixture::AnnexMapCabinet | Fixture::AnnexChart) {
            let first = mesh.textured.positions.len();
            for dy in 0..2 {
                for dx in 0..4 {
                    let a = 2.1 + 27.8 * dx as f32 / 4.;
                    let b = 2.1 + 27.8 * (dx + 1) as f32 / 4.;
                    let point = |u: f32, t: f32| {
                        let (h, d) = if lot.kind == Fixture::AnnexChart {
                            (16.81 - 6.31 * t, 5.02 + 22.76 * t)
                        } else {
                            (27.05 - 15.85 * t, 4.14)
                        };
                        [west + u * scale[0], h * scale[1], north + d * scale[2]]
                    };
                    let lo = dy as f32 * 0.5;
                    let hi = (dy + 1) as f32 * 0.5;
                    let (u, v, s, t) = g.uv(x + dx, front + dy);
                    let (points, normal, uv) = if lot.kind == Fixture::AnnexChart {
                        (
                            [point(a, lo), point(a, hi), point(b, hi), point(b, lo)],
                            Vec3::new(0., 0.965, 0.267).normalize().to_array(),
                            [[u, s], [u, t], [v, t], [v, s]],
                        )
                    } else {
                        (
                            [point(a, hi), point(b, hi), point(b, lo), point(a, lo)],
                            [0., 0., 1.],
                            [[u, t], [v, t], [v, s], [u, s]],
                        )
                    };
                    append_quad(&mut mesh.textured, points, normal, uv, [1.; 4]);
                }
            }
            mesh.textured
                .cutaway_ranges
                .push(first..mesh.textured.positions.len());
        }
        // Ground under equipment stays coherent if a cutaway removes it.
        // A real donor is nearby lab-floor glyph, never a painted instrument.
        let donor = cells.iter().find(|t| {
            t.source.tileset_id.as_ref() == "mn_echo_survey"
                && if lot.annex() {
                    t.source.metatile_id == 1 && t.source.tile_index == 16
                } else {
                    t.source.metatile_id == 0x53 && t.source.tile_index == 214
                }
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

// Exact plain floor and entrance-aisle phases in the hosted survey atlas.
// Glyphs 212-214 are the blue stone course, 215/216 a light diamond
// runner, and 229/230 the pale landing. Everything else is untouched.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LabFloor {
    Stone,
    Diamond,
    Landing,
    Annex,
    EntranceMat,
}

fn floor_style(source: &crystal_render_api::VisualTileSource) -> Option<LabFloor> {
    if source.tileset_id.as_ref() != "mn_echo_survey"
        || source.subtile_column >= 4
        || source.subtile_row >= 4
    {
        return None;
    }
    if source.metatile_id == 1 && source.tile_index == 16 {
        return Some(LabFloor::Annex);
    }
    let x = usize::from(source.subtile_column);
    let z = usize::from(source.subtile_row);
    let layout: [u16; 16] = match source.metatile_id {
        0x4b => [
            230, 229, 230, 229, 216, 215, 216, 215, 216, 215, 216, 215, 216, 215, 216, 215,
        ],
        0x4c => [
            216, 215, 216, 215, 216, 215, 216, 215, 216, 215, 216, 215, 216, 215, 216, 215,
        ],
        0x4d => [
            216, 215, 216, 215, 216, 215, 216, 215, 2, 2, 2, 2, 18, 18, 18, 18,
        ],
        0x4e => return (glyph(0x4e, x, z)? == source.tile_index && source.tile_index >= 212
            && source.tile_index <= 214).then_some(LabFloor::Stone),
        0x52 => [
            37, 38, 38, 39, 230, 229, 230, 229, 214, 213, 212, 214, 212, 214, 214, 213,
        ],
        0x53 => [
            214, 213, 212, 214, 212, 214, 214, 213, 214, 213, 212, 214, 212, 214, 214, 213,
        ],
        0x61 | 0x62 => {
            if glyph(source.metatile_id, x, z)? != source.tile_index {
                return None;
            }
            return match source.tile_index {
                212..=214 => Some(LabFloor::Stone),
                229 | 230 => Some(LabFloor::Landing),
                _ => None,
            };
        }
        0x51 | 0x56 | 0x5f | 0x60 => {
            let native = glyph(source.metatile_id, x, z)?;
            if native != source.tile_index {
                return None;
            }
            return match native {
                212..=214 => Some(LabFloor::Stone),
                _ => None,
            };
        }
        _ => return None,
    };
    if layout[z * 4 + x] != source.tile_index {
        return None;
    }
    match source.tile_index {
        212..=214 => Some(LabFloor::Stone),
        215 | 216 => Some(LabFloor::Diamond),
        229 | 230 => Some(LabFloor::Landing),
        2 | 18 if source.metatile_id==0x4d => Some(LabFloor::EntranceMat),
        _ => None,
    }
}

// The exact dominant 2D a741 native floor colors, sampled at the actual
// lab aisle. Convert sRGB to linear because the vertex-color shader takes
// scene-linear pigments. Since the native indoor atlas uses its fixed Day
// art, do not double-apply a colored time-of-day tint.
fn lab_color(rgb: [u8; 3]) -> [f32; 4] {
    let lin = |v: u8| {
        let v = f32::from(v) / 255.;
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    [lin(rgb[0]), lin(rgb[1]), lin(rgb[2]), 1.]
}

struct LabTile<'a> {
    mesh: &'a mut SurfaceMeshData,
    bounds: [f32; 4],
}
impl LabTile<'_> {
    fn polygon(&mut self, points: &[[f32; 2]], rgb: [u8; 3]) {
        if points.len() < 3 {
            return;
        }
        let [w, e, n, s] = self.bounds;
        let position = |[x, z]: [f32; 2]| [w + (e - w) * x, 0., n + (s - n) * z];
        let color = lab_color(rgb);
        for i in 1..points.len() - 1 {
            let mut p = [
                position(points[0]),
                position(points[i]),
                position(points[i + 1]),
            ];
            let a = Vec3::from_array(p[0]);
            let b = Vec3::from_array(p[1]);
            let c = Vec3::from_array(p[2]);
            if (b - a).cross(c - a).y.abs() < 1e-6 {
                continue;
            }
            if (b - a).cross(c - a).y < 0. {
                p.swap(1, 2);
            }
            let first = self.mesh.positions.len() as u32;
            self.mesh.positions.extend(p);
            self.mesh.normals.extend([[0., 1., 0.]; 3]);
            self.mesh.colors.extend([color; 3]);
            self.mesh
                .uvs
                .extend([crate::scenery_finish::SOURCE_PAINT_UV; 3]);
            self.mesh.indices.extend([first, first + 1, first + 2]);
        }
    }
    fn rect(&mut self, x0: f32, x1: f32, z0: f32, z1: f32, rgb: [u8; 3]) {
        if x1 > x0 && z1 > z0 {
            self.polygon(&[[x0, z0], [x0, z1], [x1, z1], [x1, z0]], rgb);
        }
    }
    fn stone(&mut self, world: [i32; 2], landing: bool) {
        // Thin staggered grout at the same physical spacing as the original
        // long blue rectangular stone course; no pixel atlas dirt flecks.
        let [row, x] = [world[1], world[0]];
        let pigment = if landing {
            [231, 244, 236]
        } else if ((x.div_euclid(4) + row * 3).rem_euclid(5)) == 0 {
            [176, 202, 218]
        } else {
            [179, 205, 221]
        };
        let grout = if landing {
            [156, 195, 207]
        } else {
            [135, 175, 185]
        };
        let joint = (x + 2 * row.rem_euclid(2)).rem_euclid(if landing { 2 } else { 4 }) == 0;
        let j = if joint { 0.045 } else { 0. };
        let horizontal = 0.035;
        self.rect(0., 1., 0., horizontal, grout);
        self.rect(0., j, horizontal, 1., grout);
        self.rect(j, 1., horizontal, 1., pigment);
    }
    fn annex(&mut self, world: [i32; 2]) {
        // The expanded native study wing has warm rectangular masonry,
        // not the unpainted stock gray plank donor. Retain the western
        // laboratory's blue ceramic course and join them at the old wall.
        let [x, z] = world;
        let color = if (x.div_euclid(4) + z * 3).rem_euclid(5) == 0 {
            [216, 203, 175]
        } else {
            [224, 216, 190]
        };
        let grout = [177, 163, 139];
        let j = if (x + 2 * z.rem_euclid(2)).rem_euclid(4) == 0 {
            0.045
        } else {
            0.
        };
        self.rect(0., 1., 0., 0.035, grout);
        self.rect(0., j, 0.035, 1., grout);
        self.rect(j, 1., 0.035, 1., color);
    }
    fn diamond(&mut self, world: [i32; 2]) {
        // Each native half-diamond shares a corner with its neighbors. The
        // inset metal/ceramic grout is a partition of the surface, not an
        // extra overlay that could flicker when the camera moves.
        let flip = (world[0] + world[1]).rem_euclid(2) == 1;
        let mirror = |p: [f32; 2]| if flip { [1. - p[0], p[1]] } else { p };
        let d = 0.048;
        let pale = [231, 244, 236];
        let inlay = [156, 195, 207];
        self.polygon(&[[d, 0.], [1., 0.], [1., 1. - d]].map(mirror), pale);
        self.polygon(&[[0., d], [1. - d, 1.], [0., 1.]].map(mirror), pale);
        self.polygon(
            &[
                [0., 0.],
                [d, 0.],
                [1., 1. - d],
                [1., 1.],
                [1. - d, 1.],
                [0., d],
            ]
            .map(mirror),
            inlay,
        );
    }
}

// This is a raw atlas identity, not the older projected donor glyph.
pub(crate) fn dry_source(map: &str, source: &crystal_render_api::VisualTileSource) -> bool {
    map == "MnWinonaFieldStation" && floor_style(source).is_some()
}

/// A repaint can use a different donor for each quarter of a single desk.
/// Restore only art from its original site, including the two runner blocks.
pub(crate) fn owns_drawing(at: [usize; 2], source: &crystal_render_api::VisualTileSource) -> bool {
    let [x, y] = at;
    let block = source.metatile_id;
    if source.tileset_id.as_ref() != "mn_echo_survey"
        || usize::from(source.subtile_column) != x % 4
        || usize::from(source.subtile_row) != y % 4
        || glyph(block, x % 4, y % 4) != Some(source.tile_index)
    {
        return false;
    }
    if (8..10).contains(&y) && (12..18).contains(&x) {
        return block == 0x61 + ((x - 12) / 4) as u16;
    }
    LOTS.iter().any(|lot| {
        (lot.at[1]..lot.at[1] + 4).contains(&y)
            && x.checked_sub(lot.at[0])
                .and_then(|dx| lot.blocks.get(dx / 4))
                == Some(&block)
    })
}

/// The 3D lab never needs to project raw enlarged atlas dirt/survey glyphs
/// onto dry floor. Replace only actual authenticated west lab floor cells,
/// after all instruments and furniture have claimed their own geometry.
pub(super) fn append_floor_cell(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    grid: &GridGeometry,
    index: usize,
    shape: crate::profile::CellShape,
) -> bool {
    if frame.map_id.as_ref() != "MnWinonaFieldStation"
        || !frame
            .source_map_size_core_tiles
            .is_some_and(|s| matches!(s.to_array(), [10, 12] | [18, 12]))
        || !matches!(
            shape,
            crate::profile::CellShape::Flat | crate::profile::CellShape::PlaneAt { height: 0. }
        )
        || mesh.authored_cells[index].is_some()
    {
        return false;
    }
    let t = cells[index];
    if t.priority || frame.source_map_at(t.column, t.row) != "MnWinonaFieldStation" {
        return false;
    }
    let origin = frame.source_grid_origin_at(t.column, t.row);
    let world = [origin.x + t.column as i32, origin.y + t.row as i32];
    if !(0..36).contains(&world[0]) || !(0..24).contains(&world[1]) {
        return false;
    }
    let Some(style) = floor_style(&t.source) else {
        return false;
    };
    // Exact authored expansion: four eastern columns of dry 0x01 blocks,
    // rows 1..4 except the real chart/display niche at block (6,2).
    // Do not claim legacy/unknown floor donors outside the original room.
    if style == LabFloor::EntranceMat {
        // Exactly the original four-by-two 8px threshold of the central
        // aisle. Its native warp remains live; only its surface changes.
        if !(8..12).contains(&world[0]) || !(22..24).contains(&world[1]) {
            return false;
        }
    } else if style == LabFloor::Annex {
        if !frame
            .source_map_size_core_tiles
            .is_some_and(|s| s.to_array() == [18, 12])
            || !(20..36).contains(&world[0])
            || !(4..20).contains(&world[1])
            || (world[0] / 4 == 6 && world[1] / 4 == 2)
        {
            return false;
        }
    } else if world[0] >= 20 {
        return false;
    }
    // Protect an unrelated phase transplanted to a different local coordinate.
    if i32::from(t.source.subtile_column) != world[0].rem_euclid(4)
        || i32::from(t.source.subtile_row) != world[1].rem_euclid(4)
    {
        return false;
    }
    let (w, e, n, s) = grid.bounds(index % grid.width, index / grid.width);
    let mut surface = LabTile {
        mesh: &mut mesh.solid,
        bounds: [w, e, n, s],
    };
    match style {
        LabFloor::Stone => surface.stone(world, false),
        LabFloor::Landing => surface.stone(world, true),
        LabFloor::Diamond => surface.diamond(world),
        LabFloor::Annex => surface.annex(world),
        LabFloor::EntranceMat => {
            let u=world[0] as f32*8.;
            let v=world[1] as f32*8.;
            let chart=|x,z| [84050.+x,31504.+z];
            append_quad(surface.mesh, [[w,0.,n],[w,0.,s],[e,0.,s],[e,0.,n]],
                [0.,1.,0.], [chart(u,v),chart(u,v+8.),chart(u+8.,v+8.),chart(u+8.,v)], [1.;4]);
        }
    }
    mesh.authored_cells[index] = Some("northstar/winona-survey-floor");
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::tests::{frame, source_with_tile};
    use bevy::prelude::{IVec2, UVec2};
    #[test]
    fn native_winona_threshold_material_retains_level_warp_and_exact_source() {
        let mut source=source_with_tile(0x4d,0,2,2);
        source.tileset_id="mn_echo_survey".into();
        let mut f=frame(1,1,vec![source]);
        f.map_id="MnWinonaFieldStation".into();
        f.source_map_size_core_tiles=Some(UVec2::new(18,12));
        f.grid_origin=IVec2::new(8,22);
        let g=GridGeometry {width:1,height:1,tile_width:8.,tile_height:8.,origin_x:0.,origin_z:0.};
        let mut mesh=TerrainMeshData {authored_cells:vec![None],footing_heights:vec![0.],..Default::default()};
        let shape=crate::profile::shape_for_source_on_map("MnWinonaFieldStation",&f.tiles[0].source);
        assert!(append_floor_cell(&mut mesh,&f,&[&f.tiles[0]],&g,0,shape));
        assert_eq!(mesh.footing_heights,[0.]);
        assert_eq!(mesh.authored_cells,[Some("northstar/winona-survey-floor")]);
        assert!(mesh.solid.positions.iter().all(|p|p[1]==0.));
        assert_eq!(mesh.solid.uvs,[[84114.,31680.],[84114.,31688.],[84122.,31688.],[84122.,31680.]]);
        assert!(mesh.textured.positions.is_empty());
        f.grid_origin=IVec2::new(8,18);
        let mut other=TerrainMeshData {authored_cells:vec![None],footing_heights:vec![0.],..Default::default()};
        assert!(!append_floor_cell(&mut other,&f,&[&f.tiles[0]],&g,0,shape));
    }
    #[test]
    fn native_lab_annex_dry_masonry_owns_only_expanded_walkable_floor() {
        let mut source = source_with_tile(1, 0, 0, 16);
        source.tileset_id = "mn_echo_survey".into();
        assert!(dry_source("MnWinonaFieldStation", &source));
        assert!(!dry_source("UnreviewedSurveyRoom", &source));
        assert_eq!(floor_style(&source), Some(LabFloor::Annex));
        let g = GridGeometry {
            width: 1,
            height: 1,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        for (pos, accepted) in [
            ([20, 4], true),
            ([32, 16], true),
            ([24, 8], false),
            ([16, 4], false),
            ([20, 0], false),
            ([20, 20], false),
        ] {
            let mut f = frame(1, 1, vec![source.clone()]);
            f.map_id = "MnWinonaFieldStation".into();
            f.source_map_size_core_tiles = Some(UVec2::new(18, 12));
            f.grid_origin = IVec2::from_array(pos);
            let mut mesh = TerrainMeshData {
                authored_cells: vec![None],
                footing_heights: vec![0.],
                ..Default::default()
            };
            let shape = crate::profile::shape_for_source_on_map("MnWinonaFieldStation", &source);
            assert!(matches!(shape, crate::profile::CellShape::Flat));
            assert_eq!(
                append_floor_cell(&mut mesh, &f, &[&f.tiles[0]], &g, 0, shape),
                accepted,
                "{pos:?}"
            );
            assert_eq!(!mesh.solid.positions.is_empty(), accepted);
            assert!(mesh.solid.positions.iter().all(|p| p[1] == 0.));
            assert!(mesh.textured.positions.is_empty());
            assert_eq!(mesh.footing_heights, [0.]);
        }
        source.tile_index = 20;
        assert!(!dry_source("MnWinonaFieldStation", &source));
    }
    #[test]
    fn native_lab_stone_diamond_and_doorway_partition_only_authenticated_level_floor() {
        use crate::profile::CellShape;
        let source = |b, c, r, t| {
            let mut source = source_with_tile(b, c, r, t);
            source.tileset_id = "mn_echo_survey".into();
            source
        };
        // Full native floor, entry diamond and pale landing; fixture glyphs,
        // warp-carpet exact phases get their woven material; unproven donors stay native.
        assert_eq!(floor_style(&source(0x53, 0, 0, 214)), Some(LabFloor::Stone));
        assert_eq!(
            floor_style(&source(0x4c, 0, 0, 216)),
            Some(LabFloor::Diamond)
        );
        assert_eq!(
            floor_style(&source(0x4b, 0, 0, 230)),
            Some(LabFloor::Landing)
        );
        assert_eq!(floor_style(&source(0x4d, 0, 2, 2)), Some(LabFloor::EntranceMat));
        assert_eq!(floor_style(&source(0x4d, 0, 3, 18)), Some(LabFloor::EntranceMat));
        assert_eq!(floor_style(&source(0x59, 0, 0, 199)), None);
        assert_eq!(floor_style(&source(0x53, 0, 0, 213)), None);
        assert_eq!(
            floor_style(&source(0x62, 2, 1, 230)),
            Some(LabFloor::Landing)
        );
        let g = GridGeometry {
            width: 1,
            height: 1,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        for (block, tile) in [(0x53, 214), (0x4c, 216), (0x4b, 230)] {
            let mut f = frame(1, 1, vec![source(block, 0, 0, tile)]);
            f.map_id = "MnWinonaFieldStation".into();
            f.source_map_size_core_tiles = Some(UVec2::new(18, 12));
            f.grid_origin = IVec2::ZERO;
            let mut mesh = TerrainMeshData {
                authored_cells: vec![None],
                footing_heights: vec![0.],
                ..Default::default()
            };
            let native_shape =
                crate::profile::shape_for_source_on_map("MnWinonaFieldStation", &f.tiles[0].source);
            assert!(matches!(
                native_shape,
                CellShape::Flat | CellShape::PlaneAt { height: 0. }
            ));
            assert!(append_floor_cell(
                &mut mesh,
                &f,
                &[&f.tiles[0]],
                &g,
                0,
                native_shape
            ));
            assert_eq!(
                mesh.authored_cells[0],
                Some("northstar/winona-survey-floor")
            );
            assert_eq!(mesh.footing_heights, [0.]);
            assert!(mesh.textured.positions.is_empty());
            assert!(mesh.solid.positions.iter().all(|p| p[1] == 0.));
            assert!(
                mesh.solid
                    .uvs
                    .iter()
                    .all(|&uv| uv == crate::scenery_finish::SOURCE_PAINT_UV)
            );
            let area: f32 = mesh
                .solid
                .indices
                .chunks_exact(3)
                .map(|tri| {
                    let a = Vec3::from_array(mesh.solid.positions[tri[0] as usize]);
                    let b = Vec3::from_array(mesh.solid.positions[tri[1] as usize]);
                    let c = Vec3::from_array(mesh.solid.positions[tri[2] as usize]);
                    (b - a).cross(c - a).y * 0.5
                })
                .sum();
            assert!(
                (area - 64.).abs() < 0.001,
                "one partition, no coplanar overlays: {area}"
            );
            assert!(!append_floor_cell(
                &mut mesh,
                &f,
                &[&f.tiles[0]],
                &g,
                0,
                CellShape::Flat
            ));
            mesh.authored_cells[0] = None;
            f.tiles[0].priority = true;
            assert!(!append_floor_cell(
                &mut mesh,
                &f,
                &[&f.tiles[0]],
                &g,
                0,
                CellShape::Flat
            ));
            f.tiles[0].priority = false;
            f.grid_origin = IVec2::new(1, 0);
            assert!(!append_floor_cell(
                &mut mesh,
                &f,
                &[&f.tiles[0]],
                &g,
                0,
                CellShape::Flat
            ));
            f.grid_origin = IVec2::ZERO;
            f.map_id = "UnreviewedSurveyAnnex".into();
            assert!(!append_floor_cell(
                &mut mesh,
                &f,
                &[&f.tiles[0]],
                &g,
                0,
                CellShape::Flat
            ));
        }
    }

    #[test]
    fn expanded_winona_annex_five_blocked_lots_own_exact_geometry_and_keep_read_access() {
        // The exact installed 1227-service-interiors plan's east four
        // block columns, including the real single chart lot and south
        // wall. The 80 fixture subtiles are not the walkable study floor.
        let blocks = [
            [0, 0, 0, 0],
            [1, 1, 1, 1],
            [1, 0, 1, 1],
            [1, 1, 1, 1],
            [1, 1, 1, 1],
            [0, 0, 0, 0],
        ];
        let g = GridGeometry {
            width: 16,
            height: 24,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let mut f = frame(
            16,
            24,
            (0..16 * 24)
                .map(|i| {
                    let x = i % 16;
                    let z = i / 16;
                    let id = blocks[z / 4][x / 4];
                    let mut s = source_with_tile(
                        id,
                        (x % 4) as u8,
                        (z % 4) as u8,
                        if id == 0 { 0 } else { 16 },
                    );
                    s.tileset_id = "mn_echo_survey".into();
                    s
                })
                .collect(),
        );
        f.map_id = "MnWinonaFieldStation".into();
        f.source_map_size_core_tiles = Some(UVec2::new(18, 12));
        f.grid_origin = IVec2::new(20, 0);
        let run = |f: &VisualWorldFrame| {
            let mut mesh = TerrainMeshData {
                authored_cells: vec![None; 384],
                footing_heights: vec![0.; 384],
                ..Default::default()
            };
            let mut claimed = vec![false; 384];
            let other = claimed.clone();
            append(
                &mut mesh,
                f,
                &f.tiles.iter().collect::<Vec<_>>(),
                &g,
                &mut claimed,
                &other,
                &other,
                &other,
            );
            (mesh, claimed)
        };
        let (m, c) = run(&f);
        assert_eq!(c.iter().filter(|&&v| v).count(), 80);
        for i in 0..384 {
            let x = i % 16;
            let z = i / 16;
            assert_eq!(c[i], z < 4 || (4..8).contains(&x) && (8..12).contains(&z));
        }
        assert_eq!(m.authored_cells[0], Some("northstar/winona-annex-map"));
        assert_eq!(m.authored_cells[4], Some("northstar/winona-annex-radio"));
        assert_eq!(
            m.authored_cells[8],
            Some("northstar/winona-annex-equipment")
        );
        assert_eq!(
            m.authored_cells[12],
            Some("northstar/winona-annex-cupboard")
        );
        assert_eq!(
            m.authored_cells[8 * 16 + 4],
            Some("northstar/winona-annex-chart")
        );
        assert!(m.footing_heights.iter().all(|&v| v == 0.));
        // Original read event (10,1) approaches from its southern floor
        // (10,2): no model consumed it or extends into any open aisle.
        assert!(!c[4 * 16]);
        for p in &m.solid.positions {
            assert!(
                (0.0..128.).contains(&p[0])
                    && ((0.0..=32.).contains(&p[2])
                        || (32.0..=64.).contains(&p[0]) && (64.0..=96.).contains(&p[2]))
            );
        }
        // Both actual source-chart atlas panels now have upright/sloped
        // depth; neither can accidentally become the old floor sticker.
        assert!(m.textured.positions.iter().any(|v| v[1] > 20.));
        assert!(
            m.textured
                .positions
                .iter()
                .any(|v| v[2] >= 64. && v[1] > 10.)
        );
        f.tiles[8 * 16 + 4].source.tile_index = 1;
        let (_, changed) = run(&f);
        assert_eq!(changed.iter().filter(|&&v| v).count(), 64);
        assert!(!changed[8 * 16 + 4]);
    }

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
        assert_eq!(c.iter().filter(|&&v| v).count(), 32 * 4 + 16 + 8 * 3);
        assert_eq!(mesh.authored_cells[2 * 40 + 10], Some("northstar/winona-lake-window"));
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
