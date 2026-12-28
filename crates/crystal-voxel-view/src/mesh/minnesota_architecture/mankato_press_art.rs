//! Exact original PRESS lettering as individually raised brass strokes.
//! No name substitution, raster texture or guessed typeface.
pub(super) const PRESS: [&str; 7] = [
    "####  ####  #####  ####  ####",
    "#   # #   # #     #     #    ",
    "#   # #   # #     #     #    ",
    "####  ####  ####   ###   ### ",
    "#     # #   #         #     #",
    "#     #  #  #         #     #",
    "#     #   # ##### ####  #### ",
];
pub(super) fn letter_runs() -> Vec<(usize, usize, usize)> {
    let mut r = Vec::new();
    for (y, row) in PRESS.iter().enumerate() {
        let mut x = 0;
        for span in row.as_bytes().chunk_by(|a, b| a == b) {
            if span[0] == b'#' {
                r.push((x, x + span.len(), y));
            }
            x += span.len();
        }
    }
    r
}
// True shallow recessed work roof, with ten metal courses on one continuous
// shallow drainage slope. Hidden backing stays below the complete top.
pub(super) type Face = ([[f32; 3]; 4], [f32; 3]);
pub(super) const BACKING_TOP: f32 = 5.12;
pub(super) const SNOW: [f32; 3] = [0.87, 0.932, 0.97];
pub(super) const INTERIOR: [f32; 4] = [0.47, 7.53, 0.77, 7.40];
fn height(x: f32) -> f32 {
    5.13 + 0.043 * ((x - 4.) / 3.53).abs()
}
pub(super) fn deck(snow: bool) -> Vec<Face> {
    let mut out = vec![];
    let [west, east, north, south] = INTERIOR;
    let q = |l: f32, r: f32, lift: f32, color: [f32; 3]| {
        (
            [
                [l, height(l) + lift, north],
                [r, height(r) + lift, north],
                [r, height(r) + lift, south],
                [l, height(l) + lift, south],
            ],
            color,
        )
    };
    for i in 0..10 {
        let l = west + (east - west) * i as f32 / 10.;
        let r = west + (east - west) * (i + 1) as f32 / 10.;
        let seam = 0.025;
        let base = [0.067, 0.145, 0.17];
        let color = base.map(|v| v * (0.92 + ((i * 7) % 5) as f32 * 0.035));
        out.push(q(l, r - seam, 0., color));
        out.push(q(r - seam, r, 0., [0.035, 0.080, 0.099]));
        // Contiguous physical mantle buries the actual seams. Same slope,
        // same full source roof width and depth, no exposed summer bars.
        if snow {
            out.push(q(l, r, 0.09, SNOW));
        }
    }
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn entire_recessed_roof_is_above_hidden_backing_and_snow_has_no_clear_gaps() {
        let clear = deck(false);
        let winter = deck(true);
        let [l, r, a, b] = INTERIOR;
        let area = |faces: &[Face]| {
            faces
                .iter()
                .map(|(q, _)| {
                    let u = [q[1][0] - q[0][0], q[1][2] - q[0][2]];
                    let v = [q[2][0] - q[0][0], q[2][2] - q[0][2]];
                    u[0] * v[1] - u[1] * v[0]
                })
                .sum::<f32>()
        };
        assert!((area(&clear) - (r - l) * (b - a)).abs() < 0.001);
        let snow = winter
            .iter()
            .copied()
            .filter(|(_, c)| *c == SNOW)
            .collect::<Vec<_>>();
        assert_eq!(snow.len(), 10);
        assert!((area(&snow) - (r - l) * (b - a)).abs() < 0.001);
        assert_eq!(snow[0].0[0][0], l);
        assert_eq!(snow[9].0[1][0], r);
        for q in snow.windows(2) {
            assert_eq!(q[0].0[1], q[1].0[0]);
            assert_eq!(q[0].0[2], q[1].0[3]);
        }
        assert!(
            clear
                .iter()
                .flat_map(|(q, _)| q)
                .all(|p| p[1] > BACKING_TOP)
        );
        assert!(
            snow.iter()
                .flat_map(|(q, _)| q)
                .all(|p| p[1] > BACKING_TOP + 0.09 && p[1] < 5.48)
        );
    }
    #[test]
    fn original_press_strokes_and_real_recessed_roof() {
        let runs = letter_runs();
        assert_eq!(
            runs.iter().map(|&(l, r, _)| r - l).sum::<usize>(),
            PRESS
                .iter()
                .map(|s| s.bytes().filter(|&b| b == b'#').count())
                .sum::<usize>()
        );
        assert!(runs.len() > 30 && runs.iter().all(|&(l, r, y)| l < r && r <= 29 && y < 7));
        assert_eq!(deck(false).len(), 20);
        assert_eq!(deck(true).len(), 30);
        assert!(deck(true).iter().flat_map(|(q, _)| q).all(|v| v[0] > 0.
            && v[0] < 8.
            && v[1] < 5.5
            && v[2] > 0.
            && v[2] < 8.));
    }
}
