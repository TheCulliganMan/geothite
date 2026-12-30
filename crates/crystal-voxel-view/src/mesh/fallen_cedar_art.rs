//! The five fallen cedars in the Preserve. Each trunk follows its mapped
//! strip, with a flared cut end, twisted bark and a splintered crown.

use std::f32::consts::TAU;

use bevy::math::Vec3;
use crystal_core::northstar::fallen_cedar::Site;

type Paint = [f32; 4];
pub(super) type Face = ([[f32; 3]; 4], Paint);

pub(super) const SNOW: Paint = [0.84, 0.92, 0.97, 1.];
const WOOD: Paint = [0.69, 0.392, 0.175, 1.];
const BARK: Paint = [0.253, 0.127, 0.075, 1.];
const CREASE: Paint = [0.068, 0.033, 0.021, 1.];

fn shade([r, g, b, a]: Paint, strength: f32) -> Paint {
    [r * strength, g * strength, b * strength, a]
}

fn face(out: &mut Vec<Face>, points: [Vec3; 4], paint: Paint) {
    out.push((points.map(|p| p.to_array()), paint));
}

struct Stem {
    start: Vec3,
    end: Vec3,
    radius: [f32; 2],
    phase: f32,
    trunk: bool,
}

impl Stem {
    fn center(&self, t: f32) -> Vec3 {
        let mut p = self.start.lerp(self.end, t);
        if self.trunk {
            let bend = (t * 3.6 + self.phase).sin() * t * (1. - t);
            p.z += 0.96 * bend;
            p.y += 0.127 * bend;
        }
        p
    }

    fn ring(&self, j: usize, count: usize, sides: usize) -> Vec<Vec3> {
        let t = j as f32 / count as f32;
        let axis = (self.end - self.start).normalize();
        let side = axis.cross(Vec3::Y).normalize();
        let up = side.cross(axis);
        let base = self.radius[0] + (self.radius[1] - self.radius[0]) * t;
        (0..sides).map(|i| {
            let angle = TAU * i as f32 / sides as f32;
            let wave = 3. * angle + self.phase;
            let twist = angle + 0.145 * (self.phase + 4.4 * t).sin() + 0.21 * t;
            // The fibers do not all shed their plates at the same height.
            // Neighbors share this ring even where it runs obliquely.
            let stagger = if j == 0 || j == count {
                t
            } else {
                t + 0.32 * (wave + 1.7 * j as f32).sin() / count as f32
            };
            let grain = 0.044 * (wave + 1.37 * t).cos()
                + 0.032 * (7. * angle + self.phase + t).sin();
            let flare = if self.trunk {
                0.27 * (1. - t).powi(7) * (0.7 + 0.3 * wave.cos())
            } else {
                0.19 * (1. - t).powi(3)
            };
            let r = base * (1. + grain + flare);
            let mut p = self.center(stagger) + (side * twist.cos() + up * twist.sin()) * r;
            if j == count {
                let split = (8. * angle + self.phase).sin() * 0.5 + 0.5;
                let tip = 0.16 * wave.cos() + 0.72 * split.powi(5);
                p += axis * (tip * base);
            }
            p.y = p.y.max(0.);
            p
        }).collect()
    }

    fn end_grain(&self, out: &mut Vec<Face>, ring: &[Vec3], crown: bool) {
        let axis = (self.end - self.start).normalize();
        let center = if crown { self.end - axis * self.radius[1] * 0.21 } else { self.start };
        // Only the cut face has intact growth rings. A much wider split
        // on the snapped end exposes pale heartwood below the torn bark.
        let rings: &[f32] = if crown { &[1., 0.8, 0.43, 0.] } else {
            &[1., 0.86, 0.68, 0.60, 0.43, 0.37, 0.17, 0.]
        };
        for (k, radial) in rings.windows(2).enumerate() {
            for i in 0..ring.len() {
                let a = ring[i];
                let b = ring[(i + 1) % ring.len()];
                let mut q = [
                    center.lerp(a, radial[0]),
                    center.lerp(b, radial[0]),
                    center.lerp(b, radial[1]),
                    center.lerp(a, radial[1]),
                ];
                // Keep the two distinct rim vertices first at the pith.
                if crown {
                    q.swap(0, 1);
                    q.swap(2, 3);
                }
                let pigment = if k == 0 {
                    BARK
                } else if crown && (i == 3 || i == 8) {
                    shade(CREASE, 1.43)
                } else {
                    let grain = if k % 2 == 1 { 1.19 } else { 0.79 };
                    shade(WOOD, grain + 0.07 * (i as f32 + self.phase).sin())
                };
                face(out, q, pigment);
            }
        }
    }

    fn draw(&self, out: &mut Vec<Face>, mut snow: Option<&mut Vec<Face>>) {
        let (count, sides) = if self.trunk { (19, 20) } else { (4, 10) };
        let mut last = self.ring(0, count, sides);
        if self.trunk {
            self.end_grain(out, &last, false);
        }
        for j in 1..=count {
            let next = self.ring(j, count, sides);
            for i in 0..sides {
                let k = (i + 1) % sides;
                let panel = [last[i], next[i], next[k], last[k]];
                let angle = TAU * (i as f32 + 0.5) / sides as f32;
                let strand = self.phase + angle * 7.;
                let v = j as f32;
                let tone = 0.99 + 0.24 * strand.sin() + 0.115 * (v * 0.59 + strand).sin()
                    + 0.14 * angle.sin();
                face(out, panel, shade(BARK, tone));
                if self.trunk && angle.sin() > -0.47 {
                    weather(out, panel, strand, v);
                }
            }
            if let Some(powder) = snow.as_deref_mut() {
                snow_band(powder, &last, &next, j, count, self.phase);
            }
            last = next;
        }
        self.end_grain(out, &last, true);
    }
}

