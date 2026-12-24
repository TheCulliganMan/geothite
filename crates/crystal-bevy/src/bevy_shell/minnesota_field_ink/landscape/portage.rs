//! Gunflint lowlands and the two slopes into Ely. The walking trail is
//! compact tan soil, and exposed roots and lake margins grow sedges. Keep
//! the existing pine and grass drawings, including their collision cues.

use super::{BattleTransitionTile, Palette, Stand, Surface, variation, winter};

const MOSS: [u8; 3] = [177, 230, 139];
const SHADE: [u8; 3] = [121, 187, 118];

fn mix(cold: Palette, bare: Palette, thaw: u16) -> Palette {
    if thaw == 0 {
        return cold;
    }
    if thaw == 32 {
        return bare;
    }
    std::array::from_fn(|i| {
        std::array::from_fn(|j| {
            let a = u16::from(cold[i][j]);
            let b = u16::from(bare[i][j]);
            ((a * (32 - thaw) + b * thaw + 16) / 32) as u8
        })
    })
}

pub(in crate::bevy_shell::minnesota_field_ink) fn rock(thaw: u16) -> Palette {
    mix(
        winter::ROCK,
        [
            [241, 221, 174],
            [182, 158, 128],
            [136, 110, 97],
            [78, 64, 67],
        ],
        thaw,
    )
}

// Change only open patches of the old snowfield. The existing shading
// along the foot of each stand still marks its impassable edge.
fn meadow(tile: &mut BattleTransitionTile, x: i32, y: i32, thaw: u16) -> Palette {
    let seed = variation(x, y);
    if thaw > 12 {
        for i in [seed % 29, 32 + seed / 17 % 27] {
            if tile.indices[i] == 0 {
                tile.indices[i] = 2;
            }
        }
        if seed.is_multiple_of(11) {
            // A small fork of leaves with a lit tip, shorter than the
            // repeating rank of reeds in encounter grass.
            let base = 34 + seed / 7 % 4;
            for (offset, ink) in [(0, 3), (9, 2), (7, 2), (18, 1)] {
                if tile.indices[base - offset] == 0 {
                    tile.indices[base - offset] = ink;
                }
            }
        }
    }
    [MOSS, [219, 242, 153], [153, 211, 129], SHADE]
}

pub(super) fn expose(
    tile: &mut BattleTransitionTile,
    surface: Surface,
    stand: Option<Stand>,
    x: i32,
    y: i32,
    thaw: u16,
) {
    if thaw == 0 {
        return;
    }
    let bare = match stand {
        Some(Stand::Tree) => [MOSS, [119, 190, 99], [51, 133, 86], [23, 75, 67]],
        Some(Stand::Headbutt) => [MOSS, [185, 211, 94], [77, 151, 74], [42, 85, 66]],
        Some(Stand::Detail(_)) => tile.palette.map(|color| match color {
            winter::POWDER => MOSS,
            winter::BANK => SHADE,
            _ => color,
        }),
        None => match surface {
            Surface::Snow => meadow(tile, x, y, thaw),
            Surface::Rush => [MOSS, [127, 197, 87], [57, 143, 80], [26, 75, 63]],
            Surface::Trail => [[255, 244, 201], [220, 192, 147], [237, 216, 166], MOSS],
            Surface::Gravel => [
                [220, 199, 160],
                [198, 169, 131],
                [163, 136, 112],
                [104, 86, 86],
            ],
            Surface::Rock => {
                tile.palette = rock(thaw);
                return;
            }
            // In particular, a slippery ice sheet always keeps its blue
            // fractures and dark edge, even down in the forest.
            _ => return,
        },
    };
    tile.palette = mix(tile.palette, bare, thaw);
}
