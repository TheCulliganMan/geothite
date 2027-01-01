//! Each branch grows from the bottom of one 16px walking square. The canopy
//! overhangs the verge. Only the crop changes when a tree is picked.
use bevy::prelude::{Assets, Image};
use crystal_core::northstar::berries::{Berry, BerryTree};
use image::{Rgba, RgbaImage};

use super::super::{
    OverworldDirectionArt, SOURCE_TILE_SIZE, SpriteArt, TILE_SIZE, northstar_cast, place_pixels,
};

// The fork and the skirt of root leaves show through gaps between sprays.
const TRUNK: &[&str] = &[
    "..##.......##...",
    "..#b##...##b#...",
    "...#ab###ba#....",
    "....#abbbb#.....",
    ".....#abb#......",
    ".##..#atb#..##..",
    "#gl###atb###lg#.",
    ".#gl#batbb#lg#..",
    "..##ba##tab##...",
    "...##....###....",
];

const SPRAY: &[&str] = &[
    "...###..##.",
    "..#whh##h#.",
    "##hhlghlg#.",
    "#hlggllggs#",
    ".#gshggss#.",
    "#hlglsslgs#",
    "#lgssgggs#.",
    ".##ss#ss#..",
    "...##.##...",
];

const TIPS: &[&str] = &[
    ".##....##.",
    "#wh#..#wh#",
    "#hlg##glh#",
    ".#ggllgg#.",
    "..##gs##..",
    "....##....",
];

const FAN: &[&str] = &[
    ".....###..",
    ".###.#wh#.",
    "#whh##lg#.",
    ".#llglg###",
    "..#ggglhh#",
    "...##ss##.",
];

const CAP: &[&str] = &[".ggg.", ".#p#.", "#ppfp", "#fpfp", ".ddd."];
const HONEY: &[&str] = &[
    ".gg..g.", ".#..##.", "#pp#pp#", "#pffpf#", "#ffdff#", "#fd#fd#", ".d..dd.",
];
const ROUND: &[&str] = &["..ggg.", ".#..#.", "#pp#pp", "#ffpff", ".ddffd", "..#dd."];
const SMALL: &[&str] = &[".gg.g.", "#pp#g.", "#ff#pp", ".ddffd", "..#dd."];
const BUD: &[&str] = &[".l.", "ghg", ".s."];

struct Crown {
    image: RgbaImage,
    tree: BerryTree,
}

impl Crown {
    fn stamp(&mut self, x: u32, y: u32, rows: &[&str], flip: bool) {
        let [shine, fruit, shade] = self.tree.fruit.colors();
        let leaves = if self.tree.snow {
            [
                [27, 67, 76],
                [42, 101, 94],
                [83, 145, 132],
                [174, 209, 231],
                [246, 253, 255],
            ]
        } else {
            match self.tree.fruit {
                Berry::Haskap | Berry::Blueberry | Berry::Cranberry => [
                    [19, 72, 65],
                    [36, 116, 84],
                    [66, 156, 96],
                    [131, 202, 116],
                    [208, 237, 146],
                ],
                _ => [
                    [35, 74, 54],
                    [61, 126, 62],
                    [98, 169, 67],
                    [166, 207, 76],
                    [238, 242, 139],
                ],
            }
        };
        for (row, line) in rows.iter().enumerate() {
            for (column, ink) in line.bytes().enumerate() {
                let [r, g, b] = match ink {
                    b'#' => [29, 43, 49],
                    b'b' => [102, 54, 53],
                    b'a' => [176, 96, 53],
                    b't' => [244, 174, 92],
                    b's' => leaves[0],
                    b'g' => leaves[1],
                    b'l' => leaves[2],
                    b'h' => leaves[3],
                    b'w' => leaves[4],
                    b'p' => shine,
                    b'f' => fruit,
                    b'd' => shade,
                    _ => continue,
                };
                let offset = if flip {
                    line.len() - column - 1
                } else {
                    column
                };
                self.image
                    .put_pixel(x + offset as u32, y + row as u32, Rgba([r, g, b, 255]));
            }
        }
    }

