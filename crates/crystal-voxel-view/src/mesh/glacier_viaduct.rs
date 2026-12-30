//! Sweep both running rails, sleepers and the elevated spans over the same
//! alignment the ride camera uses. No new footings or player connections.

use std::ops::Range;

use bevy::math::{IVec2, Vec2, Vec3};
use crystal_render_api::{VisualWorldFrame, glacier_line};

use crate::mesh::{RailHeights, rigid_buildings::Building};

use super::super::{append_solid_quad, block};
use super::{GridGeometry, SurfaceMeshData, TerrainMeshData};

#[path = "glacier_arcade.rs"]
mod arcade;
#[path = "glacier_truss.rs"]
mod truss;
#[path = "glacier_tunnel.rs"]
mod tunnel;

const STEEL: [f32; 3] = [0.65, 0.69, 0.68];
const GIRDER: [f32; 3] = [0.07, 0.24, 0.25];
const STONE: [f32; 3] = [0.44, 0.41, 0.35];
const BANK_HEIGHT: f32 = glacier_line::BRIDGE_HEIGHT * 4.;

// Coordinates of the first emitted cell in global 8px tiles. A neighboring
// map can own the viewport before the player reaches the connected town.
pub(crate) fn origin(frame: &VisualWorldFrame) -> Option<IVec2> {
    let local = |map: &str| glacier_line::map_origin(map).map(|xy| IVec2::from_array(xy) * 4);
    let at = local(&frame.map_id).or_else(|| {
        frame
            .source_regions
            .iter()
            .find_map(|region| Some(local(&region.map_id)? - region.origin))
    })?;
    Some(at + frame.grid_origin)
}

/// Outside the corridor a neighboring town can still supply the railway.
/// Continue its approach only on cells registered to that same alignment.
/// The surrounding scenery apron has no ground for an elevated span.
pub(super) fn overhead(frame: &VisualWorldFrame, p: IVec2, [x, y, _]: [f32; 3]) -> bool {
    if glacier_line::map_origin(&frame.map_id).is_some() {
        return true;
    }
    // The nearest scenery donor can repeat past the last pier. Only the
    // actual source rectangle supplies the joining track and its supports.
    let Some(region) = frame.source_region_at(p.x as u32, p.y as u32) else {
        return false;
    };
    let Some(origin) = glacier_line::map_origin(&region.map_id) else {
        return false;
    };
    let local = frame.grid_origin + p - region.origin;
    local.min_element() >= 0
        && local.cmplt(region.size.as_ivec2()).all()
        && IVec2::from_array(origin) * 4 + local == (Vec2::new(x, y) * 4.).floor().as_ivec2()
}

pub(super) fn platform([x, y, _]: [f32; 3]) -> bool {
    glacier_line::PLATFORMS
        .iter()
        .any(|&[w, e, r]| y == r as f32 + 0.375 && (w as f32..e as f32).contains(&x))
}

#[derive(Clone, Copy)]
struct Section {
    center: Vec3,
    across: Vec3,
    up: Vec3,
    depth: f32,
    bank: f32,
}

impl Section {
    fn at(self, offset: f32, height: f32) -> Vec3 {
        self.center + self.across * offset + self.up * height
    }

    fn between(self, other: Self, t: f32) -> Self {
        if t <= 0. {
            return self;
        }
        if t >= 1. {
            return other;
        }
        // Interpolate deltas so a level axis stays bit-exact. A weighted
        // sum of two identical 12px centers can round just outside the
        // platform at the point where the bank meets the girders.
        Self {
            center: self.center + (other.center - self.center) * t,
            across: self.across + (other.across - self.across) * t,
            up: self.up,
            depth: self.depth + t * (other.depth - self.depth),
            bank: self.bank + t * (other.bank - self.bank),
        }
    }

    fn rise(self) -> f32 {
        (self.center.y - self.bank) / self.up.y
    }

    fn bearing(self) -> Self {
        Self {
            center: self.at(0., -self.depth),
            ..self
        }
    }
}

// Deep plate girders taper into shallow seats at the abutments. The Detroit
// gate roof also needs the shallow profile, including its overhanging eaves.
fn girder_depth(x: f32, y: f32, rise: f32) -> f32 {
    let taper = if y == 0.375 {
        (x - x.clamp(11.5, 14.5)).abs().min(1.)
    } else {
        1.
    };
    0.58 + (rise - BANK_HEIGHT).clamp(0., 5.) * 0.2 * taper
}

fn section(points: &[[f32; 3]], i: usize, start: IVec2, g: &GridGeometry) -> Section {
    let [x, y, height] = points[i];
    let [x0, y0, _] = points[i.saturating_sub(1)];
    let [x1, y1, _] = points[(i + 1).min(points.len() - 1)];
    // Use the same normal on both sides of every joint, including one split
    // between separate terrain workers. Platforms join exactly on a tile edge.
    let normal = if glacier_line::PLATFORMS
        .iter()
        .any(|&[w, e, r]| y == r as f32 + 0.375 && (w as f32..=e as f32).contains(&x))
    {
        Vec2::Y
    } else {
        Vec2::new(y0 - y1, x1 - x0).normalize_or_zero()
    };
    Section {
        center: Vec3::new(
            g.origin_x + (4. * x - start.x as f32) * g.tile_width,
            4. * height * g.tile_height,
            g.origin_z + (4. * y - start.y as f32) * g.tile_height,
        ),
        across: Vec3::new(normal.x * g.tile_width, 0., normal.y * g.tile_height),
        up: Vec3::Y * g.tile_height,
        depth: girder_depth(x, y, height * 4.),
        bank: 0.,
    }
}

