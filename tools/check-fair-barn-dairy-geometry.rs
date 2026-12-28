#![allow(dead_code)]
#[derive(Clone, Copy)]
struct Plot {
    plan: usize,
    x: usize,
    z: usize,
}
struct Plan {
    style: String,
}
fn plans() -> &'static [Plan] {
    static P: std::sync::OnceLock<Vec<Plan>> = std::sync::OnceLock::new();
    P.get_or_init(|| {
        vec![
            Plan {
                style: "fairBarnWing".into(),
            },
            Plan {
                style: "fairDairyWing".into(),
            },
            Plan {
                style: "unrelated".into(),
            },
        ]
    })
}
type Paint = [f32; 3];
struct Kit<'a> {
    plot: Plot,
    parts: usize,
    top: usize,
    phantom: std::marker::PhantomData<&'a ()>,
}
impl Kit<'_> {
    fn block(&mut self, b: [f32; 6], color: Paint) {
        assert!(
            b[0] >= 0. && b[1] <= 16. && b[4] >= 0. && b[5] <= 16.,
            "out of source-local bounds {:?}",
            b
        );
        assert!(b[0] < b[1] && b[2] < b[3] && b[4] < b[5]);
        assert!(b.iter().all(|v| v.is_finite()) && color.iter().all(|v| (0.0..=1.0).contains(v)));
        self.parts += 1
    }
    fn top(&mut self, h: f32) {
        assert!(h < 0.1);
        self.top += 1
    }
    fn ring(&mut self, c: [f32; 2], p: &[(f32, f32, Paint)]) {
        for (r, h, _) in p {
            assert!(
                *r >= 0.
                    && *h >= 0.
                    && c[0] - r >= 0.
                    && c[0] + r <= 16.
                    && c[1] - r >= 0.
                    && c[1] + r <= 16.
            );
        }
        self.parts += 1
    }
}
#[path = "../crates/crystal-voxel-view/src/mesh/northstar_room_relief/fair_exhibits.rs"]
mod fair_exhibits;
#[test]
fn source_local_bounds() {
    for plan in 0..3 {
        for role in b'1'..=b'7' {
            for x in 0..4 {
                for z in 0..2 {
                    let mut k = Kit {
                        plot: Plot { plan, x, z },
                        parts: 0,
                        top: 0,
                        phantom: std::marker::PhantomData,
                    };
                    let got = fair_exhibits::fixture(&mut k, role);
                    assert_eq!(got, plan < 2);
                    if got {
                        assert!(k.parts > 0);
                        assert_eq!(k.top, 0)
                    }
                }
            }
        }
    }
    for plan in 0..2 {
        let mut k = Kit {
            plot: Plot { plan, x: 0, z: 0 },
            parts: 0,
            top: 0,
            phantom: std::marker::PhantomData,
        };
        assert!(fair_exhibits::fixture(&mut k, b'g'));
        assert_eq!(k.top, 1);
        assert_eq!(k.parts, 0)
    }
}