    fn draw(tree: BerryTree) -> RgbaImage {
        let mut crown = Self {
            image: RgbaImage::new(24, 26),
            tree,
        };
        for (y, inset) in [(22, 6), (23, 3), (24, 4), (25, 7)] {
            for x in inset..24 - inset {
                crown.image.put_pixel(x, y, Rgba([22, 36, 48, 85]));
            }
        }
        crown.stamp(4, 15, TRUNK, false);
        let low = matches!(
            tree.fruit,
            Berry::Cranberry | Berry::Cloudberry | Berry::Blueberry | Berry::WildStrawberry
                | Berry::ArcticRaspberry | Berry::Lingonberry | Berry::Wintergreen
                | Berry::Dewberry | Berry::Bunchberry | Berry::Bearberry | Berry::Partridgeberry
        );
        let wide = matches!(
            tree.fruit,
            Berry::Thimbleberry | Berry::Raspberry | Berry::Gooseberry | Berry::BlackRaspberry
                | Berry::Blackberry | Berry::Buffaloberry | Berry::Dewberry
        );
        let lift = if low {
            4
        } else if wide {
            2
        } else {
            0
        };
        let inset = if wide { 0 } else { 2 };
        let crest = if wide { TIPS } else { FAN };
        crown.stamp(
            7,
            lift,
            crest,
            matches!(tree.fruit, Berry::Haskap | Berry::Cranberry),
        );
        crown.stamp(6, lift + 3, SPRAY, true);
        crown.stamp(inset, 7 + lift / 2, SPRAY, false);
        crown.stamp(13 - inset, 6 + lift / 2, SPRAY, true);
        crown.stamp(6, 9 + lift / 2, SPRAY, false);
        crown.stamp(1 + inset, 12, SPRAY, true);
        crown.stamp(12 - inset, 11, SPRAY, false);
        crown.stamp(7, 14, TIPS, true);
        let bunch = match tree.fruit {
            Berry::Haskap => HONEY,
            Berry::Thimbleberry | Berry::Raspberry | Berry::Cloudberry | Berry::WildStrawberry
            | Berry::BlackRaspberry | Berry::ArcticRaspberry | Berry::Blackberry | Berry::Dewberry => CAP,
            Berry::Blueberry | Berry::Juneberry | Berry::BlackCurrant | Berry::RedCurrant
            | Berry::Bunchberry | Berry::Chokeberry | Berry::Nannyberry => SMALL,
            _ => ROUND,
        };
        let clusters = if low {
            [(11, 5), (5, 11), (18, 10), (12, 14)]
        } else {
            [
                (11, 4 + lift),
                (5 + inset, 9 + lift / 2),
                (18 - inset, 9),
                (11, 14),
            ]
        };
        for (i, (x, y)) in clusters.into_iter().enumerate() {
            let stamp = if tree.ripe { bunch } else { BUD };
            let left = x - (stamp[0].len() / 2) as u32;
            crown.stamp(left, y, stamp, i == 2);
        }
        crown.image
    }
}

pub(super) fn art(tree: BerryTree, time: &str, images: &mut Assets<Image>) -> SpriteArt {
    let mut pixels = Crown::draw(tree);
    for pixel in pixels.pixels_mut() {
        let [r, g, b, a] = pixel.0;
        let [r, g, b] = place_pixels::pigment([r, g, b], time);
        *pixel = Rgba([r, g, b, a]);
    }
    let pose = OverworldDirectionArt {
        standing: northstar_cast::upload(pixels, TILE_SIZE / SOURCE_TILE_SIZE as f32, images),
        walking: None,
        alternate_walking: None,
    };
    SpriteArt {
        down: pose.clone(),
        up: pose.clone(),
        left: pose.clone(),
        right: pose,
    }
}
