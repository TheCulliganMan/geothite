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

// The Fen has a source-authored, twelve-piece bank contour rather than
// a repeating all-rock block. Its original shoreline recipe is the
// authority; numeric Johto glyphs elsewhere may be roofs, cliff steps or
// nonseasonal props. Keep every original shape and permission intact.
const FEN_SHORE: &str = include_str!(
    "../../../../../planning/minnesota/revisions/fen-waterline-v01/fen-shore.txt"
);
const FEN_GRANITE: Palette = [
    [232, 246, 252], // accumulated powder along the exposed upper face
    [194, 204, 210],
    [120, 140, 158],
    [64, 83, 109],
];
fn fen_shore_glyph(x: i32, y: i32) -> Option<u8> {
    let row = FEN_SHORE.lines().nth(usize::try_from(y).ok()?)?;
    let mark = *row.as_bytes().get(usize::try_from(x).ok()?)?;
    Some(match mark {
        b'n' => 0x4c,
        b'e' => 0x3b,
        b's' => 0x2c,
        b'w' => 0x3d,
        b'7' => 0x5c,
        b'9' => 0x5d,
        b'1' => 0x74,
        b'3' => 0x75,
        b'A' => 0x4d,
        b'B' => 0x4b,
        b'C' => 0x76,
        b'D' => 0x77,
        _ => return None, // water, tall grass, trees, roofs and dry paths
    })
}

// Seven mixed 2603 valley shore recipes. BUOY marks a solid bank in
// this exact route, not an ice field or navigation marker. Glyph 0x14
// remains the original animated river surface even inside these blocks.
fn route3_bank_recipe(block: u16) -> Option<[u8;16]> {
    Some(match block {
        0x89 => [0x3d,0x14,0x14,0x14, 0x3d,0x14,0x14,0x14, 0x3d,0x14,0x14,0x14, 0x3d,0x14,0x14,0x14],
        0x8a => [0x14,0x14,0x14,0x3b, 0x14,0x14,0x14,0x3b, 0x14,0x14,0x14,0x3b, 0x14,0x14,0x14,0x3b],
        0x8b => [0x4c,0x4c,0x4c,0x4c, 0x14,0x14,0x14,0x14, 0x14,0x14,0x14,0x14, 0x14,0x14,0x14,0x14],
        0x8c => [0x5c,0x4c,0x4c,0x4c, 0x3d,0x14,0x14,0x14, 0x3d,0x14,0x14,0x14, 0x3d,0x14,0x14,0x14],
        0x8d => [0x4c,0x4c,0x4c,0x5d, 0x14,0x14,0x14,0x3b, 0x14,0x14,0x14,0x3b, 0x14,0x14,0x14,0x3b],
        0x8e => [0x14,0x14,0x14,0x14, 0x14,0x14,0x14,0x14, 0x14,0x14,0x14,0x14, 0x4c,0x4c,0x4c,0x4c],
        0x8f => [0x3d,0x14,0x14,0x14, 0x3d,0x14,0x14,0x14, 0x3d,0x14,0x14,0x14, 0x4c,0x4c,0x4c,0x4c],
        _=>return None,
    })
}

fn route3_bank_palette(glyph:u8,u:i32,v:i32)->Palette {
    // Broad runs share the same frost depth; the lower wet rock sides
    // remain exposed slate while the bank's top receives soft snow caps.
    let drift=(u.div_euclid(7)*3+v.div_euclid(8)*5).rem_euclid(4);
    if matches!(glyph,0x4c|0x5c|0x5d) && drift!=2 {
        [[233,245,249],[184,205,215],[125,148,164],[64,84,102]]
    } else if matches!(glyph,0x3b|0x3d) {
        [[215,229,235],[168,190,202],[113,137,153],[59,80,99]]
    } else {
        [[223,237,244],[178,196,207],[122,145,160],[64,84,102]]
    }
}

// Map-space glyph receipt of the actual 2603 native strandline atlas,
// after its authored `strandlines.json` relief has been materialized. Only
// upper/lower rock edges and the original fossil relief are selected; the
// already snowy 0x3c gravel faces, swale, grass and cavern are not repainted.
const FORMER_SHORE: &str = include_str!(
    "../../../../../planning/minnesota/discoveries/former-shores-v01/winter-strandlines.txt"
);
fn former_shore_glyph(u: i32, v: i32) -> Option<u8> {
    let row = FORMER_SHORE.lines().nth(usize::try_from(v).ok()?)?;
    Some(match *row.as_bytes().get(usize::try_from(u).ok()?)? {
        b'[' => 0x2b, b':' => 0x2c, b']' => 0x2d,
        b'>' => 0x3d, b'(' => 0x4b, b'=' => 0x4c, b')' => 0x4d,
        g @ b'a'..=b'm' => 0xc0 + (g - b'a'),
        _ => return None,
    })
}
fn former_shore_palette(glyph: u8) -> Palette {
    match glyph {
        // The shell relief remains cream/ivory against a weathered slate
        // seam: its original shape and high contrast still lead the survey.
        0xc1..=0xc4 | 0xc9..=0xcc =>
            [[250,238,210],[187,192,190],[135,149,155],[73,91,107]],
        0x2b..=0x2d => [[233,246,250],[205,222,230],[137,157,170],[82,104,125]],
        _ => [[217,231,236],[173,188,198],[119,142,159],[73,91,108]],
    }
}

