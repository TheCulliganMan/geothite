//! Scene-scale lighting and edge treatment for the reviewed native room plans.
//! This is deliberately independent of the camera crop: anchor coordinates
//! are fixed in authoritative room source space, including offscreen windows,
//! so walking towards a wall does not relight the floor beneath the player.
use super::*;
use bevy::prelude::Color;

fn eligible(frame: &VisualWorldFrame) -> Option<&'static Plan> {
    let p = plans().iter().find(|p| p.map == frame.map_id.as_ref())?;
    if !frame
        .source_map_size_core_tiles
        .is_some_and(|s| s.x as usize == p.width && s.y as usize == p.height)
        || !frame
            .tiles
            .iter()
            .any(|t| t.source.tileset_id.as_ref() == p.bank)
        || matches!(p.style.as_str(), "landing" | "reservoir" | "crossing")
    {
        return None;
    }
    Some(p)
}
#[derive(Clone, Copy)]
struct Theme {
    base: Vec3,
    back: [f32; 3],
    lamp: Vec3,
    window: Vec3,
    radius: f32,
}
fn theme(style: &str) -> Theme {
    let (base, back, lamp, window, radius) = match style {
        "trade" => (
            [0.94, 0.88, 0.84],
            [0.065, 0.044, 0.092],
            [0.65, 0.29, 0.074],
            [0.17, 0.32, 0.41],
            4.6,
        ),
        "manor" => (
            [0.85, 0.77, 0.80],
            [0.11, 0.075, 0.10],
            [0.82, 0.39, 0.12],
            [0.15, 0.32, 0.48],
            5.3,
        ),
        "civic-museum" => ([0.99,0.96,0.87],[0.15,0.12,0.08],[0.75,0.49,0.25],[0.22,0.38,0.49],4.6),
        "foundry-museum" => ([0.95,0.93,0.85],[0.095,0.15,0.17],[0.68,0.43,0.20],[0.20,0.38,0.49],5.4),
        "capitol-records" => ([0.94,0.90,0.81],[0.13,0.105,0.10],[0.68,0.47,0.23],[0.22,0.35,0.43],4.8),
        "medical" | "clinic-modern" => (
            [0.88, 0.96, 1.02],
            [0.075, 0.14, 0.19],
            [0.22, 0.42, 0.42],
            [0.17, 0.30, 0.36],
            4.9,
        ),
        "fern" => (
            [0.89, 0.95, 0.83],
            [0.09, 0.145, 0.10],
            [0.29, 0.34, 0.17],
            [0.26, 0.34, 0.22],
            4.7,
        ),
        "flint" => (
            [0.84, 0.76, 0.72],
            [0.15, 0.08, 0.055],
            [0.88, 0.32, 0.10],
            [0.23, 0.14, 0.12],
            5.,
        ),
        "veil" => (
            [0.78, 0.82, 0.95],
            [0.105, 0.095, 0.18],
            [0.29, 0.30, 0.68],
            [0.14, 0.18, 0.43],
            4.6,
        ),
        "halden" => (
            [0.80, 0.94, 1.02],
            [0.07, 0.13, 0.17],
            [0.12, 0.46, 0.48],
            [0.15, 0.31, 0.46],
            4.9,
        ),
        "champion" => (
            [0.86, 0.81, 0.88],
            [0.13, 0.09, 0.15],
            [0.55, 0.39, 0.21],
            [0.23, 0.25, 0.41],
            5.1,
        ),
        "relay" | "cargo" | "records" | "maintenance" | "transfer" | "studio" | "transmitter"
        | "sorting" | "exchange" | "vault" | "yard" | "rings" | "uplink" => (
            [0.75, 0.85, 0.94],
            [0.075, 0.11, 0.15],
            [0.14, 0.36, 0.42],
            [0.16, 0.29, 0.37],
            3.7,
        ),
        "link-lobby" | "link-trade" | "link-battle" | "link-time" => (
            [0.98, 0.96, 0.90],
            [0.09, 0.12, 0.18],
            [0.60, 0.43, 0.22],
            [0.19, 0.30, 0.46],
            4.4,
        ),
        "north-bell-deck" => (
            [0.91, 0.95, 1.02],
            [0.05, 0.10, 0.16],
            [0.19, 0.24, 0.25],
            [0.19, 0.32, 0.38],
            4.0,
        ),
        "north-bell-bridge" | "north-bell-mess" => (
            [0.92, 0.86, 0.77],
            [0.07, 0.10, 0.12],
            [0.50, 0.28, 0.13],
            [0.20, 0.35, 0.44],
            4.1,
        ),
        "north-bell-hold" => (
            [0.77, 0.88, 0.93],
            [0.055, 0.09, 0.12],
            [0.31, 0.17, 0.10],
            [0.13, 0.22, 0.30],
            3.7,
        ),
        "department" => ([0.86,0.92,0.94],[0.075,0.10,0.13],[0.34,0.40,0.38],[0.19,0.29,0.35],4.8),
        "marais" | "splitrock" => (
            [0.86, 0.92, 0.91],
            [0.10, 0.13, 0.15],
            [0.55, 0.34, 0.15],
            [0.18, 0.29, 0.41],
            4.5,
        ),
        _ => (
            [0.91, 0.88, 0.85],
            [0.13, 0.105, 0.095],
            [0.44, 0.30, 0.15],
            [0.22, 0.32, 0.27],
            4.5,
        ),
    };
    Theme {
        base: Vec3::from_array(base),
        back,
        lamp: Vec3::from_array(lamp),
        window: Vec3::from_array(window),
        radius,
    }
}
pub(crate) fn backdrop_color(frame: &VisualWorldFrame) -> Option<Color> {
    eligible(frame).map(|p| Color::srgb_from_array(theme(&p.style).back))
}
#[derive(Clone, Copy)]
struct Anchor {
    at: Vec3,
    tint: Vec3,
    radius: f32,
    window: bool,
}
fn anchors(p: &Plan, t: Theme) -> Vec<Anchor> {
    let mut out = Vec::new();
    if p.style == "trade" {
        for (x, z) in super::trade_walls::openings(&p.map) {
            out.push(Anchor {
                at: Vec3::new(x, 1.25, z),
                tint: t.window,
                radius: t.radius + 1.,
                window: true,
            });
        }
    }
    for z in (0..p.height).step_by(2) {
        for x in (0..p.width).step_by(2) {
            let Some((block, role)) = p.cell(x, z) else {
                continue;
            };
            // Complete authored equipment groups, never ordinary arbitrary floor
            // cells or a dynamic gate. Select actual luminous parts of machines.
            let (y, window, tint, radius) = match p.style.as_str() {
                "trade" => match (p.map.as_str(), x, z) {
                    ("MnMankatoBakery", 2, 2) => (0.65, false, t.lamp, 3.5),
                    ("MnMankatoBakery", 8, 2) => (1.4, false, t.lamp, t.radius),
                    ("MnMankatoPress", 10, 0) => (1.55, false, t.lamp, t.radius),
                    _ => continue,
                },
                "manor" => match role {
                    b'm' => (0.95, false, t.lamp, t.radius),
                    b'v' => (1.45, true, t.window, t.radius + 1.4),
                    b'u' => (0.65, false, Vec3::new(0.11, 0.39, 0.49), 3.0),
                    _ => continue,
                },
                "clinic-modern" => {
                    if role == b'y' {
                        (0.8, false, t.lamp, t.radius)
                    } else {
                        continue;
                    }
                }
                "medical" => {
                    if z==0 && matches!(p.map.as_str(),"MnMinneapolisPulseLab"|"MnMinneapolisDeviceWorks") && matches!(role,b'W'|b'M') && (x==2 || x==p.width-4) {
                        let glass=if p.map=="MnMinneapolisPulseLab" {Vec3::new(0.12,0.31,0.38)} else {Vec3::new(0.16,0.30,0.23)};
                        (1.45,true,glass,t.radius+1.)
                    } else if z >= 2 && matches!(role, b'D' | b'B' | b'M') && (x + z) % 4 == 0 {
                        (0.65, false, t.lamp, t.radius)
                    } else {
                        continue;
                    }
                }
                "fern" => {
                    if matches!(role, b'K' | b'E' | b'G') && (x + z) % 6 == 0 {
                        (0.80, false, t.lamp, t.radius)
                    } else {
                        continue;
                    }
                }
                "flint" | "veil" | "halden" | "champion" => {
                    if matches!(role, b'U' | b'E' | b'F' | b'P' | b'V' | b'R') && (x + z) % 4 == 0 {
                        (0.95, false, t.lamp, t.radius)
                    } else {
                        continue;
                    }
                }
                "relay" | "cargo" | "records" | "maintenance" | "transfer" | "studio"
                | "transmitter" | "sorting" | "exchange" | "vault" | "yard" | "rings"
                | "uplink" => {
                    if z >= 2 && matches!(role, b'l' | b'M' | b'I' | b'Z') && (x + z) % 6 == 0 {
                        let c = if block == 0x47 {
                            Vec3::new(0.42, 0.23, 0.09)
                        } else {
                            t.lamp
                        };
                        (0.75, false, c, t.radius)
                    } else {
                        continue;
                    }
                }
                "link-lobby" | "link-trade" | "link-battle" | "link-time" => {
                    if (matches!(role, b'i' | b'g' | b'a') && (x + z) % 4 == 0) || (p.style == "link-lobby" && role == b'c' && (x,z)==(20,8)) {
                        (0.85, false, t.lamp, t.radius)
                    } else {
                        continue;
                    }
                }
                "garden-house" => {
                    if role == b'c' {
                        (1.05, true, t.window, t.radius + 1.)
                    } else {
                        continue;
                    }
                }
                "department" => {
                    if matches!(role,b'C'|b'D'|b'S') && (x+z)%6==0 {(0.8,false,t.lamp,t.radius)}else{continue;}
                }
                "marais" | "splitrock" => {
                    if role==b'L' && z==4 && x==6 {
                        (1.30,false,Vec3::new(0.24,0.48,0.50),t.radius+1.7)
                    } else if z==0 && block==0x29 && (x==4 || x==8) {
                        (1.45,true,t.window,t.radius+1.)
                    } else if matches!(role, b'L' | b'A' | b'P') && (x + z) % 4 == 0 {
                        (0.9, false, t.lamp, t.radius)
                    } else {
                        continue;
                    }
                }
                _ => {
                    if z >= 2 && matches!(role, b'P' | b'A' | b'M') && (x + z) % 6 == 0 {
                        (0.8, false, t.lamp, t.radius)
                    } else {
                        continue;
                    }
                }
            };
            let expected = if role == b'c' && p.style == "garden-house" {
                2
            } else {
                4
            };
            let actual = (z..(z + 2).min(p.height))
                .flat_map(|zz| (x..(x + 2).min(p.width)).map(move |xx| p.role(xx, zz)))
                .filter(|&v| v == role)
                .count();
            if actual < expected {
                continue;
            }
            out.push(Anchor {
                at: Vec3::new(x as f32 + 1., y, z as f32 + 1.),
                tint,
                radius,
                window,
            });
        }
    }
    out
}
fn gain(p: Vec3, t: Theme, a: &[Anchor]) -> Vec3 {
    let mut illumination = Vec3::ZERO;
    for light in a {
        let d = p - light.at;
        let dist = Vec3::new(d.x, d.y * 1.7, d.z);
        let energy = (1. - dist.length_squared() / (light.radius * light.radius)).max(0.);
        let reveal = if light.window {
            (d.z * 0.63).clamp(0., 1.)
        } else {
            1.
        };
        // Max blend separates nearby lamps instead of multiplying a bright
        // chandelier bank by its number of painted subdivisions.
        illumination = illumination.max(light.tint * (energy * energy * reveal));
    }
    (t.base + illumination).clamp(Vec3::splat(0.68), Vec3::splat(1.48))
}
pub(super) fn finish(mesh: &mut TerrainMeshData, frame: &VisualWorldFrame, g: &GridGeometry) {
    let Some(p) = eligible(frame) else {
        return;
    };
    if !mesh.authored_cells.iter().any(|owner| {
        matches!(
            *owner,
            Some("northstar/room-relief" | "northstar/hatchery-equipment")
        )
    }) {
        return;
    }
    let t = theme(&p.style);
    let points = anchors(p, t);
    let origin = frame.grid_origin.as_vec2();
    for surface in [&mut mesh.solid, &mut mesh.textured] {
        for (&[x, y, z], [r, gain_g, b, _]) in surface.positions.iter().zip(&mut surface.colors) {
            let local = Vec3::new(
                ((x - g.origin_x) / g.tile_width + origin.x) * 0.5,
                y / (2. * g.tile_height),
                ((z - g.origin_z) / g.tile_height + origin.y) * 0.5,
            );
            if local.x < 0. || local.z < 0. || local.x > p.width as f32 || local.z > p.height as f32
            {
                continue;
            }
            let v = gain(local, t, &points);
            *r *= v.x;
            *gain_g *= v.y;
            *b *= v.z;
        }
    }
}

