//! Northstar's default frame. The printer and the cursor keep their original
//! tile coordinates. Alternate frames still come from the player's pack.
use bevy::prelude::{Assets, Handle, Image, Sprite, Transform, Vec2};

use super::battle_panel::{GOLD, Ink, MINT, NIGHT, PAPER, Panel};
use super::{SpriteFrame, TILE_SIZE, WindowFrameArt, field_window_center};

const INK: Ink = [5, 13, 32];
const BRASS: Ink = [186, 117, 54];
const FOAM: Ink = [199, 255, 238];
const PINE: Ink = [29, 94, 105];

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
pub(super) enum Scene {
    Mother(super::northstar_field::Skin),
    #[cfg(feature = "voxel-view")]
    Kitchen,
    Station,
    Partner(Starter),
}

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
pub(super) enum Starter {
    Pouchid,
    Kindlit,
    Birchit,
}

impl Starter {
    pub(super) fn scene(species: &str) -> Scene {
        match species {
            "POUCHID" => Scene::Partner(Self::Pouchid),
            "KINDLIT" => Scene::Partner(Self::Kindlit),
            "BIRCHIT" => Scene::Partner(Self::Birchit),
            _ => Scene::Station,
        }
    }
}

// The native frontsprite stays on its bench at x=80. Keep the UI wholly outside
// the 56x56 sprite footprint and textbox, with a visible type cue through both
// the animated preview and the actual yes/no choice.
fn partner_station(starter: Starter) -> Vec<u8> {
    let (index, kind, trim, face) = match starter {
        Starter::Pouchid => ("01/03", "GRASS", [163, 226, 134], [34, 82, 53]),
        Starter::Kindlit => ("02/03", "FIRE", [255, 170, 100], [108, 48, 45]),
        Starter::Birchit => ("03/03", "WATER", [122, 213, 255], [37, 76, 117]),
    };
    let mut p = Panel {
        width: 160,
        pixels: super::keepsakes_illustrations::station(),
    };
    p.rect(0, 0, 160, 13, INK);
    p.rect(1, 1, 158, 11, face);
    p.rect(2, 12, 156, 1, trim);
    p.label(5, 3, "FIELD PARTNER", PAPER);
    p.label(127, 3, index, trim);
    p.rect(92, 82, 64, 14, INK);
    p.rect(93, 83, 62, 12, trim);
    p.rect(94, 84, 60, 10, face);
    let width = kind.len() * 6 - 1;
    p.label(94 + (60 - width) / 2, 86, kind, PAPER);
    p.pixels
}
#[derive(Default)]
pub(super) struct Windows {
    pub(super) active: bool,
    dialogue: Option<Handle<Image>>,
    speakers: std::collections::HashMap<String, Handle<Image>>,
    #[cfg(feature = "voxel-view")]
    pub(super) portrait_plate: Option<(
        String,
        super::northstar_cast::Illustration,
        Sprite,
        Transform,
    )>,
    pub(super) visitor: Option<(
        String,
        super::northstar_cast::Illustration,
        Sprite,
        Transform,
    )>,
    pub(super) trainer_talk: [Option<(
        String,
        super::northstar_cast::Illustration,
        Sprite,
        Transform,
    )>; 2],
    scenes: std::collections::HashMap<Scene, Handle<Image>>,
    advance: Option<Handle<Image>>,
    menu: Option<WindowFrameArt>,
}

impl Windows {
    pub(super) fn advance(&mut self, images: &mut Assets<Image>) -> SpriteFrame {
        let handle = match &self.advance {
            Some(handle) if images.contains(handle) => handle.clone(),
            _ => {
                let mut arrow = Panel::new(8, 8);
                for i in 0..4 {
                    arrow.rect(i, i + 2, 8 - 2 * i, 3, INK);
                }
                for i in 0..3 {
                    arrow.rect(i + 1, i + 3, 6 - 2 * i, 1, GOLD);
                }
                arrow.rect(2, 3, 4, 1, PAPER);
                arrow.texture(images, &mut self.advance)
            }
        };
        SpriteFrame {
            handle,
            size: Vec2::splat(TILE_SIZE),
        }
    }

    pub(super) fn dialogue(&mut self, images: &mut Assets<Image>, z: f32) -> (Sprite, Transform) {
        let image = match &self.dialogue {
            Some(handle) if images.contains(handle) => handle.clone(),
            _ => field_paper().texture(images, &mut self.dialogue),
        };
        let (x, y) = field_window_center(0., 12., 20., 6.);
        let mut sprite = Sprite::from_image(image);
        sprite.custom_size = Some(Vec2::new(20., 6.) * TILE_SIZE);
        (sprite, Transform::from_xyz(x, y, z))
    }

