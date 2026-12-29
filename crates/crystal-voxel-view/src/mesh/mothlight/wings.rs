//! Each two-by-two bay is a blocked source metatile. Signs, exam beds
//! and large displays span two bays and require both halves.

use bevy::math::{Quat, Vec3};
use crystal_render_api::VisualTile;
use crystal_render_api::station_hall::Station;
use crystal_render_api::timber;

use super::{Joinery, parquet};
use crate::mesh::housewares::{self, Prop, Stand, Suite};
use crate::mesh::{GridGeometry, TerrainMeshData};

type Names = [&'static str; 4];

pub(super) fn append(
    mesh: &mut TerrainMeshData,
    cells: &[&VisualTile],
    grid: &GridGeometry,
    claimed: &mut [bool],
    reserved: &[bool],
    index: usize,
    map: &str,
    origin_z: i32,
    underlay: Option<parquet::Deck>,
) {
    let source = &cells[index].source;
    let (x, z) = (index % grid.width, index / grid.width);
    if source.subtile_row != 0 || source.subtile_column != 0 || z + 4 > grid.height {
        return;
    }
    let station = Station::named(map).filter(|_| source.tileset_id.as_ref() == "train_station");
    let backing = if station.is_some() { 0x0f } else { 0 };
    let block = |offset: usize| -> Option<Names> {
        if x + offset + 4 > grid.width {
            return None;
        }
        let first = index + offset;
        let code = cells[first].source.tile_index;
        let names = timber::bay(code)?;
        for j in 0..16 {
            let i = first + j / 4 * grid.width + j % 4;
            let s = &cells[i].source;
            if claimed[i] || reserved[i] || mesh.authored_cells[i].is_some()
                || s.tileset_id != source.tileset_id || s.metatile_id != backing || s.tile_index != code
                || usize::from(s.subtile_column) != j % 4 || usize::from(s.subtile_row) != j / 4
            {
                return None;
            }
        }
        Some(names)
    };
    let Some(names) = block(0) else { return };
    let clinic = source.tileset_id.starts_with("mn_clinic_");
    let set = if clinic {
        Bay::clinic(names, block(4), origin_z + z as i32)
    } else if source.tileset_id.starts_with("mn_shop_") {
        Bay::shop(map, names, block(4))
    } else if let Some(stop) = station
        && stop.call_desk().is_some()
        && names == ["capitalSchedule", "capitalBuzzerL", "capitalDrawer", "capitalBuzzerR"]
    {
        let turn = if stop == Station::StCloud { 1. } else { -1. };
        let desk = Prop::new(Suite::CallCounter, "Bell", [0.; 3])
            .turned(turn * std::f32::consts::FRAC_PI_2, 1.);
        Some(Bay { pieces: vec![desk], ..Bay::default() })
    } else {
        None
    };
    let Some(set) = set else { return };
    if set.pieces.iter().any(|item| !item.ready()) {
        return;
    }
    let width = if set.wide { 8 } else { 4 };
    for dz in 0..4 {
        for dx in 0..width {
            let i = index + dz * grid.width + dx;
            claimed[i] = true;
            mesh.authored_cells[i] = Some("northstar/service");
        }
    }
    let mut bench = Joinery { mesh, grid: *grid, underlay, x, z };
    if clinic {
        clinic_floor(&mut bench, cells, width);
    } else {
        bench.floor(width, 4);
    }
    let unit = housewares::unit(grid);
    let at = Vec3::from_array(bench.point([width as f32 * 0.5, 0., 2.]));
    let out = &mut bench.mesh.solid;
    let start = out.positions.len();
    for part in &set.pieces {
        part.install(out, at, unit);
    }
    for (stand, offset) in set.stands {
        stand.attach(out, at + offset * unit, unit, Quat::IDENTITY);
    }
    out.cutaway_ranges.push(start..out.positions.len());
}

// The next course in both treatment-room layouts is original porcelain,
// with no equipment or decoration. Keep that same phase under each bay.
fn clinic_floor(bench: &mut Joinery<'_>, cells: &[&VisualTile], width: usize) {
    let grid = &bench.grid;
    let row = bench.z + 4;
    let tile = (row + 4 <= grid.height) && (0..4).all(|z| {
        (0..width).all(|x| {
            let s = &cells[(row + z) * grid.width + bench.x + x].source;
            (s.tileset_id.as_ref() == "pokecenter" || s.tileset_id.starts_with("mn_clinic_"))
                && s.metatile_id == 4
                && usize::from(s.subtile_row) == z
                && usize::from(s.subtile_column) == x % 4
        })
    });
    let w = width as f32;
    if tile {
        bench.mat([0., 0., w, 4.], 0., [0., 4., w, 8.]);
        return;
    }
    // A cropped camera may stop at the cabinet's feet.
    bench.face([[0., 0., 0.], [0., 0., 4.], [w, 0., 4.], [w, 0., 0.]], [0.46, 0.72, 0.62]);
}

#[derive(Default)]
struct Bay {
    pieces: Vec<Prop>,
    stands: Vec<(Stand, Vec3)>,
    wide: bool,
}

impl Bay {
    fn clinic(names: Names, next: Option<Names>, row: i32) -> Option<Self> {
        use Suite::{ClinicTrim, FirstAid, HealthDesk, Hearth, Monitors, Pharmacy, Recovery};

        let mut set = Self::default();
        match (names[0], row) {
            ("clinicMonitor" | "clinicConsole", 0) => set.piece(HealthDesk, "PulseDesk", [0.; 3]),
            ("clinicMonitor", 8) => set.piece(HealthDesk, "Cart", [0.; 3]),
            ("medStorageA", 0) => set.piece(Pharmacy, "Lockers", [0.; 3]),
            ("medSupplyKitA", 0) => set.piece(Pharmacy, "Supplies", [0.; 3]),
            ("rangerAidA", 0) => {
                set.piece(FirstAid, "Cot", [0.; 3]);
                set.pieces.push(
                    Prop::new(FirstAid, "Satchel", [0., 19.739, -7.826]).turned(0., 0.851),
                );
            }
            ("rangerStoveA", 0) => {
                set.piece(FirstAid, "Stove", [0.; 3]);
                set.pieces.extend([
                    Prop::new(Hearth, "Coals", [4.635, 6.831, -5.914]).turned(0., 0.919),
                    Prop::new(FirstAid, "Satchel", [-2.611, 5.272, 8.812]).turned(-0.027, 0.821),
                ]);
            }
            ("medEcgA", 0) if next?[0] == "medEcgC" => {
                set.wide = true;
                set.piece(Monitors, "Telemetry", [0.; 3]);
                set.piece(Monitors, "Trace", [0.; 3]);
            }
            ("si_exam_0_0", 8) if next?[0] == "si_exam_2_0" => {
                set.wide = true;
                for part in ["Examination", "Bedside", "Daylight"] {
                    set.piece(Recovery, part, [0.; 3]);
                }
            }
            _ => return None,
        }
        if row == 0 {
            if set.wide {
                for x in [-16., 16.] {
                    set.piece(ClinicTrim, "Fanlight", [x, 0., 0.]);
                }
            } else {
                set.piece(ClinicTrim, "Fanlight", [0.; 3]);
            }
        }
        Some(set)
    }

    fn piece(&mut self, suite: Suite, name: &'static str, at: [f32; 3]) {
        self.pieces.push(Prop::new(suite, name, at));
    }

    fn run(&mut self, map: &str, overflow: f32, names: Names) -> Option<()> {
        for (offset, name) in [(-8., names[2]), (8., names[3])] {
            let x = overflow + offset;
            self.piece(Suite::RetailWall, "Wainscot", [x, 0., -8.]);
            let stand = Stand::stocked(map, name, false, false)?;
            self.stands.push((stand, Vec3::new(x, 0., 8.)));
        }
        Some(())
    }

    fn shop(map: &str, names: Names, next: Option<Names>) -> Option<Self> {
        use Suite::{DryGoods, Outfit, Outfitter, RetailWall};

        let mut set = Self::default();
        match names {
            ["rangerCrownL", "rangerCrownL", ..] => {
                set.run(map, 0., names)?;
                set.piece(RetailWall, "Scallop3", [-8., 0., -8.]);
                set.piece(RetailWall, "OilLamp", [8., 0., -8.]);
            }
            [name, _, _, _] if name.starts_with("si_sign_") => {
                let right = next?;
                let label = match (name, right[0]) {
                    ("si_sign_TACKLE0", "si_sign_TACKLE2") => "TACKLE",
                    ("si_sign_ITEMS0", "si_sign_ITEMS2") => "ITEMS",
                    ("si_sign_TRAIL_KIT0", "si_sign_TRAIL_KIT2") => "TRAIL KIT",
                    ("si_sign_SUPPLIES0", "si_sign_SUPPLIES2") => "SUPPLIES",
                    _ => return None,
                };
                set.wide = true;
                set.run(map, -16., names)?;
                set.run(map, 16., right)?;
                set.piece(Suite::Directory, label, [0., 0., -8.]);
            }
            ["rangerBag", "rangerCoat", ..] => {
                set.piece(Outfit, "Coatrack", [0.; 3]);
                set.pieces.extend([
                    Prop::new(DryGoods, "storePack", [-7.215, 8.839, -4.427]).turned(0., 0.839),
                    Prop::new(Outfitter, "boots", [-6.243, 5.859, 7.91]).turned(0., 0.835),
                ]);
            }
            ["districtTackleRackA", ..] => {
                set.piece(Outfit, "Rods", [0.; 3]);
                set.pieces.extend([
                    Prop::new(Outfitter, "float", [-6.29, 5.854, 8.085]).turned(0.036, 0.921),
                    Prop::new(Outfitter, "bait", [6.873, 5.863, 8.141]).turned(-0.093, 0.716),
                ]);
            }
            [a, b, "rangerShelvesBaseL", "rangerShelvesBaseR"] => {
                let warm = matches!(a, "storeHarvest" | "storePreserves" | "storeBread");
                set.piece(Outfit, if warm { "Produce" } else { "Display" }, [0.; 3]);
                for (side, key) in [(-1., a), (1., b)] {
                    let (suite, node, scale) = Stand::sample(key)?;
                    let size = if node == "storeLantern" { 0.844 } else { 0.91 };
                    let at = [side * 6.734, 9.607, -0.084];
                    set.pieces.push(Prop::new(suite, node, at).turned(side * 0.163, scale * size));
                }
            }
            _ => return None,
        }
        Some(set)
    }
}