const STREET: Palette = [
    [214, 229, 240],
    [185, 207, 224],
    [148, 177, 202],
    [93, 123, 151],
];
const DECK: Palette = [
    [239, 245, 248],
    [205, 218, 226],
    [158, 172, 184],
    [92, 108, 130],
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
        // Authenticate both the source drawing and live installed block.
        // The earlier mixed granite rule skipped every Fen bank block
        // because this shoreline mixes rock, water and meadow. It left
        // thousands of amber pixels surrounding the frozen blue lakes.
        if self.field.map.map_name == "MnLayeredFen"
            && self.field.tileset.tileset_id == "johto"
            && (self.field.map.attributes.width,self.field.map.attributes.height)==(20,13)
            && fen_shore_glyph(u,v)==Some(glyph)
            && self.field.block(x,y)==Some(block)
            && self.layout.get(usize::from(block)*16
                + (v.rem_euclid(4)*4+u.rem_euclid(4)) as usize)==Some(&glyph)
            && matches!(self.field.cell(x,y),Some("WALL" | "UP_WALL" | "FLOOR" | "TALL_GRASS" | "LEDGE_HOP_DOWN"))
        {
            // Palette only: original 2bpp contour, ice-hole eligibility,
            // Surf/Waterfall and all collision/encounters are unchanged.
            tile.palette = self.light.illuminate(FEN_GRANITE);
            return true;
        }
        // Only the exact Route 3 valley's solid stone bank. The normal
        // in-game shore artist deliberately skips BUOY so the river's
        // outline and waterway remain authentic; tint only its stone ink.
        if self.field.map.map_name=="MnR03C00R00"
            && self.field.tileset.tileset_id=="mn_outdoor_headwaters_stairs"
            && (self.field.map.attributes.width,self.field.map.attributes.height)==(24,24)
            && self.field.block(x,y)==Some(block)
            && self.field.cell(x,y)==Some("BUOY")
            && matches!(glyph,0x3b|0x3d|0x4c|0x5c|0x5d)
            && self.field.tileset.palette_map.get(usize::from(glyph)).is_some_and(|p|p&7==5)
            && route3_bank_recipe(block).is_some_and(|recipe|
                self.layout.get(usize::from(block)*16..usize::from(block)*16+16)==Some(recipe.as_slice())
                    && recipe[(v.rem_euclid(4)*4+u.rem_euclid(4)) as usize]==glyph)
        {
            tile.palette=self.light.illuminate(route3_bank_palette(glyph,u,v));
            return true;
        }
        // Former Shores mixes original stone cap/foot glyphs and authored
        // shell-bearing relief with its already snowy gravel and swale.
        // Authenticate each map-space tile and the installed native recipe.
        if self.field.map.map_name == "MnFormerShores"
            && self.field.tileset.tileset_id == "mn_prairie_headwaters"
            && (self.field.map.attributes.width, self.field.map.attributes.height) == (18, 14)
            && former_shore_glyph(u, v) == Some(glyph)
            && self.field.block(x, y) == Some(block)
            && self.layout.get(usize::from(block)*16
                + (v.rem_euclid(4)*4 + u.rem_euclid(4)) as usize) == Some(&glyph)
            && self.field.tileset.palette_map.get(usize::from(glyph)).is_some_and(|p| p & 7 == 5)
            && matches!(self.field.cell(x, y), Some("FLOOR" | "WALL" | "UP_WALL" | "TALL_GRASS"))
        {
            tile.palette = self.light.illuminate(former_shore_palette(glyph));
            return true;
        }
        // Exact native raised-granite recipe, shared by the Minnesota Johto
        // outdoor banks. The top cap collects powder and the vertical face
        // retains a muted, exposed granite grain. Do not classify by brown
        // palette alone: that would also repaint doors, houses and docks.
        let granite = [0x2b, 0x2c, 0x2c, 0x2d, 0x3b, 0x3c, 0x3c, 0x3d,
            0x3b, 0x3c, 0x3c, 0x3d, 0x4b, 0x4c, 0x4c, 0x4d];
        let rock = |g| matches!(g, 0x2b..=0x2d | 0x3b..=0x3d | 0x4b..=0x4d);
        let cell = self.field.cell(x, y);
        if self.layout.get(0xa0..0xb0).is_some_and(|base| base == granite)
            && self.layout.get(usize::from(block) * 16..usize::from(block) * 16 + 16)
                .is_some_and(|art| art.iter().all(|&g| rock(g)))
            && rock(glyph)
            && matches!(cell, Some("WALL" | "UP_WALL" | "FLOOR" | "LEDGE_HOP_DOWN"))
        {
            let cap = if matches!(glyph, 0x2b..=0x2d) || cell == Some("FLOOR") && glyph == 0x3c {
                [[232, 246, 252], [205, 222, 230], [137, 157, 170], [82, 104, 125]]
            } else {
                [[197, 205, 204], [166, 168, 165], [126, 133, 137], [73, 91, 108]]
            };
            tile.palette = self.light.illuminate(cap);
            return true;
        }
        // The native downward ledge has lawn above and a one-glyph rock
        // lip below. Match the complete mixed recipe, not the glyph number
        // on its own; Mankato's long west terrace uses precisely this lip.
        let hop_lip = [0x05,0x05,0x05,0x05,0x05,0x05,0x05,0x05,
            0x05,0x05,0x05,0x05,0x4c,0x4c,0x4c,0x4c];
        if glyph == 0x4c && cell == Some("WALL")
            && self.layout.get(0xa0..0xb0).is_some_and(|base| base == granite)
            && self.layout.get(usize::from(block) * 16..usize::from(block) * 16 + 16)
                .is_some_and(|art| art == hop_lip)
            && self.field.tileset.collision.get(&format!("{block:02x}"))
                .is_some_and(|cells| cells.iter().map(String::as_str)
                    .eq(["HOP_DOWN","HOP_DOWN","WALL","WALL"]))
        {
            tile.palette = self.light.illuminate([
                [205, 215, 213], [166, 178, 185], [123, 138, 150], [76, 101, 122],
            ]);
            return true;
        }
        // Imported public pier glyphs are shared with normal flooring bank
        // slots. Require a full water-backed timber metatile recipe before
        // changing those slots, so a shore sign/door is never tinted.
        let bank = self.field.tileset.tileset_id.as_str();
        let timber = |g: u8| match bank {
            "mn_outdoor_johto_stairs" | "mn_outdoor_headwaters_stairs"
                | "mn_duluth_expanded" => matches!(g, 0xc0..=0xc7 | 0xce | 0xcf),
            "mn_boundary_safari" => matches!(g, 0xc8..=0xcf | 0xd0 | 0xd1),
            "mn_winter_bemidji" => matches!(g, 0xb0..=0xb9),
            "mn_detroit_lakes_glacier_rail" => matches!(g, 0xd0..=0xd9),
            "mn_headwaters_thaw" => matches!(g, 0xd0..=0xd7 | 0xde | 0xdf),
            "mn_prairie_headwaters" => matches!(g, 0xd3..=0xdc),
            "mn_winter_tamarack" => matches!(g, 0xd8..=0xdf | 0xf0 | 0xf1),
            "mn_headwaters" => matches!(g, 0x9d..=0x9f | 0xc3),
            _ => false,
        };
        if timber(glyph)
            && cell == Some("FLOOR")
            && self.field.tileset.palette_map.get(usize::from(glyph)).is_some_and(|p| p & 7 == 5)
            && self.layout.get(usize::from(block) * 16..usize::from(block) * 16 + 16)
                .is_some_and(|art| art.iter().any(|&g| g == 0x14)
                    && art.iter().all(|&g| g == 0x14 || timber(g)))
        {
            tile.palette = self.light.illuminate([
                [241, 249, 252], [209, 224, 230], [161, 172, 179], [94, 108, 126],
            ]);
            return true;
        }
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

#[cfg(test)]
mod former_shores_tests {
    use super::*;
    #[test]
    fn former_shores_receipt_excludes_meadow_gravel_and_swale() {
        assert_eq!(FORMER_SHORE.lines().count(),56);
        assert!(FORMER_SHORE.lines().all(|row| row.len()==72));
        let glyphs: Vec<_> = (0..56).flat_map(|v|(0..72).filter_map(move |u|former_shore_glyph(u,v))).collect();
        assert_eq!(glyphs.len(),208);
        assert!(glyphs.iter().all(|g|matches!(g,0x2b..=0x2d|0x3d|0x4b..=0x4d|0xc0..=0xcc)));
        let shell=former_shore_palette(0xc1);
        assert!(shell[0][0]>shell[0][2] && shell[0][0]-shell[3][0]>150);
        assert_ne!(shell,former_shore_palette(0x2c));
    }
}
