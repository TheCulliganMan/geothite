//! SugarLoaf bluff's physical stratified warm sandstone. The plan is exactly
//! the existing 4x16 WALL rock column; the four adjacent tree blocks retain
//! their independently authored native conifers and their original heights.
pub(super) type Face = ([[f32; 3]; 4], [f32; 3]);
const N: usize = 24;
const ROCK: [[f32; 3]; 5] = [
    [0.34, 0.16, 0.12],
    [0.47, 0.23, 0.17],
    [0.61, 0.36, 0.23],
    [0.72, 0.48, 0.30],
    [0.80, 0.59, 0.37],
];
const FISSURE: [f32; 3] = [0.24, 0.12, 0.105];
pub(super) const SNOW: [f32; 3] = [0.88, 0.93, 0.97];
#[derive(Clone, Copy)]
struct Ring {
    y: f32,
    x: f32,
    z: f32,
    rx: f32,
    rz: f32,
}
impl Ring {
    fn p(self, i: usize) -> [f32; 3] {
        let i = i % N;
        let a = std::f32::consts::TAU * i as f32 / N as f32;
        let noise = 1. - 0.035 * (i % 4) as f32 - 0.028 * ((i * 7) % 5) as f32;
        // A persistent deeply shadowed discontinuity in the east rim, matching
        // the fissure visible in the source cliff, not a row of square tiles.
        let fissure = if i == 0 || i == N - 1 {
            0.78
        } else if i == 1 {
            0.90
        } else {
            1.
        };
        [
            self.x + self.rx * a.cos() * noise * fissure,
            self.y,
            self.z + self.rz * a.sin() * noise,
        ]
    }
}
const RINGS: [Ring; 14] = [
    Ring {
        y: 0.,
        x: 2.,
        z: 8.,
        rx: 1.94,
        rz: 7.84,
    },
    Ring {
        y: 0.62,
        x: 2.,
        z: 8.,
        rx: 1.93,
        rz: 7.70,
    },
    Ring {
        y: 0.74,
        x: 2.,
        z: 8.1,
        rx: 1.77,
        rz: 7.36,
    },
    Ring {
        y: 1.38,
        x: 2.,
        z: 8.35,
        rx: 1.78,
        rz: 7.04,
    },
    Ring {
        y: 1.53,
        x: 2.03,
        z: 8.63,
        rx: 1.53,
        rz: 6.13,
    },
    Ring {
        y: 2.33,
        x: 2.03,
        z: 8.88,
        rx: 1.57,
        rz: 5.45,
    },
    Ring {
        y: 2.50,
        x: 2.07,
        z: 9.40,
        rx: 1.30,
        rz: 4.80,
    },
    Ring {
        y: 3.25,
        x: 2.10,
        z: 9.88,
        rx: 1.37,
        rz: 4.15,
    },
    Ring {
        y: 3.43,
        x: 2.13,
        z: 10.25,
        rx: 1.15,
        rz: 3.53,
    },
    Ring {
        y: 4.20,
        x: 2.15,
        z: 10.71,
        rx: 1.16,
        rz: 2.79,
    },
    Ring {
        y: 4.34,
        x: 2.15,
        z: 10.80,
        rx: 1.00,
        rz: 2.43,
    },
    Ring {
        y: 5.00,
        x: 2.17,
        z: 10.98,
        rx: 1.06,
        rz: 2.27,
    },
    Ring {
        y: 5.13,
        x: 2.13,
        z: 11.06,
        rx: 0.87,
        rz: 1.88,
    },
    Ring {
        y: 5.54,
        x: 2.12,
        z: 11.02,
        rx: 0.97,
        rz: 1.62,
    },
];
fn shade(c: [f32; 3], step: usize, i: usize) -> [f32; 3] {
    let w = 0.91 + 0.035 * ((i * 5 + step * 3) % 6) as f32;
    c.map(|v| (v * w).clamp(0., 1.))
}
fn upward(q: [[f32; 3]; 4]) -> bool {
    let a = [q[1][0] - q[0][0], q[1][1] - q[0][1], q[1][2] - q[0][2]];
    let b = [q[2][0] - q[0][0], q[2][1] - q[0][1], q[2][2] - q[0][2]];
    let n = [
        a[2] * b[1] - a[1] * b[2],
        a[0] * b[2] - a[2] * b[0],
        a[0] * b[1] - a[1] * b[0],
    ];
    n[1] > 0.4 * (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt()
}
pub(super) fn bluff(snow: bool) -> Vec<Face> {
    let mut o = vec![];
    for k in 0..RINGS.len() - 1 {
        let (a, b) = (RINGS[k], RINGS[k + 1]);
        let shelf = k % 2 == 1;
        for i in 0..N {
            let j = i + 1;
            let q = [a.p(i), a.p(j), b.p(j), b.p(i)];
            let c = if i == 0 || i == N - 1 {
                FISSURE
            } else if shelf {
                ROCK[4]
            } else {
                ROCK[(k / 2 + i % 3) % 4]
            };
            o.push((q, shade(c, k, i)));
            if snow && shelf && i != 0 && i != N - 1 && upward(q) {
                let mut p = q;
                for v in &mut p {
                    v[1] += 0.042;
                }
                o.push((p, SNOW));
            }
        }
    }
    let top = RINGS[RINGS.len() - 1];
    for i in 0..N {
        let j = i + 1;
        let q = [
            [top.x, top.y + 0.065, top.z],
            top.p(i),
            top.p(j),
            [top.x, top.y + 0.065, top.z],
        ];
        o.push((q, ROCK[4]));
        if snow {
            let mut p = q;
            for v in &mut p {
                v[1] += 0.055;
            }
            o.push((p, SNOW));
        }
    }
    o
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sandstone_crown_and_shelves_match_exact_rock_plan() {
        let a = bluff(false);
        let b = bluff(true);
        assert_eq!(a.len(), 13 * 24 + 24);
        assert!(b.len() - a.len() > 60);
        assert!(
            b.iter()
                .filter(|(_, c)| *c == SNOW)
                .all(|(q, _)| upward(*q))
        );
        for (q, _) in b {
            assert!(q.iter().all(|p| p[0] > 0.
                && p[0] < 4.
                && p[1] >= 0.
                && p[1] < 5.8
                && p[2] > 0.
                && p[2] < 16.));
            let a = [q[1][0] - q[0][0], q[1][1] - q[0][1], q[1][2] - q[0][2]];
            let b = [q[2][0] - q[0][0], q[2][1] - q[0][1], q[2][2] - q[0][2]];
            assert!(
                (a[0] * b[1] - a[1] * b[0]).abs()
                    + (a[1] * b[2] - a[2] * b[1]).abs()
                    + (a[2] * b[0] - a[0] * b[2]).abs()
                    > 0.000001
            );
        }
    }
}
