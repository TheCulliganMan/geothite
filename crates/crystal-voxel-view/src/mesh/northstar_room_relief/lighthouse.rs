//! Grand Marais and Split Rock. Each entry, quarters and lantern gallery
//! has its own floor, windows and stations on the native solid footprints.
use std::f32::consts::{FRAC_PI_2, PI};

use bevy::math::{Quat, Vec3};

use super::{GridGeometry, Kit, Plan, Plot, TerrainMeshData, installation, plans};
use crate::mesh::housewares::{Prop, Suite};

#[path = "lighthouse/optic.rs"]
mod optic;
pub(crate) use optic::beacon;

#[derive(Clone, Copy)]
struct Station {
    suite: Suite,
    name: &'static str,
    role: u8,
    block: u16,
    rect: [usize; 4],
}

impl Station {
    const fn new(suite: Suite, name: &'static str, role: u8, rect: [usize; 4]) -> Self {
        Self { suite, name, role, rect, block: 0x3e }
    }

    const fn on(mut self, block: u16) -> Self {
        self.block = block;
        self
    }

    fn covers(&self, x: usize, z: usize) -> bool {
        let [west, north, w, h] = self.rect;
        (west..west + w).contains(&x) && (north..north + h).contains(&z)
    }

    fn complete(&self, p: &Plan) -> bool {
        let [x, z, w, h] = self.rect;
        (z..z + h).all(|j| (x..x + w).all(|i| p.cell(i, j) == Some((self.block, self.role))))
    }

    fn furnishings(&self) -> Vec<Prop> {
        let prop = Prop::new(self.suite, self.name, [0.; 3]);
        match self.name {
            "Bedside" => vec![
                prop,
                Prop::new(Suite::Study, "clock", [0., 7.658, -3.22]).turned(0., 0.719),
            ],
            // The modern scope looks back west at the town.
            "BreakwaterScope" => vec![prop.turned(1.627, 1.)],
            _ => vec![prop],
        }
    }
}

const MARAIS_ENTRY: &[Station] = &[
    Station::new(Suite::Binnacle, "HarborMeter", b'M', [6, 4, 2, 2]).on(0x47),
    Station::new(Suite::Binnacle, "Feed", b'M', [10, 4, 2, 2]),
];
const CLIFF_ENTRY: &[Station] = &[
    Station::new(Suite::Brasswork, "TrialLight", b'M', [8, 4, 2, 2]).on(0x2f),
    Station::new(Suite::Brasswork, "Drive", b'M', [12, 4, 2, 2]),
    Station::new(Suite::Brasswork, "FogSignal", b'M', [12, 6, 2, 2]),
];
const MARAIS_HOME: &[Station] = &[
    Station::new(Suite::Keeper, "DutyCot", b'B', [3, 4, 2, 2]),
    Station::new(Suite::Keeper, "Bedside", b'D', [5, 4, 1, 2]),
    Station::new(Suite::Keeper, "WatchDesk", b'D', [10, 4, 2, 2]),
    Station::new(Suite::Watchroom, "StormLockers", b'C', [12, 4, 2, 2]),
    Station::new(Suite::Watchroom, "AirHandler", b'D', [4, 8, 2, 2]),
    Station::new(Suite::Pilotage, "ClimbDeck", b'D', [10, 8, 2, 2]),
];
const CLIFF_HOME: &[Station] = &[
    Station::new(Suite::Keeper, "Study", b'D', [8, 4, 2, 2]),
    Station::new(Suite::Watchroom, "Library", b'C', [2, 6, 2, 2]),
    Station::new(Suite::Keeper, "CliffBed", b'B', [10, 6, 2, 2]),
    Station::new(Suite::Watchroom, "Linen", b'C', [12, 6, 2, 2]),
    Station::new(Suite::Pilotage, "Tram", b'D', [4, 8, 2, 2]),
    Station::new(Suite::Watchroom, "Range", b'C', [12, 8, 2, 2]),
];
const MARAIS_DECK: &[Station] = &[
    Station::new(Suite::Optics, "BreakwaterScope", b'M', [10, 8, 1, 1]),
    Station::new(Suite::Binnacle, "Voltage", b'M', [3, 10, 1, 2]),
    Station::new(Suite::Binnacle, "Breaker", b'M', [10, 10, 1, 2]),
];
const CLIFF_DECK: &[Station] = &[
    Station::new(Suite::Optics, "Calibration", b'M', [12, 2, 2, 2]),
    Station::new(Suite::Optics, "CliffScope", b'M', [12, 8, 1, 1]),
    Station::new(Suite::Optics, "ShoreModel", b'M', [12, 9, 2, 1]),
    Station::new(Suite::Optics, "Chart", b'M', [2, 10, 2, 2]),
    Station::new(Suite::Brasswork, "Winder", b'M', [12, 10, 2, 2]),
];