fn face(out: &mut SurfaceMeshData, quad: [Vec3; 4], ink: [f32; 3], shade: f32) {
    let normal = (quad[1] - quad[0])
        .cross(quad[2] - quad[0])
        .normalize_or_zero();
    append_solid_quad(
        out,
        quad.map(|v| v.to_array()),
        normal.to_array(),
        [ink[0] * shade, ink[1] * shade, ink[2] * shade, 1.],
    );
}

// The rails and deck have open ends. Interior caps would introduce seams
// where the slope changes. Ties are short, separate crosspieces.
fn beam(
    out: &mut SurfaceMeshData,
    a: Section,
    b: Section,
    [lo, hi, low, high]: [f32; 4],
    color: [f32; 3],
) {
    face(
        out,
        [
            a.at(lo, high),
            a.at(hi, high),
            b.at(hi, high),
            b.at(lo, high),
        ],
        color,
        1.,
    );
    for (edge, first, last) in [(lo, b, a), (hi, a, b)] {
        face(
            out,
            [
                first.at(edge, low),
                last.at(edge, low),
                last.at(edge, high),
                first.at(edge, high),
            ],
            color,
            0.72,
        );
    }
}

fn cap(
    out: &mut SurfaceMeshData,
    at: Section,
    [lo, hi, low, high]: [f32; 4],
    color: [f32; 3],
    forward: bool,
) {
    let mut end = [
        at.at(lo, low),
        at.at(lo, high),
        at.at(hi, high),
        at.at(hi, low),
    ];
    if !forward {
        end.reverse();
    }
    face(out, end, color, 0.85);
}

// Cut each repeated detail at the original joints. A tie can straddle a
// bend, gradient change or terrain-worker boundary. Each side emits only
// its own piece, at the same width and phase all the way down the line.
fn strips(
    a: Section,
    b: Section,
    [start, end]: [f32; 2],
    pitch: f32,
    half_width: f32,
    mut emit: impl FnMut(Section, Section, usize, bool, bool),
) {
    for i in (start / pitch).floor() as usize..=(end / pitch).floor() as usize {
        let center = (i as f32 + 0.5) * pitch;
        let left = center - half_width;
        let right = center + half_width;
        if right <= start || left >= end {
            continue;
        }
        let at = |distance| a.between(b, (distance - start) / (end - start));
        emit(at(left), at(right), i, left >= start, right <= end);
    }
}

// Narrow the shoulder to a vertical retaining wall alongside a platform.
fn embankment(out: &mut SurfaceMeshData, a: Section, b: Section, i: usize, station: bool,snow:bool) {
    let toe = |at: Section, side: f32| {
        let rise = at.rise();
        let width = if station {
            0.
        } else {
            rise.min(1.15) * (BANK_HEIGHT - rise).clamp(0., 1.)
        };
        at.at(side * (1.5 + width), -rise - 0.03)
    };
    let shade = 0.91 + (i * 47 % 9) as f32 * 0.012;
    for (side, a, b) in [(1., a, b), (-1., b, a)] {
        let rim = |at: Section| at.at(side * 1.5, -at.rise().min(0.38));
        let edge = |at: Section| rim(at).lerp(toe(at, side), 0.63);
        face(
            out,
            [rim(a), edge(a), edge(b), rim(b)],
            if snow&&!station{[0.77,0.85,0.89]}else{[0.42,0.4,0.35]},
            shade,
        );
        face(
            out,
            [edge(a), toe(a, side), toe(b, side), edge(b)],
            if snow&&!station{[0.64,0.75,0.81]}else{[0.32,0.35,0.21]},
            shade,
        );
    }
}

// A transverse floor beam behind every truss post ties the plate girders
// together. Its ends double as exposed stiffeners. The full-depth web
// tapers with the lower flanges, even on the shallow Detroit approach.
fn floor_beams(out: &mut SurfaceMeshData, a: Section, b: Section, distance: [f32; 2]) {
    const TIP: f32 = 1.49;
    strips(a, b, distance, truss::PITCH, 0.11, |p, q, _, head, tail| {
        for (at, exposed, forward) in [(p, head, false), (q, tail, true)] {
            if exposed {
                cap(
                    out,
                    at,
                    [-TIP, TIP, 0.10 - at.depth, -0.38],
                    GIRDER,
                    forward,
                );
            }
        }
        // The tops of the lower flanges close the ends of the soffit.
        let (s, t) = (p.bearing(), q.bearing());
        face(
            out,
            [
                t.at(-1.38, 0.10),
                t.at(1.38, 0.10),
                s.at(1.38, 0.10),
                s.at(-1.38, 0.10),
            ],
            [0.09, 0.16, 0.19],
            0.52,
        );
        for (x, s, t, p, q) in [(TIP, s, t, p, q), (-TIP, t, s, q, p)] {
            face(
                out,
                [s.at(x, 0.10), t.at(x, 0.10), q.at(x, -0.38), p.at(x, -0.38)],
                [0.29, 0.54, 0.51],
                1.,
            );
        }
    });

    // Splayed bronze shoes carry the red posts into the transverse beams.
    // Clip each half of the shoe in line distance, so a grade joint can't
    // produce a duplicate point or move its apex off the post center.
    const HALF_SHOE: f32 = 0.37;
    strips(a, b, distance, truss::PITCH, HALF_SHOE, |p, q, n, _, _| {
        let mid = (n as f32 + 0.5) * truss::PITCH;
        let [start, end] = distance;
        let center = a.between(b, (mid - start) / (end - start));
        for (left, right, from, to) in [
            (p, center, (mid - HALF_SHOE).max(start), mid.min(end)),
            (center, q, mid.max(start), (mid + HALF_SHOE).min(end)),
        ] {
            if from >= to {
                continue;
            }
            let bottom = |at: Section, side, s: f32| {
                let taper = 0.36 - 0.29 * (s - mid).abs() / HALF_SHOE;
                at.at(side, -0.38 - (at.depth - 0.48) * taper)
            };
            for x in [-1.498, 1.498] {
                let mut plate = [
                    bottom(left, x, from),
                    bottom(right, x, to),
                    right.at(x, -0.38),
                    left.at(x, -0.38),
                ];
                if x < 0. {
                    plate.reverse();
                }
                face(out, plate, [0.88, 0.45, 0.13], 0.92);
            }
        }
    });
}

