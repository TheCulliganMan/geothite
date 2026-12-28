//! Windblown winter fields beside the Red River. Eight-pixel source charts
//! join at the actual map seams. Only the authenticated flat stubble recipe
//! calls this painter; paths, grass encounters, water and bridge art do not.
use super::{BattleTransitionTile, Kind, Light, Palette, landscape};

pub(in crate::bevy_shell) const WINTER_FIELD: Palette = [
    [236, 247, 254], // unbroken snow, matches the adjacent winter lawn
    [215, 227, 234], // lee-side packed snow
    [183, 194, 187], // scoured snow over a dormant furrow
    [154, 167, 155], // exposed straw, never grassy encounter blades
];

// Integer smoothstep value noise in native world pixels; no per-glyph RNG,
// floats or isolated metatile stamps. Elongated noise in the direction of
// the field makes coherent windrows and large soft-edged snow drifts.
fn noise(x: i32, y: i32, cell_x: i32, cell_y: i32) -> i32 {
    let (gx, gy) = (x.div_euclid(cell_x), y.div_euclid(cell_y));
    let ease = |v: i32, size: i32| {
        let t = v.rem_euclid(size) * 256 / size;
        t * t * (768 - 2 * t) / 65536
    };
    let (u, v) = (ease(x, cell_x), ease(y, cell_y));
    let sample = |a, b| (landscape::variation(a + 71, b - 37) & 255) as i32;
    let mix = |a, b, t| (a * (256 - t) + b * t) / 256;
    mix(
        mix(sample(gx, gy), sample(gx + 1, gy), u),
        mix(sample(gx, gy + 1), sample(gx + 1, gy + 1), u),
        v,
    )
}

fn pigment(wx: i32, wy: i32, edge: i32, east: bool) -> u8 {
    let (across, along) = if east { (wx, wy) } else { (wy, wx) };
    let broad = noise(along + 191, across - 81, 76, 33);
    let fine = noise(along - 53, across + 137, 36, 19);
    let exposure = (broad * 2 + fine) / 3;
    // Curved wind-packed bands, tens of pixels long rather than the old
    // 10-pixel grid. The buried field rows retain their general direction.
    let bend = (noise(along, across, 60, 120) - 128) / 19;
    let phase = (across + bend + if east { 3 } else { 0 }).rem_euclid(15);
    let clump = landscape::variation(along.div_euclid(18), across.div_euclid(15)) as i32;
    let tip = (along + clump.rem_euclid(11)).rem_euclid(18);
    let ploughed = exposure > 147 && edge >= 3;
    let stalk = exposure > 165 && edge >= 4 && clump.rem_euclid(5) != 0;
    // At a headland, wind curls into the grass or road without painting
    // outside the stubble cell. Keep the outer pixels free of dark furrows.
    let lip = 1 + noise(wx + 5, wy - 7, 22, 22) / 80;
    if edge < lip {
        return 0;
    }
    if stalk && phase == 2 && tip < 2 {
        return 3; // exposed short straw stems
    }
    if stalk && phase == 1 && tip < 3 {
        return 2;
    }
    if ploughed && phase <= 2 && (fine > 104 || tip < 6) {
        return if phase == 0 && exposure > 167 { 2 } else { 1 };
    }
    // A broken lee ridge drifts across the furrows. Most of the field stays
    // clean snow, so the route's actual encounter blades remain distinct.
    let wind = noise(wx + wy / 2, wy - wx / 4, 78, 39);
    let drift = (wind * 3 + broad) / 4;
    if (drift > 150 && drift < 177 && fine > 104) || (drift > 177 && fine > 170 && phase <= 3) {
        return 1;
    }
    0
}

pub(super) fn paint(
    tile: &mut BattleTransitionTile,
    x: i32,
    y: i32,
    adjacent: [Kind; 4],
    light: Light,
) {
    tile.palette = light.illuminate(WINTER_FIELD);
    for (i, ink) in tile.indices.iter_mut().enumerate() {
        let (u, v) = ((i % 8) as i32, (i / 8) as i32);
        let (wx, wy) = (x * 8 + u, y * 8 + v);
        let edge = adjacent
            .iter()
            .zip([v, 7 - u, 7 - v, u])
            .filter_map(|(k, d)| {
                (!matches!(k, Kind::Stubble | Kind::Soil | Kind::Grass)).then_some(d)
            })
            .min()
            .unwrap_or(8);
        *ink = pigment(wx, wy, edge, wx >= 128 * 8);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn red_river_winter_stubble_has_coherent_buried_rows_and_clean_headland() {
        let mut counts = [0usize; 4];
        let mut patterns = std::collections::BTreeSet::new();
        // West and east have different plough direction, but both use the
        // same global chart and preserve recognizable snow-dominated fields.
        for (origin, end) in [(32, 80), (128, 176)] {
            for x in origin..end {
                for y in 12..44 {
                    let mut tile = BattleTransitionTile {
                        indices: [0; 64],
                        palette: [[0; 3]; 4],
                        priority_from_row: None,
                    };
                    paint(&mut tile, x, y, [Kind::Stubble; 4], Light::Day);
                    patterns.insert(tile.indices);
                    for value in tile.indices {
                        counts[value as usize] += 1;
                    }
                    let day = tile.indices;
                    paint(&mut tile, x, y, [Kind::Stubble; 4], Light::Night);
                    assert_eq!(
                        day, tile.indices,
                        "the night pass must only change pigments"
                    );
                    assert_eq!(tile.palette, Light::Night.illuminate(WINTER_FIELD));
                    paint(
                        &mut tile,
                        x,
                        y,
                        [Kind::Lawn, Kind::Stubble, Kind::Stubble, Kind::Stubble],
                        Light::Day,
                    );
                    assert_eq!(tile.indices[..8], [0; 8], "clean snowy headland");
                }
            }
        }
        let total: usize = counts.iter().sum();
        assert!(counts[0] > total / 2, "snow must dominate: {counts:?}");
        assert!(
            counts[1] > total / 25 && counts[1] < total / 2,
            "broken drift coverage: {counts:?}"
        );
        assert!(
            counts[2] > 0 && counts[3] > 0 && counts[3] < total / 40,
            "sparse exposed stems: {counts:?}"
        );
        assert!(patterns.len() > 100, "avoid repeated metatile stamps");
    }
}
