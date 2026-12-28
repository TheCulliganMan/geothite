//! Source-space terrain for the classic viewport. Each 8px drawing is
//! classified once per sheet. Its neighbours come from the live map blocks.

mod portage;

use std::borrow::Cow;

use super::super::tileset_collision_tokens;
use super::{
    BattleTransitionTile, Palette, ResolvedRenderSource, crossing, grove, prairie,
    seasonal_palette, winter,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Surface {
    Native,
    Orchard,
    Maple,
    Spruce,
    Fir,
    Stubble,
    Wildflower,
    Wheat,
    Soil,
    Road,
    Snow,
    Ice,
    Rush,
    Trail,
    Rock,
    Gravel,
    Lake,
    Brick,
    Wood,
    Berry,
    Snowshoe,
}

#[derive(Clone, Copy)]
enum Stand {
    Tree,
    Headbutt,
    Detail(winter::Detail),
}

impl Surface {
    pub(super) fn tree(self) -> bool {
        matches!(self, Self::Orchard | Self::Maple | Self::Spruce | Self::Fir)
    }
}

#[derive(Clone, Copy)]
pub(super) enum Light {
    Morning,
    Day,
    Night,
}

impl Light {
    pub(super) fn for_time(time: &str) -> Option<Self> {
        match time {
            "morn" | "morning" => Some(Self::Morning),
            "day" => Some(Self::Day),
            "nite" | "night" => Some(Self::Night),
            _ => None,
        }
    }

    pub(super) fn illuminate(self, palette: Palette) -> Palette {
        match self {
            Self::Day => palette,
            Self::Morning => palette.map(|[r, g, b]| [r.saturating_add(8), g - g / 24, b - b / 8]),
            Self::Night => palette.map(|[r, g, b]| {
                let [r, g, b] = [r, g, b].map(u16::from);
                [
                    (r * 9 / 20 + 6) as u8,
                    (g * 9 / 20 + 10) as u8,
                    ((b * 12 + r * 3) / 20 + 29) as u8,
                ]
            }),
        }
    }
}

// All cells must still match the authored parked-tractor parcel, not simply
// one reused orchard donor. Coordinates here are 16px movement squares.
fn farm_machine_plot(blocks: &[u16], width: usize, x: i32, y: i32) -> bool {
    let plots: [(i32,i32,i32,&[u16]);2] = [
        (27,11,3,&[0x95,0x86,0x93,0x96,0x98,0x95,0x93,0x96,0x93]),
        (6,0,4,&[0x95,0x98,0x95,0x95,0x98,0x95,0x94,0x93]),
    ];
    plots.into_iter().any(|(bx,by,w,recipe)| {
        let h = recipe.len() as i32 / w;
        if !(2*bx..2*(bx+w)).contains(&x) || !(2*by..2*(by+h)).contains(&y) { return false; }
        recipe.iter().enumerate().all(|(i,&b)| {
            let px=bx as usize+i%w as usize; let py=by as usize+i/w as usize;
            px<width && blocks.get(py*width+px)==Some(&b)
        })
    })
}

pub(super) struct Landscape<'a> {
    light: Light,
    portage: Option<seasonal_palette::Portage>,
    farm: bool,
    snow: bool,
    icefield: bool,
    width: usize,
    blocks: &'a [u16],
    layout: &'a [u8],
    pub(super) surfaces: Vec<Surface>,
    stands: Vec<[Option<Stand>; 4]>,
}