#[derive(Clone, Copy)]
struct Level {
    modern: bool,
    stations: &'static [Station],
    view: &'static str,
    windows: [usize; 2],
    floor: u8,
    field: u16,
}

fn level(p: &Plan) -> Option<Level> {
    if p.bank != "lighthouse" {
        return None;
    }
    let (stations, view, windows, floor, field) = match (p.map.as_str(), p.width, p.height) {
        ("MnGrandMaraisLighthouse", 14, 10) => (MARAIS_ENTRY, "pierView6x0", [2, 6], 26, 0x44),
        ("MnR11SplitRockLighthouse", 16, 10) => (CLIFF_ENTRY, "cliffView4x0", [4, 4], 0, 0x4d),
        ("MnGrandMaraisLighthouseQuarters", 16, 12) => (MARAIS_HOME, "pierView4x0", [6, 4], 27, 0x27),
        ("MnR11SplitRockLighthouseQuarters", 16, 12) => (CLIFF_HOME, "cliffView4x0", [6, 4], 28, 0x27),
        ("MnGrandMaraisLighthouseLantern", 14, 14) => (MARAIS_DECK, "pierView8x0", [4, 8], 45, 0x27),
        ("MnR11SplitRockLighthouseLantern", 16, 14) => (CLIFF_DECK, "cliffView8x0", [4, 8], 46, 0x27),
        _ => return None,
    };
    let modern = p.style == "marais";
    (modern || p.style == "splitrock").then_some(Level {
        modern, stations, view, windows, floor, field,
    })
}

pub(super) fn floor(p: &Plan, x: usize, z: usize) -> Option<u8> {
    let level = level(p)?;
    let (block, role) = p.cell(x, z)?;
    // The quartered oak medallions and the steel sill have their own drawings.
    let inlay = matches!((level.modern, p.height, x / 2, z / 2),
        (true, 10, 1, 3) | (false, 10, 2, 3) | (false, 12, 4, 3)
        | (false, 12, 1, 4) | (true, 12, 3 | 4, 4));
    let plain = role == b'.' && block == level.field && !inlay;
    let lens = role == b'L' && block == 0x3e && p.height == 14;
    let station = level.stations.iter().any(|s| s.covers(x, z) && s.complete(p));
    (plain || lens || station).then_some(level.floor)
}

const IRON: [f32; 3] = [0.08, 0.14, 0.19];
const SILVER: [f32; 3] = [0.39, 0.55, 0.61];
const GOLD: [f32; 3] = [0.74, 0.46, 0.16];
const OAK: [f32; 3] = [0.38, 0.20, 0.10];

impl Level {
    fn colors(self) -> ([f32; 3], [f32; 3]) {
        if self.modern { ([0.58, 0.72, 0.74], SILVER) } else { ([0.73, 0.67, 0.51], OAK) }
    }

    fn pane(self, p: &Plan, x: usize, z: usize) -> bool {
        let [west, width] = self.windows;
        if z != 1 || !(west..west + width).contains(&x) {
            return false;
        }
        let block = if self.modern && p.height == 10 { 0x41 + (x - west) as u16 / 2 } else { 0x29 };
        p.cell(x, z) == Some((block, b'W'))
    }
}