fn girders(out: &mut SurfaceMeshData, a: Section, b: Section, distance: [f32; 2],snow:bool) {
    truss::append(out, a, b, distance,snow);
    floor_beams(out, a, b, distance);
    for (side, first, last) in [(1., a, b), (-1., b, a)] {
        let edge = 1.44 * side;
        let (lo, hi) = (edge - 0.06, edge + 0.06);
        // A continuous web connects the upper and lower flanges. The
        // lower flange rests on the crosshead of each existing column.
        let (base_a, base_b) = (a.bearing(), b.bearing());
        beam(out, base_a, base_b, [lo, hi, 0., 0.10], [0.19, 0.42, 0.41]);
        face(
            out,
            [
                base_b.at(lo, 0.),
                base_b.at(hi, 0.),
                base_a.at(hi, 0.),
                base_a.at(lo, 0.),
            ],
            GIRDER,
            0.55,
        );
        // Recess the web behind the bearing strip. Fold a dark return
        // under the deck to keep the rolled upper edge readable on grades.
        let web = |at: Section| at.bearing().at(side * 1.39, 0.10);
        let shoulder = |at: Section| web(at).lerp(at.at(side * 1.39, -0.38), 0.78);
        face(
            out,
            [web(first), web(last), shoulder(last), shoulder(first)],
            GIRDER,
            0.75,
        );
        face(
            out,
            [
                shoulder(first),
                shoulder(last),
                last.at(side * 1.48, -0.38),
                first.at(side * 1.48, -0.38),
            ],
            [0.035, 0.089, 0.11],
            0.76,
        );
    }
}

// Shoulder and steel meet on the same cross section, even if the grade
// passes through the abutment height partway along a sampled segment.
fn support(
    out: &mut SurfaceMeshData,
    a: Section,
    b: Section,
    i: usize,
    station: bool,
    distance: [f32; 2],
    snow:bool,
) {
    let (low_a, low_b) = (a.rise() < BANK_HEIGHT, b.rise() < BANK_HEIGHT);
    if low_a && low_b {
        return embankment(out, a, b, i, station,snow);
    }
    if !low_a && !low_b {
        return girders(out, a, b, distance,snow);
    }
    let t = (BANK_HEIGHT - a.rise()) / (b.rise() - a.rise());
    let wall = a.between(b, t);
    let cut = distance[0] + (distance[1] - distance[0]) * t;
    cap(
        out,
        wall,
        [-1.5, 1.5, -wall.rise() - 0.03, -0.82],
        STONE,
        low_a,
    );
    cap(
        out,
        wall,
        [-1.5, 1.5, -0.82, -0.38],
        [0.64, 0.61, 0.51],
        low_a,
    );
    if low_a {
        embankment(out, a, wall, i, station,snow);
        if t < 1. {
            girders(out, wall, b, [cut, distance[1]],snow);
        }
    } else {
        embankment(out, wall, b, i, station,snow);
        if t > 0. {
            girders(out, a, wall, [distance[0], cut],snow);
        }
    }
}

fn span(out: &mut SurfaceMeshData, a: Section, b: Section, i: usize, station: bool, snow:bool) {
    let lengths = glacier_line::distances();
    let distance = [lengths[i] * 4., lengths[i + 1] * 4.];
    let elevated = a.rise() > 0. || b.rise() > 0.;
    if elevated {
        beam(out, a, b, [-1.38, 1.38, -0.38, 0.], [0.128, 0.15, 0.17]);
        if snow {
            for (lo,hi) in [(-1.34,-1.12),(-0.88,0.88),(1.12,1.34)] {
                beam(out,a,b,[lo,hi,0.,0.017],[0.72,0.81,0.87]);
            }
        }
        if !(station && glacier_line::raised_platform(glacier_line::path()[i])) {
            support(out, a, b, i, station, distance,snow);
            face(
                out,
                [
                    b.at(-1.5, -0.38),
                    b.at(1.5, -0.38),
                    a.at(1.5, -0.38),
                    a.at(-1.5, -0.38),
                ],
                GIRDER,
                0.65,
            );
        }
        for edge in [-1.44, 1.44] {
            let (lo, hi) = (edge - 0.06, edge + 0.06);
            beam(out, a, b, [lo, hi, -0.38, 0.045], GIRDER);
            beam(out, a, b, [lo, hi, 0.045, 0.068], [0.94, 0.65, 0.26]);
            if snow {beam(out,a,b,[lo,hi,0.068,0.087],[0.83,0.91,0.95]);}
            if a.rise() == 0. {
                cap(out, a, [lo, hi, 0., 0.068], GIRDER, false);
            }
            if b.rise() == 0. {
                cap(out, b, [lo, hi, 0., 0.068], GIRDER, true);
            }
        }
    }
    strips(a, b, distance, 1., 0.14, |p, q, n, head, tail| {
        let timber = 0.32 + ((n * 37) % 11) as f32 * 0.008;
        let ink = [timber, timber * 0.74, timber * 0.53];
        let bounds = [-1.3, 1.3, 0., 0.06];
        beam(out, p, q, bounds, ink);
        if snow && n%7!=3 {
            // Leave the two bright railheads clear; accumulation is only
            // on the projecting sleeper shoulders and center ties.
            let cap_color=if n%5==1{[0.72,0.82,0.88]}else{[0.90,0.95,0.97]};
            for (lo,hi) in [(-1.29,-1.10),(-0.89,0.89),(1.10,1.29)] {
                beam(out,p,q,[lo,hi,0.06,0.079],cap_color);
            }
        }
        if head {
            cap(out, p, bounds, ink, false);
        }
        if tail {
            cap(out, q, bounds, ink, true);
        }
    });
    for z in [-1., 1.] {
        beam(
            out,
            a,
            b,
            [z - 0.035, z + 0.035, 0.06, 0.11],
            [0.28, 0.32, 0.33],
        );
        beam(out, a, b, [z - 0.065, z + 0.065, 0.11, 0.14], STEEL);
    }
}

