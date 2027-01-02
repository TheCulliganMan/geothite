//! No. 8 station and Montana siding. Fixtures face across the main
//! camera axis and stay behind the playable floor and both trainers.
use bevy::math::{Vec2, Vec3};
use bevy::prelude::{Component, DetectChangesMut, Query, Res, Transform};
use crystal_render_api::{SoudanStation, VisualBattleEnvironment, VisualBattleFrame, VisualSoudan};

use super::super::triangle;
use super::SurfaceMeshData;
use crate::battle_layout::BattleSceneLayout;

type Color = [f32; 4];
const RUST: Color = [0.48, 0.107, 0.049, 1.0];
const PAINT: Color = [0.088, 0.22, 0.205, 1.0];
const IRON: Color = [0.05, 0.06, 0.08, 1.0];
const STEEL: Color = [0.26, 0.33, 0.38, 1.0];
const BRASS: Color = [0.86, 0.44, 0.13, 1.0];
const LIGHT: Color = [2.85, 1.86, 0.74, 1.0];
const DARK: Color = [0.014, 0.019, 0.033, 1.0];
const RIGHT: Vec3 = Vec3::new(0.830, 0.0, -0.558);
const BACK: Vec3 = Vec3::new(-0.558, 0.0, -0.830);

// The siding is offset from the centre of the clearing. Keep the cage
// and the station equipment on the same world axes during camera sweeps.
fn point(x: f32, y: f32, d: f32) -> Vec3 {
    RIGHT * (x + 0.66) + Vec3::Y * y + BACK * d
}

struct Gallery<'a>(&'a mut SurfaceMeshData);

