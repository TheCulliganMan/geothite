//! Native Route2 farmhouse flower lawn, not the cultivated wheat or compacted
//! access track around it. Both complete 0x74 FLOOR plots preserve their source
//! identities (including the byte-identical Kanto donor). Coordinates are
//! owner-local 8px source-cell units, shared by both adjacent planted plots.
const ORIGIN: [i32; 2] = [104, 76];
const SPAN: [i32; 2] = [8, 4];
const GLYPHS: [u16; 16] = [44, 44, 44, 44, 44, 3, 44, 3, 3, 44, 3, 44, 44, 44, 44, 44];
pub(super) fn source(
    map: &str,
    bank: &str,
    block: u16,
    phase: [u8; 2],
    glyph: u16,
    local: [i32; 2],
    label: Option<&str>,
) -> bool {
    if map != "MnR02C00R00"
        || !matches!(bank, "mn_prairie_kanto" | "kanto")
        || block != 0x74
        || !matches!(label, None | Some("johto/flowers"))
    {
        return false;
    }
    let [x, y] = [local[0] - ORIGIN[0], local[1] - ORIGIN[1]];
    if !(0..SPAN[0]).contains(&x)
        || !(0..SPAN[1]).contains(&y)
        || phase != [(x % 4) as u8, (y % 4) as u8]
    {
        return false;
    }
    GLYPHS[(y % 4 * 4 + x % 4) as usize] == glyph
}
fn noise(x: f32, y: f32) -> f32 {
    (x * 1.11 + y * 0.61).sin() * (y * 0.76 - x * 0.43).cos()
}
pub(super) fn pigment(source: [f32; 4], local: [f32; 2], snow: f32) -> [f32; 4] {
    let [x, y] = [local[0] - ORIGIN[0] as f32, local[1] - ORIGIN[1] as f32];
    // Same wobbled continuous bed across both native blocks. The existing
    // path blend remains exactly at each actual outside edge, fading toward
    // richer shaded moss/soil in the centre. No checkerboard cell colors.
    let edge = x.min(SPAN[0] as f32 - x).min(y).min(SPAN[1] as f32 - y);
    let t = (edge / (0.90 + 0.20 * noise(x * 0.45, y * 0.40))).clamp(0., 1.);
    let weight = t * t * (3. - 2. * t) * (1. - snow.clamp(0., 1.));
    let shade = 0.042 * noise(x * 0.35 + 2., y * 0.75 + 1.) + 0.018 * noise(x * 2.4, y * 2.3);
    let moss = [0.26 + shade, 0.40 + shade, 0.14 + shade * 0.65];
    let mut out = source;
    for i in 0..3 {
        out[i] = (out[i] + (moss[i] - out[i]) * weight).clamp(0., 1.);
    }
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn complete_actual_flower_lawn_not_fields_or_path() {
        let mut flowers = 0;
        for y in 0..4 {
            for x in 0..8 {
                let g = GLYPHS[(y * 4 + x % 4) as usize];
                for bank in ["mn_prairie_kanto", "kanto"] {
                    assert!(source(
                        "MnR02C00R00",
                        bank,
                        0x74,
                        [(x % 4) as u8, y as u8],
                        g,
                        [104 + x, 76 + y],
                        if g == 3 { Some("johto/flowers") } else { None }
                    ));
                }
                assert!(!source(
                    "MnR02C00R00",
                    "mn_prairie_kanto",
                    0x31,
                    [(x % 4) as u8, y as u8],
                    g,
                    [104 + x, 76 + y],
                    None
                ));
                assert!(!source(
                    "MnR02C00R00",
                    "mn_prairie_kanto",
                    0x74,
                    [(x % 4) as u8, y as u8],
                    g ^ 1,
                    [104 + x, 76 + y],
                    None
                ));
                if g == 3 {
                    flowers += 1;
                }
            }
        }
        assert_eq!(flowers, 8);
        let base = [0.60, 0.47, 0.09, 1.];
        for p in [[104., 77.5], [112., 77.5], [107.5, 76.], [107.5, 80.]] {
            assert_eq!(pigment(base, p, 0.), base);
        }
        let c = pigment(base, [108., 78.], 0.);
        assert!(c[1] > c[0] && c[1] > c[2]);
        assert_eq!(pigment(base, [108., 78.], 1.), base);
        assert_eq!(
            pigment(base, [108., 78.], 0.),
            pigment(base, [108., 78.], 0.)
        );
    }
}