fn pier(out: &mut SurfaceMeshData, a: Section, roadside: bool,snow:bool) {
    let u = a.up.y;
    if a.rise() < BANK_HEIGHT {
        return;
    }
    let seat = a.bearing();
    let [x, h, z] = seat.center.to_array();
    // Keep the stone plinth within the verified, blocked pier footprint.
    // Only the crosshead spans both girders, following the tangent on bends.
    let mut course = |width: f32, bottom, top, color| {
        let d = width * u;
        block(out, [x - d, x + d, bottom, top, z - d, z + d], color);
    };
    if h > 2.5 * u {
        // Recess the mortar behind broad granite courses. The reflector
        // collar wraps all four faces below a projecting stone capital.
        let granite = [0.35, 0.34, 0.31];
        let trim = [0.66, 0.62, 0.52];
        course(0.57, -0.25 * u, 0.45 * u, granite);
        course(0.57, 0.45 * u, 0.59 * u, trim);
        let foot = 0.59 * u;
        let neck = h - 1.05 * u;
        course(0.51, foot, neck, [0.18, 0.19, 0.18]);
        let count = ((neck - foot) / (0.8 * u)).round().max(1.) as usize;
        let pitch = (neck - foot) / count as f32;
        for i in 0..count {
            let y = foot + i as f32 * pitch;
            let stone = if i % 2 == 0 {
                [0.54, 0.51, 0.44]
            } else {
                [0.49, 0.47, 0.42]
            };
            course(0.55, y + 0.029 * u, y + pitch - 0.029 * u, stone);
        }
        let band = if roadside {
            [1., 0.62, 0.085]
        } else {
            [0.68, 0.235, 0.085]
        };
        course(0.59, neck, h - 0.91 * u, GIRDER);
        course(0.60, h - 0.91 * u, h - 0.75 * u, band);
        course(0.66, h - 0.75 * u, h - 0.48 * u, STONE);
        course(0.77, h - 0.48 * u, h - 0.34 * u, trim);
    } else if h > 0.90 * u {
        course(0.57, -0.25 * u, 0.26 * u, STONE);
        course(0.50, 0.26 * u, h - 0.64 * u, STONE);
        course(0.72, h - 0.64 * u, h - 0.34 * u, STONE);
    } else if h > 0.09 * u {
        course(0.72, -0.25 * u, h - 0.34 * u, STONE);
    }
    if snow && h>0.90*u {
        let top=if h>2.5*u{0.59*u}else{0.26*u};
        // Four narrow ledges around the original shaft; no coverage over
        // the road, warning reflector, structural bearing or underpass.
        let outer=0.57*u;let inner=0.51*u;
        for (w,e,n,s) in [(x-outer,x+outer,z-outer,z-inner),
            (x-outer,x+outer,z+inner,z+outer),(x-outer,x-inner,z-inner,z+inner),
            (x+inner,x+outer,z-inner,z+inner)] {
            block(out,[w,e,top,top+0.025*u,n,s],[0.84,0.92,0.96]);
        }
    }
    let half = Vec3::Y.cross(a.across) * 0.56;
    let front = Section {
        center: seat.center - half,
        ..seat
    };
    let back = Section {
        center: seat.center + half,
        ..seat
    };
    if h > 4. * u {
        truss::knee_braces(out, seat);
    }
    let bounds = [-1.48, 1.48, -0.34, 0.02];
    beam(out, front, back, bounds, GIRDER);
    cap(out, front, bounds, GIRDER, false);
    cap(out, back, bounds, GIRDER, true);
    face(
        out,
        [
            back.at(-1.48, -0.34),
            back.at(1.48, -0.34),
            front.at(1.48, -0.34),
            front.at(-1.48, -0.34),
        ],
        GIRDER,
        0.6,
    );
}

// A single walking square can contain several short curve samples. Use
// their original bearings and normals, but only one cutaway mesh, ray
// hierarchy and opaque draw. Keep separate squares on opposite sides of a
// road and never join across a missing section of track.
struct Reveal {
    square: IVec2,
    next: usize,
    vertices: Range<usize>,
}

impl Reveal {
    fn publish(self, mesh: &mut TerrainMeshData) {
        mesh.solid.cutaway_ranges.push(self.vertices.clone());
        // Open the view immediately around the walker. A building cutaway
        // hides a complete track bay, severing both rails and the truss
        // even when only the lower beam crosses the player's silhouette.
        mesh.landmark_reveal_ranges.push(self.vertices.clone());
        mesh.depth_coverage_solid_ranges.push(self.vertices);
    }
}