impl Gallery<'_> {
    // Distances along the siding, up from the floor and away from camera.
    fn beam(&mut self, [x, y, d]: [f32; 3], [w, h, depth]: [f32; 3], color: Color) {
        let center = point(x, y, d);
        let axes = [RIGHT * w * 0.5, Vec3::Y * h * 0.5, -BACK * depth * 0.5];
        for i in 0..3 {
            for side in [-1.0, 1.0] {
                let c = center + axes[i] * side;
                let a = axes[(i + 1) % 3] * side;
                let b = axes[(i + 2) % 3];
                triangle(self.0, c - a - b, c + a - b, c + a + b, color);
                triangle(self.0, c - a - b, c + a + b, c - a + b, color);
            }
        }
    }

    fn lamp(&mut self, x: f32, d: f32) {
        self.beam([x, 3.61, d], [0.04, 0.64, 0.04], DARK);
        self.beam([x, 3.28, d], [0.39, 0.09, 0.35], PAINT);
        self.beam([x, 3.11, d], [0.19, 0.26, 0.19], LIGHT);
        self.beam([x, 2.96, d], [0.25, 0.055, 0.24], BRASS);
    }

    fn number(&mut self, level: u8, stope: bool, center: f32, height: f32) {
        const SEGMENTS: [u8; 10] = [
            0x3f, 0x06, 0x5b, 0x4f, 0x66, 0x6d, 0x7d, 0x07, 0x7f, 0x6f,
        ];
        let trim = if stope { [1.8, 0.91, 0.24, 1.0] } else { STEEL };
        self.beam([center, height, 5.52], [1.94, 1.13, 0.26], IRON);
        self.beam([center, height, 5.37], [1.86, 1.06, 0.07], trim);
        self.beam([center, height, 5.32], [1.73, 0.94, 0.05], DARK);
        // Lit down arrow, matching the shaft indicator on the LCD.
        let arrow = center - 0.57;
        self.beam([arrow, height + 0.09, 5.28], [0.075, 0.43, 0.04], LIGHT);
        triangle(
            self.0,
            point(arrow - 0.19, height - 0.07, 5.25),
            point(arrow, height - 0.33, 5.25),
            point(arrow + 0.19, height - 0.07, 5.25),
            LIGHT,
        );
        for (x, n) in [(center - 0.07, level / 10), (center + 0.49, level % 10)] {
            let segments = SEGMENTS[usize::from(n)];
            for (bit, dy) in [(0, 0.33), (6, 0.0), (3, -0.33)] {
                if segments & (1 << bit) != 0 {
                    self.beam([x, height + dy, 5.28], [0.28, 0.07, 0.04], LIGHT);
                }
            }
            for (bit, dx, dy) in [
                (1, 0.16, 0.165), (2, 0.16, -0.165),
                (4, -0.16, -0.165), (5, -0.16, 0.165),
            ] {
                if segments & (1 << bit) != 0 {
                    self.beam([x + dx, height + dy, 5.28], [0.07, 0.27, 0.04], LIGHT);
                }
            }
        }
    }

    fn disk(&mut self, [x, y, d]: [f32; 3], r: f32, color: Color) {
        let center = point(x, y, d);
        let rim = |i: i32| {
            let a = i as f32 * std::f32::consts::TAU / 20.0;
            center + (RIGHT * a.cos() + Vec3::Y * a.sin()) * r
        };
        for i in 0..20 {
            triangle(self.0, center, rim(i), rim(i + 1), color);
        }
    }

    // An oblique fracture plane gives each piece a different broken edge.
    // The ochre seam and the greenstone share this geometry at two scales.
    fn fracture(&mut self, at: Vec3, r: f32, h: f32, phase: f32, color: Color) {
        let rim = |i: i32| {
            let angle = phase + i as f32 * std::f32::consts::TAU / 5.;
            let radial = RIGHT * angle.cos() + BACK * angle.sin();
            let height = h * (0.79 + 0.15 * angle.sin() + 0.06 * angle.cos());
            [
                at + radial * r,
                at + radial * r * 0.67 + Vec3::Y * height + RIGHT * h * 0.12,
            ]
        };
        let cap = at + (Vec3::Y + RIGHT * 0.17) * h;
        let [red, green, blue, _] = color;
        let gleam = [red * 1.65, green * 1.48, blue * 1.45, 1.0];
        for i in 0..5 {
            let [a, b] = rim(i);
            let [c, d] = rim(i + 1);
            triangle(self.0, a, c, d, color);
            triangle(self.0, a, d, b, color);
            triangle(self.0, b, d, cap, gleam);
        }
    }

    fn ore_car(&mut self, x: f32) {
        for dx in [-0.54, 0.54] {
            for d in [4.43, 5.08] {
                self.disk([x + dx, 0.74, d], 0.2, DARK);
                self.beam([x + dx, 0.74, d - 0.025], [0.11, 0.11, 0.06], STEEL);
            }
        }
        self.beam([x, 0.98, 4.76], [1.79, 0.15, 1.0], IRON);
        self.beam([x, 1.34, 4.76], [1.72, 0.63, 0.97], RUST);
        self.beam([x, 1.67, 4.76], [1.88, 0.09, 1.06], STEEL);
        for dx in [-0.69, 0.0, 0.69] {
            self.beam([x + dx, 1.33, 4.26], [0.07, 0.62, 0.06], IRON);
            self.disk([x + dx, 1.51, 4.22], 0.034, BRASS);
        }
        for (i, h) in [0.34, 0.48, 0.31, 0.41, 0.27].into_iter().enumerate() {
            let color = if i % 2 == 0 { [0.35, 0.092, 0.036, 1.0] } else { IRON };
            let offset = i as f32 - 2.;
            let at = point(x + offset * 0.32, 1.57, 4.72 + offset.sin() * 0.12);
            self.fracture(at, 0.28, h, offset, color);
        }
    }

    fn pump(&mut self, sump: bool) {
        for x in [-4.2, -2.4] {
            self.beam([x, 1.94, 5.29], [0.22, 2.86, 0.22], PAINT);
            for y in [0.74, 1.5, 2.66] {
                self.beam([x, y, 5.29], [0.32, 0.1, 0.32], STEEL);
            }
        }
        self.beam([-3.3, 1.94, 5.29], [1.8, 0.2, 0.2], STEEL);
        self.disk([-3.3, 1.94, 5.16], 0.48, RUST);
        self.disk([-3.3, 1.94, 5.14], 0.39, IRON);
        self.beam([-3.3, 1.94, 5.10], [0.82, 0.06, 0.06], RUST);
        self.beam([-3.3, 1.94, 5.09], [0.06, 0.82, 0.06], RUST);
        self.disk([-3.3, 1.94, 5.04], 0.11, BRASS);
        if sump {
            self.beam([-3.3, 0.74, 4.9], [2.68, 0.53, 1.27], IRON);
            self.beam([-3.3, 1.01, 4.9], [2.51, 0.04, 1.09], [0.08, 0.43, 0.6, 1.]);
            for i in 0..5 {
                self.beam([-4.2 + i as f32 * 0.45, 1.05, 4.9], [0.05, 0.04, 1.16], STEEL);
            }
        } else {
            self.disk([-4.2, 2.33, 5.14], 0.29, DARK);
            self.disk([-4.2, 2.33, 5.12], 0.23, LIGHT);
            self.beam([-4.15, 2.32, 5.09], [0.18, 0.04, 0.04], RUST);
        }
    }

    fn ventilator(&mut self) {
        self.beam([-3.3, 1.7, 5.5], [2.38, 2.32, 0.3], IRON);
        self.disk([-3.3, 1.73, 5.33], 1.08, STEEL);
        self.disk([-3.3, 1.73, 5.3], 1.0, DARK);
        let hub = point(-3.3, 1.73, 5.25);
        let point = |a: f32| hub + (RIGHT * a.cos() + Vec3::Y * a.sin()) * 0.92;
        for i in 0..6 {
            let a = i as f32 * std::f32::consts::FRAC_PI_3;
            triangle(self.0, hub, point(a), point(a + 0.63), PAINT);
        }
        for i in -3..=3 {
            self.beam([-3.3 + i as f32 * 0.3, 1.73, 5.2], [0.038, 2.08, 0.04], STEEL);
        }
        self.disk([-3.3, 1.73, 5.13], 0.2, BRASS);
    }

    fn equipment(&mut self, station: SoudanStation) {
        use SoudanStation::{
            Crosscut, Greenstone, Haulage, LampRoom, MontanaStope, NightShift, OrePass, PumpRoom,
            Sump, SurveyLine, VentShaft,
        };
        match station {
            PumpRoom | Sump => self.pump(station == Sump),
            VentShaft => self.ventilator(),
            Greenstone => {
                for (x, h) in [(-4.37, 1.39), (-3.74, 2.31), (-3.04, 1.87), (-2.38, 0.79)] {
                    self.fracture(point(x, 0.3, 5.3), 0.58, h, x, [0.10, 0.43, 0.36, 1.]);
                    self.fracture(point(x + 0.17, 0.3, 4.83), 0.38, h * 0.54, -x, PAINT);
                }
            }
            OrePass => {
                for i in 0..5 {
                    let y = i as f32 * 0.22;
                    self.beam([-3.3, 2.14 + y, 5.48], [0.6 + 2.3 * y, 0.23, 0.87], RUST);
                }
                self.beam([-3.3, 1.97, 5.4], [0.76, 0.19, 1.22], STEEL);
                self.ore_car(-3.3);
            }
            LampRoom | NightShift => {
                let dim = station == NightShift;
                self.beam([-3.3, 1.6, 5.38], [2.5, 2.06, 0.29], IRON);
                for y in [0.83, 1.42, 2.01] {
                    self.beam([-3.3, y, 5.16], [2.6, 0.07, 0.48], STEEL);
                    for i in 0..5 {
                        let x = -4.22 + 0.46 * i as f32;
                        self.beam([x, y + 0.17, 5.12], [0.31, 0.32, 0.24], PAINT);
                        let lens = if dim && i != 1 { STEEL } else { LIGHT };
                        self.disk([x, y + 0.2, 4.99], 0.098, lens);
                    }
                }
            }
            Crosscut => {
                self.beam([-3.3, 1.87, 6.2], [2.9, 2.93, 0.17], DARK);
                for i in 0..3 {
                    let span = 1.36 - i as f32 * 0.36;
                    let d = 5.22 + i as f32 * 0.38;
                    for x in [-3.3 - span, -3.3 + span] {
                        self.beam([x, 1.84, d], [0.12, 2.8, 0.21], RUST);
                    }
                    self.beam([-3.3, 3.23, d], [2.0 * span, 0.17, 0.27], STEEL);
                }
            }
            SurveyLine => {
                for i in 0..10 {
                    let ink = if i % 2 == 0 { LIGHT } else { RUST };
                    self.beam([-2.3, 0.69 + 0.25 * i as f32, 5.12], [0.1, 0.25, 0.1], ink);
                }
                self.beam([-3.55, 1.34, 4.79], [0.1, 1.67, 0.1], BRASS);
                self.beam([-3.55, 0.59, 4.79], [0.86, 0.13, 0.6], IRON);
                self.beam([-3.55, 2.13, 4.79], [0.65, 0.2, 0.33], STEEL);
                self.beam([-3.55, 2.34, 4.79], [0.88, 0.24, 0.28], BRASS);
                self.disk([-3.57, 2.33, 4.64], 0.16, DARK);
            }
            Haulage => self.ore_car(-3.3),
            MontanaStope => {
                for x in [-3.2, -1.15, 3.2] {
                    self.ore_car(x);
                }
            }
        }
    }
}

