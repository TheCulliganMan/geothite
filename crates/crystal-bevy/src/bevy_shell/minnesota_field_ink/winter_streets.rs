//! Packed snow on the real pedestrian surface. Retain the material's native
//! open seams, kerbs, planks and inlays rather than painting a white rectangle.
use super::landscape::Light;
use super::scenery::Field;
use super::{BattleTransitionTile, Palette, ResolvedRenderSource};

#[derive(Clone, Copy)]
pub(super) enum Material {
    Stone,
    Timber,
    Lawn,
    Tree,
}

const STREET: Palette = [
    [241, 247, 252],
    [210, 224, 236],
    [168, 189, 211],
    [101, 124, 154],
];
const DECK: Palette = [
    [234, 242, 248],
    [196, 206, 214],
    [148, 166, 180],
    [92, 112, 136],
];
const LAWN: Palette = [
    [239, 249, 255],
    [224, 239, 248],
    [184, 215, 234],
    [82, 122, 148],
];
const TREE: Palette = [
    [230, 245, 250],
    [188, 223, 235],
    [78, 137, 145],
    [35, 72, 94],
];

/// Palette transformation after any native or source-space pavement artist.
/// Night uses the same local illumination as the surrounding landscape.
pub(super) fn coat(tile: &mut BattleTransitionTile, light: Light, material: Material) {
    let (target, weight) = match material {
        Material::Stone => (STREET, 13),
        Material::Timber => (DECK, 10),
        Material::Lawn => (LAWN, 16),
        Material::Tree => (TREE, 16),
    };
    let target = light.illuminate(target);
    for (color, snow) in tile.palette.iter_mut().zip(target) {
        for (channel, ice) in color.iter_mut().zip(snow) {
            *channel =
                ((u16::from(*channel) * (16 - weight) + u16::from(ice) * weight + 8) / 16) as u8;
        }
    }
}

/// Generic native roads may use neutral/brown material palettes outside the
/// special street drawers. Classify a repeated tile by the actual installed
/// block and walking cells; never repaint a facade, flower, sign, moving
/// water, rail, ice or a bridge rail's occlusion pixels.
pub(super) struct Native<'a> {
    field: Field<'a>,
    layout: &'a [u8],
    light: Light,
}

impl<'a> Native<'a> {
    pub(super) fn new(source: &ResolvedRenderSource<'a>, layout: &'a [u8]) -> Option<Self> {
        Some(Self {
            field: Field {
                map: source.map,
                tileset: source.tileset,
            },
            layout,
            light: Light::for_time(&source.art_key.time_of_day)?,
        })
    }

    pub(super) fn draw(
        &self,
        [u, v]: [i32; 2],
        block: u16,
        glyph: u8,
        tile: &mut BattleTransitionTile,
    ) -> bool {
        let (x, y) = (u.div_euclid(2), v.div_euclid(2));
        if self.field.cell(x, y) != Some("FLOOR") || tile.priority_from_row.is_some() {
            return false;
        }
        let Some(row) = self.field.tileset.collision.get(&format!("{block:02x}")) else {
            return false;
        };
        // Permit mixed native ground/sign tiles only when the same repeated
        // base path is actually in the floor quadrant. Timber bridge spans
        // have explicit collision and never meet this predicate.
        let Some(art) = self
            .layout
            .get(usize::from(block) * 16..usize::from(block) * 16 + 16)
        else {
            return false;
        };
        let occurrences = art.iter().filter(|&&g| g == glyph).count();
        let Some(&pal) = self.field.tileset.palette_map.get(usize::from(glyph)) else {
            return false;
        };
        let floor_count = row.iter().filter(|r| r.as_str() == "FLOOR").count();
        if !matches!(pal & 7, 0 | 1 | 5) || occurrences < 4 || floor_count < 2 {
            return false;
        }
        // Single, isolated landscape ornament tiles are neither roads nor
        // sidewalk. A repeated material must continue across another
        // walking square unless it is an original native sand glyph.
        if glyph != 6
            && ![(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)]
                .into_iter()
                .any(|(a, b)| self.field.cell(a, b) == Some("FLOOR"))
        {
            return false;
        }
        coat(
            tile,
            self.light,
            if pal & 7 == 5 && tile.indices.iter().filter(|&&v| v == 3).count() >= 16 {
                Material::Timber
            } else {
                Material::Stone
            },
        );
        true
    }
}