// Cut edge is only a few pixels wide, supported by the original map boundary.
// The inside half is planar, making even a two-row native wall read as an
// actual wall cut in section rather than a table-sized lump on the foreground.
pub(super) fn cutaway(k: &mut Kit<'_>, p: &Plan) -> bool {
    if matches!(p.style.as_str(), "landing" | "reservoir" | "crossing") {
        return false;
    }
    let q = k.plot;
    let f = k.p;
    if q.z + 2 >= p.height {
        if !floor_material::has_furnishing_material(k) {
            k.top(0.035);
        }
        if q.z + 1 == p.height {
            k.block([0., 16., -4.0, -1.5, 13.1, 16.], f.dark);
            k.block([0., 16., -1.5, 0.7, 13.1, 16.], f.body);
            k.block([0., 16., 0.7, 1.5, 12.8, 16.], f.cap);
            k.block([0., 16., -1.4, -0.9, 15.65, 16.], f.edge);
        }
        return true;
    }
    if q.z >= 2 && (q.x < 2 || q.x + 2 >= p.width) {
        if !floor_material::has_furnishing_material(k) {
            k.top(0.035);
        }
        // Thin real side shell; the row on the aisle side is the revealed
        // native wall footing. The wall reduces toward the south cut.
        if q.x == 0 || q.x + 1 == p.width {
            let (x, e) = if q.x == 0 { (0., 3.0) } else { (13., 16.) };
            let h = 5.8 - 2.8 * q.z as f32 / p.height as f32;
            k.block([x, e, -4.0, -1.5, 0., 16.], f.dark);
            k.block([x, e, -1.5, h - 0.6, 0., 16.], f.body);
            k.block([x, e, h - 0.6, h, 0., 16.], f.cap);
        }
        return true;
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn interior_light_domains_are_local_and_room_specific() {
        let p = plans()
            .iter()
            .find(|p| p.map == "MnDuluthManorHall")
            .unwrap();
        let t = theme(&p.style);
        let a = anchors(p, t);
        assert!(a.iter().any(|l| l.window));
        assert!(a.iter().any(|l| !l.window));
        let lamp = a.iter().find(|l| !l.window).unwrap();
        let near = gain(lamp.at, t, &a);
        let far = gain(Vec3::new(100., 0., 100.), t, &a);
        assert!(near.x > far.x + 0.3 && near.x > near.z);
        assert_eq!(far, t.base);
        let lab = theme("medical");
        let dark = theme("relay");
        assert_ne!(lab.back, t.back);
        assert!(lab.base.z > dark.base.x);
        let p0 = Vec3::new(lamp.at.x + 0.5, 0.0, lamp.at.z + 0.5);
        let p1 = p0 + Vec3::new(0.001, 0., 0.);
        assert!(gain(p0, t, &a).distance(gain(p1, t, &a)) < 0.01);
    }
}