    pub(super) fn speaker(
        &mut self,
        name: &str,
        images: &mut Assets<Image>,
    ) -> (Sprite, Transform) {
        // Fit every name tab within the 160px LCD without reducing the
        // native 5x7 pixel lettering or intruding on the text rows.
        let name: String = name.chars().take(20).collect();
        let name = name.as_str();
        let text_width = name.chars().count().saturating_mul(6).saturating_sub(1);
        let width = (text_width + 12).max(62);
        let handle = self.speakers.entry(name.to_owned()).or_insert_with(|| {
            let (trim, face) = match name {
                "MOM" | "JOSIE" | "NURSE" => ([255, 164, 137], [81, 42, 63]),
                "REED" | "CASEY" | "WARDEN" => (GOLD, [70, 47, 55]),
                "FERN" | "FLINT" | "VEIL" | "HALDEN" => ([204, 183, 255], [53, 43, 85]),
                "TAMARACK" | "AIDE" | "GUIDE" => (MINT, [17, 65, 67]),
                _ => (FOAM, NIGHT),
            };
            let mut tab = Panel::new(width, 14);
            tab.rect(0, 0, width, 14, INK);
            tab.rect(1, 1, width - 2, 12, trim);
            tab.rect(2, 2, width - 4, 10, face);
            tab.label((width - text_width) / 2, 3, name, PAPER);
            tab.texture(images, &mut None)
        });
        let tiles = width as f32 / 8.0;
        let (x, y) = field_window_center(0.5, 10.25, tiles, 1.75);
        let mut sprite = Sprite::from_image(handle.clone());
        sprite.custom_size = Some(Vec2::new(tiles, 1.75) * TILE_SIZE);
        (sprite, Transform::from_xyz(x, y, 3.95))
    }

    pub(super) fn scene(
        &mut self,
        scene: Scene,
        images: &mut Assets<Image>,
    ) -> (Sprite, Transform) {
        let image = self.scenes.entry(scene).or_insert_with(|| {
            let pixels = match scene {
                Scene::Mother(skin) => super::keepsakes_illustrations::mother(skin),
                #[cfg(feature = "voxel-view")]
                Scene::Kitchen => super::keepsakes_illustrations::kitchen(),
                Scene::Station => super::keepsakes_illustrations::station(),
                Scene::Partner(starter) => partner_station(starter),
            };
            Panel { width: 160, pixels }.texture(images, &mut None)
        });
        let (x, y) = field_window_center(0., 0., 20., 12.);
        let mut sprite = Sprite::from_image(image.clone());
        sprite.custom_size = Some(Vec2::new(20., 12.) * TILE_SIZE);
        (sprite, Transform::from_xyz(x, y, 3.8))
    }

    pub(super) fn menu(&mut self, images: &mut Assets<Image>) -> &WindowFrameArt {
        self.menu.get_or_insert_with(|| {
            let mut tile = |panel: Panel| SpriteFrame {
                handle: panel.texture(images, &mut None),
                size: Vec2::splat(TILE_SIZE),
            };
            let jewel = tile(corner());
            WindowFrameArt {
                top_left: jewel.clone(),
                top_right: jewel.clone(),
                bottom_left: jewel.clone(),
                bottom_right: jewel,
                top_edge: tile(rail(false)),
                side_edge: tile(rail(true)),
            }
        })
    }
}

fn corner() -> Panel {
    let mut p = Panel::new(8, 8);
    p.rect(0, 0, 8, 8, INK);
    p.rect(1, 1, 6, 6, PINE);
    p.rect(2, 2, 4, 4, NIGHT);
    p.rect(3, 1, 2, 6, GOLD);
    p.rect(1, 3, 6, 2, GOLD);
    p.rect(3, 3, 2, 2, PAPER);
    p
}

fn rail(vertical: bool) -> Panel {
    let mut p = Panel::new(8, 8);
    for (i, color) in [NIGHT, INK, PINE, MINT, FOAM, PINE, INK, NIGHT]
        .into_iter()
        .enumerate()
    {
        if vertical {
            p.rect(i, 0, 1, 8, color);
        } else {
            p.rect(0, i, 8, 1, color);
        }
    }
    p
}

pub(super) fn star(panel: &mut Panel, x: usize, y: usize, rim: Ink) {
    for (row, half) in [0, 0, 1, 3, 1, 0, 0].into_iter().enumerate() {
        panel.rect(x - half, y + row - 3, 2 * half + 1, 1, rim);
    }
    panel.rect(x, y, 1, 1, PAPER);
}