pub(super) fn append(mesh: &mut TerrainMeshData, frame: &VisualWorldFrame, g: &GridGeometry) {
    let Some(start) = origin(frame) else { return };
    // The tunnel mouths are beyond the mapped railway rectangles. Only a
    // frame on the line itself continues the track into that space. A view
    // through the Detroit Lakes passage borrows the station, but its apron
    // is the playable Route 19 forest.
    if glacier_line::map_origin(&frame.map_id).is_some() {
        let snow = crate::minnesota::frame_snow_cover(
            frame, &frame.map_id, frame.grid_origin.as_vec2().to_array(),
        ) >= 0.5;
        tunnel::append_weather(mesh, start, g, snow);
    }
    let points = glacier_line::path();
    let distances = glacier_line::distances();
    let [top, foot] = glacier_line::winona_descent();
    let mut terrain = None;
    let mut reveal: Option<Reveal> = None;
    for (i, pair) in points.windows(2).enumerate() {
        let mid = std::array::from_fn(|k| (pair[0][k] + pair[1][k]) * 0.5);
        let col = (4. * mid[0]).floor() as i32 - start.x;
        let row = (4. * mid[1]).floor() as i32 - start.y;
        if col < 0 || row < 0 || col as usize >= g.width || row as usize >= g.height {
            continue;
        }
        let index = row as usize * g.width + col as usize;
        let station = platform(mid);
        if station {
            if mesh.authored_cells[index] != Some("northstar/glacier-rail") {
                continue;
            }
        } else if !overhead(frame, IVec2::new(col, row), mid) {
            continue;
        }
        let mut a = section(points, i, start, g);
        let mut b = section(points, i + 1, start, g);
        // The rigid terrace pass will lift the whole span by the ground
        // height at its leading pier. Set the two bearings relative to that
        // foot, including across terrain-worker and connected-map seams.
        let cell = |j: usize| Vec2::new(points[j][0], points[j][1]) * 4.;
        let rigid = (distances[i] >= top && distances[i + 1] <= foot)
            || (RailHeights::st_cloud_span(cell(i)) && RailHeights::st_cloud_span(cell(i + 1)));
        let anchor = Vec2::new(a.center.x, a.center.z);
        if rigid {
            let field = terrain.get_or_insert_with(|| RailHeights::new(frame, start));
            let ground = field.ground(cell(i));
            for (j, at) in [(i, &mut a), (i + 1, &mut b)] {
                at.bank = (field.deck(distances[j], cell(j)) - ground) * g.tile_height;
                at.center.y += at.bank;
            }
        }
        let first = mesh.solid.positions.len();
        let owner=frame.scenery_map_at(col as u32,row as u32);
        let local=frame.scenery_grid_origin_at(col as u32,row as u32)+IVec2::new(col,row);
        let snow=crate::minnesota::frame_snow_cover(frame,owner,[local.x as f32,local.y as f32])>=0.5&&!tunnel::sheltered(mid);
        span(&mut mesh.solid, a, b, i, station,snow);
        if station && glacier_line::raised_platform(mid) {
            // No diagonal truss across boarding doors. The end pier is
            // integrated into the wall on its original blocked plot.
            arcade::append(&mut mesh.solid, a, points[i], g.tile_width);
        } else {
            if i > 0 && glacier_line::raised_platform(points[i - 1]) {
                truss::end_post(&mut mesh.solid, a, b,snow);
            } else if glacier_line::raised_platform(points[i + 1]) {
                truss::end_post(&mut mesh.solid, b, a,snow);
            }
            if glacier_line::has_pier(i) {
                pier(
                    &mut mesh.solid,
                    a,
                    glacier_line::road_opening(points[i]).is_some(),snow,
                );
            }
        }
        if rigid {
            mesh.rigid_buildings.push(Building {
                vertices: first..mesh.solid.positions.len(),
                doorway: anchor,
            });
        }
        if a.rise() > 0. || b.rise() > 0. {
            // Use absolute coordinates, including negative apron positions.
            let square = IVec2::new((start.x + col).div_euclid(2), (start.y + row).div_euclid(2));
            let end = mesh.solid.positions.len();
            if let Some(run) = &mut reveal
                && run.square == square
                && run.next == i
            {
                run.vertices.end = end;
                run.next += 1;
            } else if let Some(previous) = reveal.replace(Reveal {
                square,
                next: i + 1,
                vertices: first..end,
            }) {
                previous.publish(mesh);
            }
        }
    }
    if let Some(last) = reveal {
        last.publish(mesh);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cross_section(x: f32, rise: f32) -> Section {
        Section {
            center: Vec3::new(x, rise, 0.),
            across: Vec3::Z,
            up: Vec3::Y,
            depth: girder_depth(x, 0., rise),
            bank: 0.,
        }
    }

    #[test]
    fn sleepers_keep_their_pitch_and_width_across_subdivided_grades() {
        // Unroll the actual line by arc length to measure each timber,
        // including those split between independently emitted spans.
        let mut next = 0;
        let mut previous = None;
        let mut split = 0;
        for &[from, to] in glacier_line::distances().array_windows() {
            let [a, b] = [from, to].map(|d| cross_section(d * 4., 0.));
            strips(
                a,
                b,
                [a.center.x, b.center.x],
                1.,
                0.14,
                |p, q, n, head, tail| {
                    assert_eq!(n, next);
                    assert!(p.center.x < q.center.x);
                    if head {
                        assert!((p.center.x - (n as f32 + 0.36)).abs() < 0.0003);
                    } else {
                        assert_eq!(Some(p.center.x), previous);
                        split += 1;
                    }
                    previous = Some(q.center.x);
                    if tail {
                        assert!((q.center.x - (n as f32 + 0.64)).abs() < 0.0003);
                        next += 1;
                    }
                },
            );
        }
        assert!(split > 0);
        assert!(next > 1000);
    }

    #[test]
    fn st_paul_west_abutment_stays_inside_its_three_track_rows() {
        let grid = GridGeometry {
            width: 4,
            height: 4,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let start = IVec2::new(106, 133) * 4;
        let points = glacier_line::path();
        let mut mesh = SurfaceMeshData::default();
        for (i, pair) in points.array_windows::<2>().enumerate() {
            if pair[0][1] == 133.375 && (106.0..107.0).contains(&pair[0][0]) {
                let a = section(points, i, start, &grid);
                let b = section(points, i + 1, start, &grid);
                span(&mut mesh, a, b, i, true,false);
            }
        }
        assert!(!mesh.positions.is_empty());
        for &[x, y, z] in &mesh.positions {
            assert!((0.0..=32.).contains(&x) && (0.0..=24.).contains(&z) && y.is_finite());
        }
    }

    #[test]
    fn upper_truss_snow_changes_only_thin_external_rail_cap() {
        let a=cross_section(0.,10.);let b=cross_section(1.,10.);
        let mut clear=SurfaceMeshData::default();let mut snow=SurfaceMeshData::default();
        truss::append(&mut clear,a,b,[0.,1.],false);
        truss::append(&mut snow,a,b,[0.,1.],true);
        assert!(snow.positions.len()>clear.positions.len());
        let caps:Vec<_>=snow.positions.iter().zip(&snow.colors).filter(|(_,c)|c[0]>0.79&&c[1]>0.85&&c[2]>0.90).collect();
        assert!(!caps.is_empty());
        let max=clear.positions.iter().map(|p|p[1]).fold(0.,f32::max);
        assert!(caps.iter().all(|(p,_)|p[1]>=max-0.06*a.up.y && p[1]<=max+0.05*a.up.y));
    }

    #[test]
    fn winter_accumulation_retains_running_rail_head_geometry_and_cold_bank_edges() {
        let a=cross_section(0.,0.8);
        let b=cross_section(1.,0.8);
        let mut clear=SurfaceMeshData::default();
        let mut snowy=SurfaceMeshData::default();
        span(&mut clear,a,b,0,false,false);
        span(&mut snowy,a,b,0,false,true);
        let bright_heads=|mesh:&SurfaceMeshData| {
            mesh.positions.iter().zip(&mesh.colors).filter(|(p,c)|{
                // Only the polished head web at the original running gauge.
                ((p[2].abs()-1.).abs()<0.08)&&p[1]>0.9&&c[0]>0.50&&c[0]<0.70
            }).map(|(p,c)|(*p,*c)).collect::<Vec<_>>()
        };
        assert!(!bright_heads(&clear).is_empty());
        assert_eq!(bright_heads(&clear),bright_heads(&snowy));
        assert!(snowy.positions.len()>clear.positions.len());
        let mut clear_bank=SurfaceMeshData::default();
        let mut snow_bank=SurfaceMeshData::default();
        embankment(&mut clear_bank,a,b,0,false,false);
        embankment(&mut snow_bank,a,b,0,false,true);
        assert_eq!(clear_bank.positions,snow_bank.positions);
        assert_ne!(clear_bank.colors,snow_bank.colors);
    }

    #[test]
    fn both_ends_of_a_grade_close_to_the_ground_inside_the_platform() {
        let (low, high) = (BANK_HEIGHT - 0.6, BANK_HEIGHT + 0.6);
        for [start, end] in [[low, high], [high, low]] {
            let mut mesh = SurfaceMeshData::default();
            support(
                &mut mesh,
                cross_section(0., start),
                cross_section(1., end),
                0,
                true,
                [0., 1.],false,
            );
            assert!(mesh.positions.iter().all(|p| p[2].abs() <= 1.5));
            let [stone, coping, ..] = mesh.positions.as_chunks::<4>().0 else {
                panic!("missing abutment");
            };
            for side in [-1.5, 1.5] {
                for (face, height) in [
                    (stone, -0.03),
                    (stone, BANK_HEIGHT - 0.82),
                    (coping, BANK_HEIGHT - 0.82),
                    (coping, BANK_HEIGHT - 0.38),
                ] {
                    assert!(face.iter().any(|&[x, y, z]| (x - 0.5).abs() < 0.0001
                        && (y - height).abs() < 0.0001
                        && z == side));
                }
            }
        }
    }

    #[test]
    fn split_trusses_match_at_posts_and_diagonals_on_a_grade() {
        let at = |x| cross_section(x, 4.5 + 0.23 * x);
        for seam in [1.5, 2.1] {
            let mut left = SurfaceMeshData::default();
            let mut right = SurfaceMeshData::default();
            truss::append(&mut left, at(0.), at(seam), [0., seam],false);
            truss::append(&mut right, at(seam), at(3.), [seam, 3.],false);
            // Rebuilding one side of the boundary must reproduce every
            // seam vertex, including the two pin plates on the split post.
            let profile = |mesh: &SurfaceMeshData| {
                let mut points = mesh
                    .positions
                    .iter()
                    .filter(|p| p[0] == seam)
                    .map(|p| [p[1].to_bits(), p[2].to_bits()])
                    .collect::<Vec<_>>();
                points.sort_unstable();
                points.dedup();
                points
            };
            let edge = profile(&left);
            assert!(edge.len() >= 20);
            assert_eq!(edge, profile(&right));
            for mesh in [&left, &right] {
                assert!(
                    mesh.positions
                        .iter()
                        .all(|p| (1.3..=1.5).contains(&p[2].abs()))
                );
                assert!(mesh.normals.iter().all(|n| Vec3::from(*n).is_normalized()));
            }
            assert!(left.indices.len() + right.indices.len() <= 3 * 160);
        }
    }

    #[test]
    fn floor_beams_span_the_track_without_lowering_the_clearance() {
        for height in [BANK_HEIGHT, 10.] {
            let at = |x| cross_section(x, height + 0.15 * x);
            let mut mesh = SurfaceMeshData::default();
            for [start, end] in [[0., 1.5], [1.5, 1.71], [1.71, 3.]] {
                floor_beams(&mut mesh, at(start), at(end), [start, end]);
            }
            assert!(mesh.indices.len() <= 3 * 32);
            assert!(mesh.normals.iter().all(|n| Vec3::from(*n).is_normalized()));
            for &[x, y, z] in &mesh.positions {
                assert!(z.abs() <= 1.5);
                assert!(y >= at(x).bearing().center.y);
                assert!(y <= at(x).center.y - 0.379);
            }
            let faces = mesh.positions.as_chunks::<4>().0;
            let transverse = faces.iter().filter(|quad| {
                quad.iter().any(|p| p[2] < -1.48) && quad.iter().any(|p| p[2] > 1.48)
            });
            // No internal caps at the terrain seam through the beam.
            assert_eq!(transverse.count(), 2);
        }
    }

    #[test]
    fn long_spans_keep_the_underpass_clear_and_bear_on_both_sides() {
        let a = cross_section(0., 10.);
        let mut span = SurfaceMeshData::default();
        girders(&mut span, a, cross_section(1., 10.), [1., 2.],false);
        assert!(span.positions.iter().all(|p| p[1] > 8.));
        assert!(span.positions.iter().any(|p| p[1] > 12.));
        assert!(
            span.positions
                .iter()
                .all(|p| p[1] < 10. || p[2].abs() >= 1.3)
        );
        let mut column = SurfaceMeshData::default();
        pier(&mut column, a, false,false);
        for side in [-1., 1.] {
            assert!(
                span.positions
                    .iter()
                    .any(|&[x, y, z]| x == 0. && y == a.bearing().center.y && z * side > 1.47)
            );
            assert!(
                column
                    .positions
                    .iter()
                    .any(|&[_, y, z]| y >= a.bearing().center.y && z * side > 1.47)
            );
        }
        assert!(
            column
                .positions
                .iter()
                .filter(|p| p[1] < 2.)
                .all(|p| p[0].abs() <= 0.57 && p[2].abs() <= 0.57)
        );
    }

    #[test]
    fn every_planned_pier_has_room_for_a_column_and_both_bearings() {
        let grid = GridGeometry {
            width: 656,
            height: 852,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let points = glacier_line::path();
        let mut count = 0;
        for i in (0..points.len()).filter(|&i| glacier_line::has_pier(i)) {
            let at = section(points, i, IVec2::new(0, -56), &grid);
            let seat = at.bearing();
            let mut mesh = SurfaceMeshData::default();
            pier(
                &mut mesh,
                at,
                glacier_line::road_opening(points[i]).is_some(),false,
            );
            // The shaft between the plinth and the capital must have
            // positive height even on the lowest sloping approaches.
            assert!(
                seat.center.y - 0.64 * at.up.y > 0.26 * at.up.y,
                "sample {i}"
            );
            for side in [-1., 1.] {
                assert!(
                    mesh.positions.iter().any(|&point| {
                        let offset = Vec3::from(point) - seat.center;
                        offset.y >= 0.
                            && offset.dot(at.across) * side >= 1.44 * at.across.length_squared()
                    }),
                    "missing bearing at sample {i} on side {side}"
                );
            }
            count += 1;
        }
        assert_eq!(count, 48);
    }

    #[test]
    fn road_openings_clear_the_full_path_and_reveal_only_obstructing_spans() {
        // Each road occupies the middle 32 pixels between two blocked
        // plots. St. Cloud runs north, Brainerd runs east.
        for (map, origin, width, height, axis) in [
            ("MnStCloud", [44, -4], 12, 8, 0),
            ("MnBrainerd", [0, 44], 4, 12, 2),
        ] {
            let grid = GridGeometry {
                width,
                height,
                tile_width: 8.,
                tile_height: 8.,
                origin_x: 0.,
                origin_z: 0.,
            };
            let frame = VisualWorldFrame {
                map_id: map.into(),
                grid_origin: IVec2::from_array(origin),
                ..Default::default()
            };
            let mut mesh = TerrainMeshData {
                authored_cells: vec![None; width * height],
                footing_heights: vec![0.; width * height],
                ..Default::default()
            };
            append(&mut mesh, &frame, &grid);
            let ranges = &mesh.solid.cutaway_ranges;
            assert!(ranges.len() > 2);
            assert_eq!(ranges, &mesh.landmark_reveal_ranges);
            assert!(mesh.coverage_fade_ranges.is_empty());
            assert_eq!(ranges, &mesh.depth_coverage_solid_ranges);
            assert!(ranges.windows(2).all(|pair| pair[0].end == pair[1].start));
            assert!(mesh.authored_cells.iter().all(Option::is_none));
            assert!(mesh.footing_heights.iter().all(|&h| h == 0.));

            let mut piers = [0; 2];
            let mut clearance = f32::INFINITY;
            for range in ranges {
                let span = &mesh.solid.positions[range.clone()];
                for p in span.iter().filter(|p| (32.0..=64.).contains(&p[axis])) {
                    clearance = clearance.min(p[1]);
                }
                if let Some(foot) = span.iter().find(|p| p[1] < 0.) {
                    piers[usize::from(foot[axis] > 64.)] += 1;
                    let colors = &mesh.solid.colors[range.clone()];
                    assert!(
                        colors.iter().any(|c| c[0] > 0.55 && c[2] < 0.09),
                        "missing reflector"
                    );
                }
            }
            assert_eq!(piers, [1, 1], "{map}");
            assert!(
                clearance.is_finite() && clearance >= 64.,
                "{map}: {clearance}"
            );
        }
    }

    #[test]
    fn detroit_gate_has_at_least_six_pixels_of_clearance() {
        let grid = GridGeometry {
            width: 8,
            height: 4,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let frame = VisualWorldFrame {
            map_id: "MnDetroitLakes".into(),
            grid_origin: IVec2::new(48, 0),
            ..Default::default()
        };
        let mut mesh = TerrainMeshData {
            authored_cells: vec![None; grid.width * grid.height],
            ..Default::default()
        };
        append(&mut mesh, &frame, &grid);
        assert!(!mesh.solid.positions.is_empty());
        let roof = 67.;
        assert!(mesh.solid.positions.iter().all(|p| p[1] >= roof + 6.));
    }

    #[test]
    fn winona_spans_a_terrace_step_without_bending_either_rail() {
        use crate::mesh::{terraces, tests};

        let g = GridGeometry {
            width: 40,
            height: 36,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: -160.,
            origin_z: -144.,
        };
        let count = g.width * g.height;
        let mut frame = tests::frame(40, 36, vec![tests::source_with_tile(0, 0, 0, 5); count]);
        frame.map_id = "MnWinona".into();
        frame.grid_origin = IVec2::new(-20, -28);
        // Abrupt change under the middle of the bend. The deck should
        // interpolate the whole six-pixel step between the banks.
        let mut levels = vec![[1.; 4]; count];
        levels[20 * g.width..].fill([2.; 4]);
        frame.terrace_datum = Some(
            crystal_render_api::VisualTerraceDatum {
                origin: frame.grid_origin,
                size: frame.grid_size,
                levels: levels.into(),
                water_barriers: Default::default(),
                walkable_mineral: Default::default(),
                open_water: None,
            }
            .into(),
        );
        let mut mesh = TerrainMeshData {
            authored_cells: vec![Some("northstar/glacier-rail"); count],
            footing_heights: vec![0.; count],
            ..Default::default()
        };
        append(&mut mesh, &frame, &g);
        terraces::finish_with_datum(
            &mut mesh,
            &frame.map_id,
            &frame.tiles.iter().collect::<Vec<_>>(),
            &g,
            frame.grid_origin.to_array(),
            &[],
            frame.terrace_datum.as_deref(),
        );
        let [top, foot] = glacier_line::winona_descent();
        let lengths = glacier_line::distances();
        let start = lengths.partition_point(|&d| d < top);
        let end = lengths.partition_point(|&d| d < foot);
        assert_eq!(mesh.rigid_buildings.len(), end - start);
        for (span, i) in mesh.rigid_buildings.iter().zip(start..end) {
            let range = span.vertices.clone();
            let mut rails = 0;
            for (p, color) in mesh.solid.positions[range.clone()]
                .as_chunks::<4>()
                .0
                .iter()
                .zip(mesh.solid.colors[range].as_chunks::<4>().0)
            {
                if color[0][..3] != STEEL {
                    continue;
                }
                rails += 1;
                for (v, j) in [(p[0], i), (p[3], i + 1)] {
                    let t = (lengths[j] - top) / (foot - top);
                    let bank = 6. * (1. + t * t * (3. - 2. * t));
                    let expected = bank + glacier_line::path()[j][2] * 32. + 0.14 * 8.;
                    assert!((v[1] - expected).abs() < 0.001, "rail at {j}: {v:?}");
                }
            }
            assert_eq!(rails, 2);
        }
    }

    #[test]
    fn both_rail_heads_meet_at_every_joint_including_bends_and_grades() {
        let g = GridGeometry {
            width: 656,
            height: 852,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let frame = VisualWorldFrame {
            map_id: "MnDetroitLakes".into(),
            grid_origin: IVec2::new(0, -56),
            ..Default::default()
        };
        let mut mesh = TerrainMeshData {
            authored_cells: vec![Some("northstar/glacier-rail"); g.width * g.height],
            ..Default::default()
        };
        append(&mut mesh, &frame, &g);
        assert!(!mesh.solid.cutaway_ranges.is_empty());
        let elevated = glacier_line::path()
            .array_windows()
            .filter(|[a, b]| a[2] > 0. || b[2] > 0.)
            .count();
        let groups = &mesh.solid.cutaway_ranges;
        assert_eq!(groups, &mesh.depth_coverage_solid_ranges);
        assert_eq!(groups, &mesh.landmark_reveal_ranges);
        assert!(mesh.coverage_fade_ranges.is_empty());
        assert!(groups.windows(2).all(|pair| pair[0].end <= pair[1].start));
        assert!(
            groups.len() * 2 < elevated,
            "{} groups for {elevated} spans",
            groups.len()
        );
        let included = groups
            .iter()
            .map(|range| {
                mesh.solid.colors[range.clone()]
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .filter(|quad| quad[0][..3] == STEEL)
                    .count()
            })
            .sum::<usize>();
        assert_eq!(
            included,
            elevated * 2,
            "both rail heads on every elevated section"
        );
        let mut tops = mesh
            .solid
            .positions
            .as_chunks::<4>()
            .0
            .iter()
            .zip(mesh.solid.colors.as_chunks::<4>().0)
            .filter_map(|(quad, colors)| (colors[0][..3] == STEEL).then_some(quad));
        let mut previous = None;
        for _ in glacier_line::path().windows(2) {
            let left = tops.next().expect("left rail");
            let right = tops.next().expect("right rail");
            if let Some(edges) = previous {
                assert_eq!([left[0], left[1], right[0], right[1]], edges);
            }
            previous = Some([left[3], left[2], right[3], right[2]]);
            let gauge = Vec3::from(left[0]).distance(Vec3::from(right[0]));
            assert!((gauge - 16.).abs() < 0.002);
        }
        assert!(tops.next().is_none());
    }
}
