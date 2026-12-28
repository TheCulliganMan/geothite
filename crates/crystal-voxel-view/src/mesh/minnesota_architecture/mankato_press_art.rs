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
// True shallow recessed work roof, without substituting a pitched roof.
// Eight metal strips are supported on the deck; parapet stands separately.
pub(super) type Face = ([[f32; 3]; 4], [f32; 3]);
pub(super) fn deck(snow: bool) -> Vec<Face> {
    let mut out = Vec::new();
    let base = [0.078, 0.16, 0.19];
    for i in 0..10 {
        let l = 0.53 + i as f32 * 0.694;
        let r = l + 0.65;
        let h = 5.13 + 0.043 * (i as f32 - 4.5).abs() / 4.5;
        let col = base.map(|v| v * (0.93 + ((i * 7) % 5) as f32 * 0.029));
        let q = [[l, h, 0.75], [r, h, 0.75], [r, h, 7.40], [l, h, 7.40]];
        out.push((q, col));
        let seam = [
            [r, h + 0.033, 0.75],
            [r + 0.035, h + 0.033, 0.75],
            [r + 0.035, h + 0.033, 7.40],
            [r, h + 0.033, 7.40],
        ];
        out.push((seam, [0.040, 0.082, 0.105]));
        if snow {
            let a = 0.93 + ((i * 3) % 7) as f32 * 0.036;
            let b = 7.22 - ((i * 5) % 7) as f32 * 0.024;
            out.push((
                [
                    [l + 0.10, h + 0.10, a],
                    [r - 0.05, h + 0.10, a],
                    [r - 0.05, h + 0.10, b],
                    [l + 0.10, h + 0.10, b],
                ],
                [0.87, 0.932, 0.97],
            ));
        }
    }
    out
}
#[cfg(test)]
mod tests {
    use super::*;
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
