//! Tiny insulated fishing houses at the native winter-water footprint.
//! A 32x32 sheet is composed of independently paletted 8px glyphs. No
//! background/roof pixel can hide a real fishing hole outside the authored mask.
use super::{BattleTransitionTile, dynamic_ice};
use crystal_core::world::map::TilePosition;

pub(super) fn variant(origin: TilePosition) -> u16 {
    (i32::from(origin.x) * 7 + i32::from(origin.y) * 13).rem_euclid(3) as u16
}

pub(super) fn glyph(position: [i32; 2], origin: TilePosition) -> Option<[u8; 2]> {
    let x = position[0] - i32::from(origin.x) * 2;
    let y = position[1] - i32::from(origin.y) * 2;
    ((0..4).contains(&x) && (0..4).contains(&y)).then_some([x as u8, y as u8])
}

pub(super) fn paint(frame: &mut BattleTransitionTile, [gx, gy]: [u8; 2], style: u16, night: bool) {
    let ice = dynamic_ice::palette(night)[0];
    let body = match (style, night) {
        (0, false) => [158, 72, 52], (0, true) => [91, 49, 66],
        (1, false) => [65, 116, 88], (1, true) => [38, 73, 77],
        (_, false) => [184, 137, 64], (_, true) => [109, 83, 63],
    };
    let trim = if night {[174, 195, 217]} else {[244, 248, 247]};
    let shadow = if night {[25, 38, 59]} else {[46, 54, 61]};
    let window = if night {[245, 178, 84]} else {[231, 188, 108]};
    // Front window is its own four-color tile, while the roof receives white snow.
    let window_glyph = gx == 1 && gy == 2;
    frame.palette = [ice, if window_glyph {window} else {trim}, body, shadow];
    frame.priority_from_row = None;
    for y in 0..8usize { for x in 0..8usize {
        let (px, py) = (usize::from(gx) * 8 + x, usize::from(gy) * 8 + y);
        let ink = if py == 30 && (3..=8).contains(&px) || py == 30 && (23..=28).contains(&px) {3}
        else if (29..=30).contains(&py) && (4..=27).contains(&px) {2}
        else if (15..=28).contains(&py) && (3..=28).contains(&px) {
            if px == 3 || px == 28 || py == 28 || py == 15 {3}
            // Warm little square window, muntin and recessed doorway.
            else if (9..=14).contains(&px) && (17..=22).contains(&py) {
                if matches!(px, 9|12|14) || matches!(py,17|20|22) {3} else {1}
            } else if (18..=24).contains(&px) && (19..=28).contains(&py) {
                if px == 23 && py == 25 {1} else if px == 18 || px == 24 || py == 19 {2} else {3}
            } else if px % 5 == 0 && py != 16 {3} else if py == 16 || py == 27 {1} else {2}
        }
        // A cap projects a little past the wall on both sides. Its shoulder
        // melts into a stepped eave, with seam and snow streaks across the roof.
        else if (2..=14).contains(&py) {
            let inset = if py < 8 { (8 - py) * 2 } else {0};
            if px < 1 + inset || px > 30 - inset {0}
            else if px == 1 + inset || px == 30 - inset || py == 14 {3}
            else if py == 13 || (py >= 10 && px % 9 == 0) {2}
            else if py == 11 && px % 9 == 5 {2} else {1}
        } else {0};
        frame.indices[y*8+x] = ink;
    }}
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn seasonal_house_uses_exact_32px_footprint_and_day_night_swatches() {
        let o=TilePosition::new(13,21);
        assert_eq!(glyph([26,42],o),Some([0,0]));
        assert_eq!(glyph([29,45],o),Some([3,3]));
        assert_eq!(glyph([30,45],o),None);
        let mut day=BattleTransitionTile{indices:[0;64],palette:[[0;3];4],priority_from_row:None};
        let mut night=day.clone();
        paint(&mut day,[1,2],0,false);paint(&mut night,[1,2],0,true);
        assert_eq!(day.indices,night.indices);assert_ne!(day.palette,night.palette);
        assert!(day.indices.contains(&1)&&day.indices.contains(&3));
        for v in 0..3 { for y in 0..4 { for x in 0..4 {paint(&mut day,[x,y],v,false);assert!(day.indices.iter().all(|i|*i<4));} } }
    }
}
