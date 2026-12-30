//! Mankato flower plots remaining after the valley streets are installed.
//! Four dormant flower phases in every complete all-FLOOR plot.

pub(super) fn native_bed(
    map: &str,
    bank: &str,
    block: u16,
    glyph: u16,
    p: [i32; 2],
    phase: [u8; 2],
) -> bool {
    if map != "MnMankato"
        || bank != "johto"
        || block != 4
        || glyph != 3
        || !matches!(phase, [1, 1] | [3, 1] | [0, 2] | [2, 2])
        || p.map(|v| v.rem_euclid(4) as u8) != phase
    {
        return false;
    }
    let [x, y] = p.map(|v| v.div_euclid(4));
    match y {
        3 => x == 16,
        4 => matches!(x, 3 | 7),
        5 => x == 9,
        7 => matches!(x, 4 | 10 | 14 | 18),
        10 => x == 20,
        12 => x == 14,
        13 => x == 6,
        14 => x == 13,
        15 => matches!(x, 2 | 6 | 7 | 16 | 19),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn each_valley_bed_keeps_four_flower_roots() {
        let mut count = 0;
        for y in -4i32..76 {
            for x in -4i32..100 {
                let p = [x, y];
                let phase = p.map(|v| v.rem_euclid(4) as u8);
                if native_bed("MnMankato", "johto", 4, 3, p, phase) {
                    count += 1;
                    assert!(!native_bed("MnR02C00R00", "johto", 4, 3, p, phase));
                    assert!(!native_bed("MnMankato", "johto", 4, 5, p, phase));
                    assert!(!native_bed("MnMankato", "johto", 1, 3, p, phase));
                    assert!(!native_bed("MnMankato", "johto_modern", 4, 3, p, phase));
                    assert!(!native_bed("MnMankato", "johto", 4, 3, p, [0, 0]));
                }
            }
        }
        assert_eq!(count, 17 * 4);
    }
}