impl<'a> Landscape<'a> {
    pub(super) fn new(
        source: &ResolvedRenderSource<'a>,
        tiles: &[BattleTransitionTile],
        layout: &'a [u8],
        snow: bool,
    ) -> Option<Self> {
        let bank = source.tileset.tileset_id.as_str();
        let farm = bank == "mn_prairie_kanto" && source.map.map_name == "MnR02C00R00";
        if !farm && !seasonal_palette::is_winter(bank) {
            return None;
        }
        let time = source.art_key.time_of_day.as_str();
        let light = Light::for_time(time)?;
        let mut surfaces: Vec<Surface> = if farm {
            tiles
                .iter()
                .enumerate()
                .map(|(i, tile)| prairie::surface(i, tile))
                .collect()
        } else {
            winter::surfaces(bank, time, tiles)
        };
        // The original forest and its packed snow copies can be adjacent
        // on the same descent. Both use the staggered full-forest footprint.
        if bank.ends_with("_thaw")
            && let Some(trees) = layout.get(80..96)
            && trees.starts_with(&[0x1e, 0x1f, 0x1e, 0x1f])
            && trees.ends_with(&[0x3e, 0x3f])
        {
            for &glyph in trees {
                let i = usize::from(glyph);
                if tiles
                    .get(i)
                    .is_some_and(|t| matches!(t.palette, super::GREEN | super::NIGHT_GREEN))
                {
                    surfaces[i] = Surface::Spruce;
                }
            }
        }
        let stands = layout
            .as_chunks::<16>()
            .0
            .iter()
            .enumerate()
            .map(|(block, glyphs)| {
                let roles = tileset_collision_tokens(source.tileset, block as u16);
                std::array::from_fn(|q| {
                    let i = q / 2 * 8 + q % 2 * 2;
                    let square = [0, 1, 4, 5].map(|offset| {
                        surfaces
                            .get(usize::from(glyphs[i + offset]))
                            .copied()
                            .unwrap_or(Surface::Native)
                    });
                    let role = roles?.get(q)?.as_str();
                    if square.into_iter().all(Surface::tree) {
                        match role {
                            "WALL" => Some(Stand::Tree),
                            "HEADBUTT_TREE" => Some(Stand::Headbutt),
                            _ => None,
                        }
                    } else if role == "WALL" {
                        winter::detail(square).map(Stand::Detail)
                    } else {
                        None
                    }
                })
            })
            .collect();
        Some(Self {
            stands,
            light,
            portage: if snow {
                None
            } else {
                seasonal_palette::Portage::for_map(&source.map.map_name, bank)
            },
            farm,
            snow,
            icefield: source.map.map_name == "MnRainyRiverIcefields"
                && bank == "mn_winter_outdoor"
                && tileset_collision_tokens(source.tileset, 0x3e)
                    .is_some_and(|cells| cells.iter().all(|cell| cell == "ICE")),
            width: usize::from(source.map.attributes.width),
            blocks: &source.map.blocks,
            layout,
            surfaces,
        })
    }

    fn at(&self, block: u16, x: i32, y: i32) -> Surface {
        if self.icefield && block == 0x3e {
            return Surface::Ice;
        }
        let offset = y.rem_euclid(4) * 4 + x.rem_euclid(4);
        self.layout
            .get(usize::from(block) * 16 + offset as usize)
            .and_then(|&i| self.surfaces.get(usize::from(i)))
            .copied()
            .unwrap_or(Surface::Native)
    }

    fn neighbour(&self, x: i32, y: i32) -> Surface {
        if x < 0 || y < 0 || x as usize / 4 >= self.width {
            return Surface::Native;
        }
        self.blocks
            .get(y as usize / 4 * self.width + x as usize / 4)
            .map_or(Surface::Native, |&block| self.at(block, x, y))
    }

    pub(super) fn meadow(&self) -> Option<Palette> {
        self.farm.then(|| self.light.illuminate(prairie::MEADOW))
    }

    // Roof corners sample the static sheet rather than a positioned tile.
    // Continue the lowland clearing through those gaps behind the cabin.
    pub(super) fn cabin_ground(&self, tiles: &mut Cow<'_, [BattleTransitionTile]>) {
        if !matches!(self.portage, Some(seasonal_palette::Portage::Lowlands)) {
            return;
        }
        for (tile, &surface) in tiles.to_mut().iter_mut().zip(&self.surfaces) {
            if matches!(surface, Surface::Snow | Surface::Trail) {
                let edges = Edges::around(|_, _| surface);
                winter::draw(tile, surface, 0, 0, edges);
                portage::expose(tile, surface, None, 0, 0, 32);
                tile.palette = self.light.illuminate(tile.palette);
            }
        }
    }