pub(in crate::battle_view) fn append(mesh: &mut SurfaceMeshData, venue: VisualSoudan) {
    let level = venue.level.clamp(1, 27);
    let start = mesh.positions.len();
    super::append(mesh, VisualBattleEnvironment::Cave, super::GroundCover::Soudan(venue));
    // Match the LCD strata, keeping the gallery's baked facets, shadows and
    // mineral highlights. None of this tint is applied to actors or signage.
    let strata = match level {
        1..=8 => Vec3::new(0.28, 0.72, 0.74),
        9..=17 => Vec3::new(0.48, 0.52, 0.74),
        18..=26 => Vec3::new(0.91, 0.41, 0.38),
        _ => Vec3::new(0.34, 0.59, 0.73),
    };
    for i in start..mesh.positions.len() {
        let base = Vec3::from_slice(&mesh.colors[i][..3]);
        let value = base.dot(Vec3::new(0.213, 0.715, 0.072));
        let shelf = mesh.normals[i][1].max(0.);
        let rock = strata * (0.022 + 0.042 * shelf + value * 0.85);
        mesh.colors[i] = (base * 0.65 + rock).extend(1.).to_array();
    }
    let mut g = Gallery(mesh);
    g.beam([0.0, 0.1, 4.76], [11.2, 0.6, 1.25], IRON);
    for i in -11..=11 {
        g.beam([i as f32 * 0.48, 0.43, 4.76], [0.25, 0.09, 1.1], [0.21, 0.107, 0.054, 1.0]);
    }
    for d in [4.43, 5.08] {
        g.beam([0.0, 0.51, d], [11.2, 0.08, 0.079], STEEL);
    }
    let metal = if level <= 8 { PAINT } else { RUST };
    g.beam([0.0, 3.9, 5.9], [10.8, 0.26, 0.65], metal);
    for y in [3.76, 4.04] {
        g.beam([0.0, y, 5.85], [10.85, 0.05, 0.76], STEEL);
    }
    for x in [-5.0, -1.64, 1.64, 5.0] {
        g.beam([x, 1.86, 5.86], [0.24, 3.91, 0.31], metal);
        for y in [0.84, 3.65] {
            g.beam([x, y, 5.86], [0.32, 0.18, 0.39], STEEL);
            for dx in [-0.086, 0.086] {
                g.disk([x + dx, y, 5.65], 0.034, IRON);
            }
        }
    }
    for x in [-3.3, 3.3] {
        g.lamp(x, 5.66);
    }
    g.beam([0.0, 2.0, 6.22], [3.1, 4.0, 0.3], DARK);
    g.equipment(venue.station);
    let stope = venue.station == SoudanStation::MontanaStope;
    if !stope {
        for i in -7..=7 {
            g.beam([i as f32 * 0.2, 2.1, 5.99], [0.066, 3.52, 0.078], STEEL);
        }
        for y in [0.52, 1.75, 3.45] {
            g.beam([0.0, y, 5.9], [3.12, 0.14, 0.12], metal);
        }
    }
}

