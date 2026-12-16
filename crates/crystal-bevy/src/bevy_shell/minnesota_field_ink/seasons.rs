//! Change only identified vegetation slots, preserving contrast, the native
//! pattern and the darker night bank. Never recolor roofs by proximity.
use super::{BattleTransitionTile, GREEN, NIGHT_GREEN, Sheet};
use crystal_core::northstar::weather::{Region, Season, Sky};
use crystal_core::systems::time::TimeState;

pub(super) fn leaf_and_snow(
    scene: &mut Sheet<'_>,
    source: &[BattleTransitionTile],
    map: &str,
    time: &TimeState,
) {
    let sky = Sky::at(time, map);
    let protected = map.starts_with("MnBoundarySafari")
        || matches!(
            map,
            "MnBoundaryWaters" | "MnPreservePineEntry" | "MnElyShorePass"
        )
        || map.starts_with("MnR20C01");
    let strength = match sky.season {
        Season::Summer => return,
        Season::Spring => {
            if sky.depth > 0 {
                52
            } else {
                22
            }
        }
        Season::Autumn => {
            if time.current_date.month == 9 {
                40
            } else {
                78
            }
        }
        Season::Winter if protected || sky.region == Region::Superior => 20,
        Season::Winter => 45 + u16::from(sky.depth) * 9,
    };
    for (i, s) in source.iter().enumerate() {
        if !matches!(s.palette, GREEN | NIGHT_GREEN) {
            continue;
        }
        let swatch: [[u8; 3]; 3] = match sky.season {
            Season::Autumn if i % 3 == 0 => [[253, 211, 119], [232, 103, 46], [126, 45, 55]],
            Season::Autumn => [[255, 225, 141], [225, 155, 60], [117, 74, 50]],
            Season::Spring if sky.depth == 0 => [[239, 251, 174], [138, 221, 123], [48, 122, 84]],
            _ => [[235, 247, 253], [173, 211, 235], [62, 102, 155]],
        };
        let palette = &mut scene.tiles.to_mut()[i].palette;
        for (slot, color) in palette.iter_mut().zip(swatch) {
            for (v, target) in slot.iter_mut().zip(color) {
                let target =
                    u16::from(target) * (if s.palette == NIGHT_GREEN { 52 } else { 100 }) / 100;
                *v = ((u16::from(*v) * (100 - strength) + target * strength) / 100) as u8;
            }
        }
    }
}