    pub(super) fn draw(
        &self,
        [x, y]: [i32; 2],
        block: u16,
        glyph: u8,
        animated: bool,
        tile: &mut BattleTransitionTile,
    ) -> bool {
        let surface = self.surfaces[usize::from(glyph)];
        if self.icefield && block == 0x3e {
            let edges = Edges::around(|dx, dy| self.neighbour(x + dx, y + dy));
            winter::river_ice(tile, x, y, edges);
            tile.palette = self.light.illuminate(tile.palette);
            return true;
        }
        // Retain the exact phase and two-bit indices of water and flowers.
        if surface == Surface::Lake {
            tile.palette = self.light.illuminate(winter::WATER);
            return true;
        }
        if animated {
            return false;
        }
        if self.farm && crossing::draw(x, y, block, glyph, tile, self.snow) {
            tile.palette = self.light.illuminate(tile.palette);
            return true;
        }
        let q = (y & 2) + ((x & 2) >> 1);
        let stand = self
            .stands
            .get(usize::from(block))
            .and_then(|s| s[q as usize]);
        match stand {
            Some(Stand::Tree) => {
                grove::draw(tile, self.snow, self.farm, x, y, |col, row| {
                    // The entire authenticated tractor plot is scenery, not a tree.
                    // Crown anchors must not stagger or bleed into its replaced cells.
                    if self.farm && farm_machine_plot(self.blocks,self.width,col,row) { return false; }
                    if col == x.div_euclid(2) && row == y.div_euclid(2) {
                        return true;
                    }
                    if col < 0 || row < 0 || col as usize / 2 >= self.width {
                        return false;
                    }
                    self.blocks
                        .get(row as usize / 2 * self.width + col as usize / 2)
                        .and_then(|&id| self.stands.get(usize::from(id)))
                        .is_some_and(|cells| {
                            matches!(
                                cells[(row as usize % 2) * 2 + col as usize % 2],
                                Some(Stand::Tree)
                            )
                        })
                });
                if !self.snow && !self.farm {
                    tile.palette = super::seasons::PINES;
                }
            }
            Some(Stand::Headbutt) => {
                grove::headbutt(tile, x, y, self.snow);
                if !self.snow {
                    tile.palette = super::seasons::PINES;
                }
            }
            Some(Stand::Detail(detail)) => {
                winter::draw_detail(tile, detail, x, y);
                if !self.snow {
                    for c in &mut tile.palette {
                        if *c == winter::POWDER {
                            *c = super::seasons::PINES[0];
                        }
                    }
                }
            }
            None => {
                // Blend into the adjoining clear-weather sheet, never into
                // permanent snow. Fresh cover uses the regional terrain above.
                if let Some(route) = self.portage
                    && matches!(surface, Surface::Snow | Surface::Trail | Surface::Gravel | Surface::Rock | Surface::Rush)
                {
                    let weight = route.thaw(x, y);
                    if weight == 0 {
                        return false;
                    }
                    let original = tile.palette;
                    let edges = Edges::around(|dx, dy| self.neighbour(x + dx, y + dy));
                    winter::draw(tile, surface, x, y, edges);
                    portage::expose(tile, surface, None, x, y, 32);
                    tile.palette = portage::mix(original, self.light.illuminate(tile.palette), weight);
                    return true;
                }
                if surface.tree()
                    || (!self.farm && !self.snow && surface != Surface::Ice)
                    || matches!(
                        surface,
                        Surface::Native | Surface::Wood | Surface::Berry | Surface::Snowshoe
                    )
                {
                    return false;
                }
                let edges = Edges::around(|dx, dy| self.neighbour(x + dx, y + dy));
                if self.farm && self.snow {
                    let kind = match surface {
                        Surface::Road | Surface::Soil => Surface::Trail,
                        _ => Surface::Snow,
                    };
                    winter::draw(tile, kind, x, y, edges);
                } else if self.farm {
                    prairie::draw(tile, surface, x, y, edges);
                } else {
                    winter::draw(tile, surface, x, y, edges);
                }
            }
        }
        if let Some(route) = self.portage {
            portage::expose(tile, surface, stand, x, y, route.thaw(x, y));
        }
        tile.palette = self.light.illuminate(tile.palette);
        true
    }
}

#[derive(Clone, Copy)]
pub(super) struct Edges {
    pub(super) north: Surface,
    pub(super) west: Surface,
    pub(super) south: Surface,
    pub(super) east: Surface,
}

impl Edges {
    fn around(get: impl Fn(i32, i32) -> Surface) -> Self {
        Self {
            north: get(0, -1),
            west: get(-1, 0),
            south: get(0, 1),
            east: get(1, 0),
        }
    }

    /// Distance to the nearest edge with a given neighbour. All coordinates
    /// are local to this glyph, including on odd camera scroll phases.
    pub(super) fn distance(self, u: usize, v: usize, matches: impl Fn(Surface) -> bool) -> usize {
        let mut distance = 8;
        for (side, d) in [
            (self.north, v),
            (self.south, 7 - v),
            (self.west, u),
            (self.east, 7 - u),
        ] {
            if matches(side) {
                distance = distance.min(d);
            }
        }
        distance
    }
}

// Stable variation in source coordinates, including across map connections.
pub(super) fn variation(x: i32, y: i32) -> usize {
    let n = (x as u32).wrapping_mul(0x9e37_79b9) ^ (y as u32).wrapping_mul(0x85eb_ca6b);
    ((n ^ (n >> 16)).wrapping_mul(0x7feb_352d) >> 16) as usize
}

#[cfg(test)]
mod orchard_plot_tests {
    use super::farm_machine_plot;
    #[test]
    fn machinery_footprint_cannot_claim_neighboring_tree_anchors() {
        let mut blocks=vec![0x95;30*22];
        for (i,b) in [0x95,0x86,0x93,0x96,0x98,0x95,0x93,0x96,0x93].into_iter().enumerate(){blocks[(11+i/3)*30+27+i%3]=b;}
        for y in 22..28 {for x in 54..60 {assert!(farm_machine_plot(&blocks,30,x,y));}}
        assert!(!farm_machine_plot(&blocks,30,54,21));
        assert!(!farm_machine_plot(&blocks,30,53,22));
        blocks[11*30+28]=0x95;
        assert!(!farm_machine_plot(&blocks,30,54,22));
    }
}