// Lift a tapered flake off its own facet. Both tips blend back into
// the grain, so the fine shadow lines turn with the trunk.
fn weather(out: &mut Vec<Face>, [a, b, c, d]: [Vec3; 4], strand: f32, v: f32) {
    let normal = (b - a).cross(d - a).normalize_or_zero();
    let at = |t: f32, u: f32, lift: f32| {
        a.lerp(b, t).lerp(d.lerp(c, t), u) + normal * lift
    };
    let curl = (strand + 1.73 * v).sin();
    let offset = 0.44 + 0.17 * (strand * 1.31 + v * 0.36).cos();
    if curl > -0.45 {
        let peel = (strand * 2. + v * 0.65).cos() > 0.6;
        let width = if peel { 0.19 } else { 0.078 };
        let tip = at(0.97, offset + 0.16 * curl, 0.009);
        let middle = at(0.57, offset, 0.029);
        let root = at(0.01, offset - 0.125 * curl, 0.007);
        let light = if peel { shade(WOOD, 0.85) } else { shade(BARK, 1.42) };
        face(out, [root, at(0.27, offset - width, 0.012), tip, middle], CREASE);
        face(out, [root, middle, tip, at(0.69, offset + width, 0.013)], light);
    }

    // Broad lichen colonies on the wet upper side, with pale lobes
    // breaking away at the edges. Leave long runs of bare reddish wood.
    let wet = (v * 0.77 + strand * 0.065).sin() + 0.42 * curl + normal.y * 0.7;
    if wet < 1.14 || normal.y < 0.1 {
        return;
    }
    let moss = [0.194, 0.274, 0.077, 1.];
    let center = at(0.47, 0.46, 0.067);
    let edge = |i: usize| {
        let theta = TAU * i as f32 / 7.;
        let r = (0.34 + 0.1 * (3. * theta + strand).sin()) * (wet - 0.45).min(1.);
        at(0.47 + r * theta.cos(), 0.46 + r * theta.sin(), 0.018)
    };
    for i in 0..7 {
        let pigment = shade(moss, 1.17 + 0.36 * (strand + i as f32).sin());
        face(out, [edge(i), edge((i + 1) % 7), center, center], pigment);
    }
}

// Follow shared ring vertices. Taper down to the wood at both rims
// and down the sides instead of laying a second cylinder on top.
fn snow_band(
    powder: &mut Vec<Face>,
    last: &[Vec3],
    next: &[Vec3],
    j: usize,
    count: usize,
    phase: f32,
) {
    let lift = |p: Vec3, u: usize, i: usize| {
        let taper = if u == 0 || u == count || i == 3 || i == 7 { 0. } else { 1. };
        let gust = (phase + u as f32 * 0.66 + i as f32 * 0.72).sin();
        p + Vec3::Y * (0.122 + 0.044 * gust) * taper
    };
    for i in 3..7 {
        let points = [
            lift(last[i], j - 1, i),
            lift(next[i], j, i),
            lift(next[i + 1], j, i + 1),
            lift(last[i + 1], j - 1, i + 1),
        ];
        let light = 0.936 + 0.049 * (phase + j as f32 * 0.6 + i as f32).sin();
        face(powder, points, shade(SNOW, light));
    }
}

pub(super) fn faces(site: Site, snow: bool) -> Vec<Face> {
    let width = site.span[0] as f32;
    let phase = site.origin[0] as f32 * 0.37 + site.origin[1] as f32 * 0.93;
    let slope = 0.43 * phase.sin();
    let trunk = Stem {
        start: Vec3::new(1., 0.76, 2.04 + slope),
        end: Vec3::new(width - 1., 0.59, 1.96 - slope),
        radius: [0.838 + phase.cos() * 0.033, 0.566],
        phase,
        trunk: true,
    };
    let mut out = Vec::with_capacity(1320);
    let mut powder = Vec::new();
    trunk.draw(&mut out, snow.then_some(&mut powder));
    let limbs = if width > 12. { 5 } else if phase.sin() > 0. { 4 } else { 3 };
    for i in 0..limbs {
        let turn = phase + i as f32 * 2.64;
        let t = 0.19 + i as f32 * 0.68 / (limbs - 1) as f32 + 0.033 * turn.sin();
        let root = trunk.center(t);
        let reach = Vec3::new(0.66 * turn.cos(), 0.88 + 0.33 * turn.sin(), 0.93 * turn.sin());
        let limb = Stem {
            start: root + reach * 0.32,
            end: root + reach,
            radius: [0.25 - 0.052 * t, 0.095],
            phase: turn,
            trunk: false,
        };
        limb.draw(&mut out, None);
    }
    out.append(&mut powder);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]fn horizontal_trunk_is_closed_cedar_wood_with_inset_physical_winter_skin(){
        for site in crystal_core::northstar::fallen_cedar::SITES {
            let width = site.span[0] as f32;
            let a = faces(site, false);
            let b = faces(site, true);
            assert!(a.len()>600);assert!(b.len()>a.len()+30);assert_eq!(a,b[..a.len()]);
            assert!(b.iter().flat_map(|f|f.0).all(|p|p[0]>0.&&p[0]<width&&p[1]>=0.&&p[1]<2.4&&p[2]>0.&&p[2]<4.));
            assert!(b[a.len()..].iter().all(|(q,c)|q.iter().all(|p|p[1]>0.8)&&c[0]>0.7));
            assert!(a.iter().any(|(q,c)|q.iter().all(|p|p[0]<1.12)&&c[0]>0.68&&c[2]<0.40),"exposed left-end annual rings");
        }
    }
}