pub(super) fn wall(k: &mut Kit<'_>, p: &Plan) -> bool {
    let Some(level) = level(p) else { return false };
    let (x, z) = (k.plot.x, k.plot.z);
    let Some((block, b'W')) = p.cell(x, z) else { return false };
    let (body, cap) = level.colors();
    if level.pane(p, x, z) {
        // Leave seven pixels behind each mullion for the separate headlands.
        // The native panel remains visible even if the long view is cropped.
        k.block([0., 16., 0., 30., 0.1, 5.11], body);
        k.block([0., 16., 8., 25., 5.11, 5.47], [0.18, 0.42, 0.57]);
        let at = Vec3::from_array(k.point([8., 0., 12.73]));
        let unit = Vec3::from_array(k.scale);
        let sash = if level.modern { "PierSash" } else { "CliffSash" };
        Suite::ShoreGlass.attach(&mut k.mesh.solid, sash, at, unit, Quat::IDENTITY);
        if p.height == 14 && x + 5 == p.width {
            let panel = if level.modern { "Readout" } else { "Clockwork" };
            let at = at + Vec3::new(0., 16.927, 1.121) * unit;
            Suite::Binnacle.attach(&mut k.mesh.solid, panel, at, unit, Quat::IDENTITY);
        }
        return true;
    }
    if z < 2 {
        let recess = if z == 1 && p.cell(x, 2).is_some_and(|(block, _)| block == 9) {
            2.64
        } else {
            0.
        };
        k.block([0., 16., 0., 29.4, 0.1, 15.3 - recess], body);
        for y in [1.2, 8.1, 26.68, 29.37] {
            k.block([0., 16., y - 0.61, y + 0.61, 0.1, 15.68 - recess], cap);
            k.block([0., 16., y, y + 0.3, 15.68 - recess, 15.86 - recess], GOLD);
        }
        if level.modern {
            for x in [0.4, 14.9] {
                k.block([x, x + 0.62, 8.72, 26.05, 15.29 - recess, 15.69 - recess], SILVER);
            }
        } else {
            for (i, y) in [8.8, 13.06, 17.32, 21.58].into_iter().enumerate() {
                let seam = if i % 2 == 0 { 5. } else { 10. };
                let mortar = [0.44, 0.38, 0.29];
                k.block([0., 16., y, y + 0.19, 15.29 - recess, 15.49 - recess], mortar);
                k.block([seam, seam + 0.22, y + 0.19, y + 4.26, 15.29 - recess, 15.49 - recess], mortar);
            }
        }
    } else if block != 0x45 {
        parapet(k, p, level);
    } else {
        let h = if z + 2 >= p.height { 2.4 } else { 5.6 };
        k.block([0., 16., 0., h - 0.6, 0.2, 15.6], body);
        k.block([0., 16., h - 0.6, h, 0., 16.], cap);
        k.block([0., 16., 0.6, 1.2, 15.6, 15.9], cap);
        k.front([2., 14., 1.2, 5., 15.92]);
    }
    true
}

fn parapet(k: &mut Kit<'_>, p: &Plan, level: Level) {
    let (x, z) = (k.plot.x, k.plot.z);
    let front = z + 2 >= p.height;
    let (next, angle) = if front {
        ((x, z - 1), PI)
    } else if x < p.width / 2 {
        ((x + 1, z), FRAC_PI_2)
    } else {
        ((x - 1, z), -FRAC_PI_2)
    };
    let turn = Quat::from_rotation_y(angle);
    let (body, _) = level.colors();
    let foot = if front { 1.1 } else { 2.8 };
    k.block([0., 16., 0., foot, 0.1, 15.9], body);
    let at = Vec3::from_array(k.point([8., foot, 8.]));
    let scale = Vec3::from_array(k.scale);
    let (coping, rail, post) = if level.modern {
        ("PierCoping", "PierRail", "PierPost")
    } else {
        ("CliffCoping", "CliffRail", "CliffPost")
    };
    Suite::Breakwater.attach(&mut k.mesh.solid, coping, at, scale, turn);
    if p.role(next.0, next.1) != b'W' {
        Suite::Breakwater.attach(&mut k.mesh.solid, rail, at, scale, turn);
        if !front && z % 4 == 2 {
            let lamp = at + turn * Vec3::NEG_Z * scale * 1.14;
            Suite::Breakwater.attach(&mut k.mesh.solid, post, lamp, scale, turn);
        }
    }
}

pub(super) fn furniture(k: &mut Kit<'_>, p: &Plan) -> bool {
    let Some(level) = level(p) else { return false };
    let (x, z) = (k.plot.x, k.plot.z);
    let Some((id, role)) = p.cell(x, z) else { return false };
    // Native stairs remain flat, including the quarter that owns the warp.
    if id == 9 {
        k.top(0.02);
        return true;
    }
    if !matches!(role, b'D' | b'B' | b'C' | b'M' | b'L') {
        return false;
    }
    if floor(p, x, z).is_some() {
        return true;
    }
    // Some quarters describe the solid half of an approach or the tower
    // perimeter, with the other half left open. Keep these returns low.
    k.top(0.02);
    let (body, cap) = level.colors();
    if matches!((level.modern, p.height, id, x, z),
        (true, 10, 0x49, 7, 6 | 7) | (false, 10, 0x4e, 3, 4 | 5))
    {
        k.block([0.4, 15.6, 0.025, 0.9, 0., 16.], IRON);
        k.block([2., 14., 0.9, 2.7, 0., 16.], cap);
        k.block([1.45, 14.55, 2.7, 3.1, 0., 16.], GOLD);
    } else if id == 0x3e && matches!((level.modern, p.height, x, z),
        (true, 12, 2, 4) | (true, 12, 3 | 12, 6..=8)
        | (true, 14, 2 | 3 | 11, 8) | (true, 14, 3 | 10, 9)
        | (false, 14, 13, 8))
    {
        k.block([0., 16., 0.025, 2.35, 0., 16.], body);
        k.block([0., 16., 2.35, 2.65, 0., 16.], cap);
    }
    true
}