const BEAM: f32 = 3.88;

/// The plate clamps to the gate, or to the right post on the open siding.
/// It has its own transform so a new portrait fit never rebuilds the mine.
#[derive(Component)]
pub(in crate::battle_view) struct Plate {
    venue: VisualSoudan,
    fitted: Option<(Transform, f32)>,
}

impl Plate {
    fn center(&self) -> f32 {
        if self.venue.station == SoudanStation::MontanaStope {
            2.25
        } else {
            0.0
        }
    }
}

pub(in crate::battle_view) fn plate(venue: VisualSoudan) -> (Plate, SurfaceMeshData) {
    let plate = Plate { venue, fitted: None };
    let center = plate.center();
    let stope = venue.station == SoudanStation::MontanaStope;
    let mut mesh = SurfaceMeshData::default();
    let mut g = Gallery(&mut mesh);
    g.beam([center - 0.61, BEAM, 5.78], [0.14, 0.39, 0.39], IRON);
    if !stope {
        g.beam([center + 0.61, BEAM, 5.78], [0.14, 0.39, 0.39], IRON);
    }
    g.number(venue.level.clamp(1, 27), stope, center, BEAM);
    (plate, mesh)
}

// The initial trainer shot and the idle portrait have different heights.
// Fit only at rest, after the pose guard has settled the actual lens.
pub(in crate::battle_view) fn sync_plate(
    frame: Res<VisualBattleFrame>,
    layout: Res<BattleSceneLayout>,
    mut plates: Query<(&mut Plate, &mut Transform)>,
) {
    let Some(venue) = frame.soudan else { return };
    if !frame.active
        || frame.preparing
        || !frame.cues.is_empty()
        || frame.trainers.iter().flatten().any(|trainer| trainer.visible)
        || !frame.battlers.iter().all(|slot| slot.as_ref().is_some_and(|b| b.visible))
    {
        return;
    }
    let Some((mut plate, mut pose)) = plates.iter_mut().find(|(p, _)| p.venue == venue) else {
        return;
    };
    let shot = (layout.camera, layout.arena_scale);
    if plate.fitted == Some(shot) {
        return;
    }
    plate.fitted = Some(shot);
    let center = plate.center();
    let scale = Vec3::new(layout.arena_scale, 1.0, layout.arena_scale);
    let clear = |&drop: &f32| {
        [-0.97, 0.97].into_iter().all(|dx| {
            [5.39, 5.65].into_iter().all(|d| {
                let corner = point(center + dx, BEAM - drop + 0.565, d);
                // Only vertical framing matters here, independent of aspect.
                layout.project_point(corner * scale, Vec2::ONE).y >= 0.025
            })
        })
    };
    let drop = [0.0, 0.4, 0.8, 1.2].into_iter().find(clear).unwrap_or(1.6);
    pose.set_if_neq(Transform::from_xyz(0., -drop, 0.));
}
