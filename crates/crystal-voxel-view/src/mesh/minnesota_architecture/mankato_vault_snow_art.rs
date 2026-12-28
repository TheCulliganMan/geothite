//! Exact Mankato vault snow coating. The roof is one continuous shell:
//! alternating exposed orange strips in the prior native Guide were not
//! structural beams. Coat the whole curved panel, including its seams.
pub(super) const LIFT: f32 = 0.115;
pub(super) const EDGE: f32 = 0.06;
pub(super) fn cap(a: f32, b: f32, ya: f32, yb: f32, depth: f32) -> [[f32; 3]; 4] {
    [
        [a, ya + LIFT, EDGE],
        [b, yb + LIFT, EDGE],
        [b, yb + LIFT, depth - EDGE],
        [a, ya + LIFT, depth - EDGE],
    ]
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn snow_is_a_continuous_twelve_panel_skin_above_the_clear_seams() {
        let curve = |j: usize| {
            let u = j as f32 / 12.;
            4.36 + 0.32 + (3.18 - 0.32) * (u * std::f32::consts::PI).sin().max(0.).sqrt()
        };
        let q: Vec<_> = (0..12)
            .map(|j| cap(j as f32, (j + 1) as f32, curve(j), curve(j + 1), 8.))
            .collect();
        for (j, panel) in q.iter().enumerate() {
            assert_eq!(panel[0][0], j as f32);
            assert_eq!(panel[1][0], (j + 1) as f32);
            assert!(
                panel
                    .iter()
                    .all(|p| p[0] >= 0. && p[0] <= 12. && p[2] > 0. && p[2] < 8.)
            );
            assert!(panel[0][1] > curve(j) + 0.078 && panel[1][1] > curve(j + 1) + 0.078);
            if j < 11 {
                assert_eq!(panel[1], q[j + 1][0]);
                assert_eq!(panel[2], q[j + 1][3]);
            }
        }
        assert_eq!(q[0][0][0], 0.);
        assert_eq!(q[11][1][0], 12.);
    }
}