pub(super) fn append(mesh: &mut TerrainMeshData, grid: &GridGeometry, plots: &[Plot]) {
    let Some(p) = plots.first().map(|v| &plans()[v.plan]) else { return };
    let Some(level) = level(p) else { return };
    let [x, width] = level.windows;
    if (x..x + width).all(|i| level.pane(p, i, 1)) {
        installation::place_with(
            mesh, grid, plots, b'W', [x, 1, width, 1], 0., &[],
            |out, pivot, unit| {
                let at = pivot + Vec3::Z * 4.73 * unit;
                Suite::ShoreGlass.view(out, level.view, at, unit, Quat::IDENTITY);
            },
        );
    }
    for x in (0..p.width).step_by(2) {
        if (x..x + 2).all(|i| p.cell(i, 2).is_some_and(|(block, _)| block == 9)) {
            let landing = if level.modern { "PierLanding" } else { "CliffLanding" };
            installation::place(
                mesh, grid, plots, b'W', [x, 1, 2, 1], 0.,
                &[Prop::new(Suite::Breakwater, landing, [0., 0., 5.36])],
            );
        }
    }
    for station in level.stations {
        if station.complete(p) {
            installation::place(
                mesh, grid, plots, station.role, station.rect, 0.13, &station.furnishings(),
            );
        }
    }
    optic::install(mesh, grid, plots, p);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::SurfaceMeshData;

    #[test]
    fn six_tower_levels_cover_only_their_exact_native_sites() {
        let towers: Vec<_> = plans().iter().filter(|p| p.bank == "lighthouse").collect();
        assert_eq!(towers.len(), 6);
        for p in towers {
            let level = level(p).expect("tower layout");
            let [left, span] = level.windows;
            assert!((left..left + span).all(|x| level.pane(p, x, 1)));
            assert!(Suite::ShoreGlass.has(level.view));
            for station in level.stations {
                assert!(station.complete(p), "{} {}", p.map, station.name);
                let [x, z, w, h] = station.rect;
                if station.name.ends_with("Scope") {
                    assert_eq!([x, z, w, h], [p.width - 4, 8, 1, 1]);
                }
                let mut mesh = SurfaceMeshData::default();
                for piece in station.furnishings() {
                    assert!(piece.ready(), "{}", station.name);
                    piece.install(&mut mesh, Vec3::ZERO, Vec3::ONE);
                }
                assert!(!mesh.positions.is_empty());
                assert!(mesh.positions.iter().all(|&[a,b,c]|
                    a.abs() <= 8. * w as f32 && c.abs() <= 8. * h as f32
                        && (-0.05..=19.1).contains(&b)
                ), "{}", station.name);
            }
            let (mut stairs, mut lens) = (0, 0);
            for z in 0..p.height {
                for x in 0..p.width {
                    let (block, role) = p.cell(x, z).expect("source square");
                    let count = level.stations.iter().filter(|s| s.covers(x, z)).count();
                    assert!(count <= 1);
                    if block == 9 {
                        stairs += 1;
                        assert_eq!(count, 0);
                        assert!(floor(p, x, z).is_none());
                    }
                    if role == b'L' {
                        lens += 1;
                        assert_eq!((block, count), (0x3e, 0));
                    }
                }
            }
            assert_eq!(stairs, if p.height == 12 { 8 } else { 4 });
            assert_eq!(lens, match (p.height, level.modern) {
                (14, true) => 4,
                (14, false) => 16,
                _ => 0,
            });
            if p.height == 14 {
                assert_eq!(p.cell(p.width - 5, 1), Some((0x29, b'W')));
            }
        }
    }

    #[test]
    fn offset_bed_logbooks_and_approaches_retain_their_locations() {
        assert_eq!(MARAIS_HOME[0].rect, [3, 4, 2, 2]);
        assert_eq!(MARAIS_HOME[5].rect, [10, 8, 2, 2]);
        assert_eq!(CLIFF_HOME[4].rect, [4, 8, 2, 2]);
        for (map, block, x, z) in [
            ("MnGrandMaraisLighthouse", 0x49, 7, 6),
            ("MnR11SplitRockLighthouse", 0x4e, 3, 4),
        ] {
            let p = plans().iter().find(|p| p.map == map).expect("lobby");
            assert_eq!(p.cell(x, z), Some((block, b'M')));
            assert_eq!(p.cell(x - 1, z), Some((block, b'.')));
            assert!(floor(p, x - 1, z).is_none());
        }
    }
}