// A band of northern lights between the two banks of the lake. Keep the
// horizon below the tips of the pines even in a single tile of headroom.
fn sky(panel: &mut Panel) {
    for x in 6usize..154 {
        let shore = x.min(159 - x);
        let height = [2, 3, 3, 4, 5, 5, 4, 4, 3, 2, 2, 1][shore / 4 % 12];
        let top = 7 - height;
        panel.rect(x, top, 1, height, [27, 69, 96]);
        panel.rect(x, top + 1, 1, height - 1, PINE);
        panel.rect(x, 6, 1, 1, [52, 169, 152]);
        if x % 4 == 1 {
            panel.rect(x, top, 1, 1, [70, 173, 171]);
        }
    }
    for (x, height) in [
        (9, 4),
        (14, 6),
        (18, 4),
        (23, 5),
        (28, 3),
        (34, 2),
        (124, 3),
        (130, 4),
        (136, 3),
        (140, 6),
        (146, 4),
        (150, 5),
    ] {
        for row in 0usize..height {
            let half = row.div_ceil(2);
            panel.rect(x - half, 8 - height + row, half * 2 + 1, 1, INK);
        }
    }
    for x in [10, 21, 37, 48, 56, 103, 115, 121, 136, 144] {
        panel.rect(x, 1 + x % 3, 1, 1, FOAM);
    }
    for x in [58, 85] {
        panel.rect(x, 3, 17, 1, MINT);
    }
    panel.rect(60, 2, 2, 3, FOAM);
    panel.rect(98, 2, 2, 3, FOAM);
    star(panel, 80, 3, GOLD);
}

/// Paint the common inlaid rim, leaving the upper band free for the scene
/// or the current opponent. The advance glyph sits on top of the lower rim.
pub(super) fn paper(right: usize, top: usize) -> Panel {
    let mut p = Panel::new(160, 48);
    for y in 0usize..48 {
        let inset = [4, 2, 1, 1].get(y.min(47 - y)).copied().unwrap_or(0);
        p.rect(inset, y, 160 - 2 * inset, 1, INK);
        if (1..47).contains(&y) {
            p.rect(inset + 1, y, 158 - 2 * inset, 1, NIGHT);
        }
    }
    p.rect(5, top, right - 6, 44 - top, BRASS);
    p.rect(6, top, right - 8, 43 - top, PAPER);
    p.rect(5, top + 1, right - 6, 41 - top, PAPER);
    p.rect(7, top - 1, right - 10, 1, GOLD);
    for x in [2, right + 1] {
        p.rect(x, 10, 1, 29, PINE);
        p.rect(x, 14, 1, 21, MINT);
        for y in [10, 39] {
            p.rect(x - 1, y, 3, 1, GOLD);
            p.rect(x, y - 1, 1, 3, GOLD);
            p.rect(x, y, 1, 1, PAPER);
        }
    }
    let center = right / 2 + 2;
    for x in [9, center + 9] {
        p.rect(x, 45, center - 18, 1, PINE);
    }
    p.rect(center - 5, 45, 11, 1, MINT);
    p.rect(center - 1, 44, 3, 3, GOLD);
    p.rect(center, 45, 1, 1, PAPER);
    p
}

fn field_paper() -> Panel {
    let mut p = paper(156, 9);
    sky(&mut p);
    p
}

#[cfg(test)]
mod tests {
    use super::{INK, PAPER, Windows, field_paper};
    use bevy::prelude::Assets;

    #[test]
    fn both_lines_have_opaque_paper_and_the_rim_survives_arrow_blinks() {
        let panel = field_paper();
        for y in 16..48 {
            for x in (if y < 40 { 8 } else { 144 })..152 {
                let start = (y * 160 + x) * 4;
                let px = &panel.pixels[start..start + 4];
                assert_eq!(px[3], 255);
                if y < 40 {
                    assert_eq!(px[..3], PAPER);
                } else if y == 47 {
                    assert_eq!(px[..3], INK);
                }
            }
        }
    }

    #[test]
    fn page_turns_reuse_one_image() {
        let mut images = Assets::default();
        let mut windows = Windows::default();
        let (a, _) = windows.dialogue(&mut images, 4.);
        let (b, _) = windows.dialogue(&mut images, 4.);
        assert_eq!(a.image, b.image);
        assert_eq!(images.len(), 1);
        let arrow = windows.advance(&mut images);
        assert_eq!(windows.advance(&mut images).handle, arrow.handle);
        assert_eq!(images.len(), 2);
    }
}
