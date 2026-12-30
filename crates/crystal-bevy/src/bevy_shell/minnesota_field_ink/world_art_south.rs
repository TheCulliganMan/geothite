//! Southern Minnesota landscape artists. These are source-space paintings,
//! not new terrain: existing metatile recipes, event sites, priority rows and
//! collision stay authoritative. All textures are original 2bpp drawings.
mod limestone;
mod outcrop;
mod park;
mod red_river_winter;

use super::landscape::{self, Light};
use super::{BattleTransitionTile, Palette, ResolvedRenderSource, grove};
use crate::bevy_shell::{route_geology, tileset_collision_tokens};

type Color = [u8; 3];
pub(super) fn red_river_winter_palette(time: &str) -> Option<Palette> {
    Some(Light::for_time(time)?.illuminate(red_river_winter::WINTER_FIELD))
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Other,
    Lawn,
    Trail,
    Grass,
    Stubble,
    Soil,
    CliffTop,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Region {
    Driftless,
    Farm,
    Valley,
    Park,
    Bluffs,
    Pines,
    Lakes,
    Boreal,
    Shiner,
    RedRiver,
    Mille,
    Kettle,
}
impl Region {
    fn from_map(name: &str) -> Option<Self> {
        if name == "MnMilleLacs" {
            return Some(Self::Mille);
        }
        if name == "MnDevilsKettle" {
            return Some(Self::Kettle);
        }
        if name.starts_with("MnMississippiConfluence") {
            return Some(Self::Valley);
        }
        if name.starts_with("MnMississippiUpstreamWoods") {
            return Some(Self::Bluffs);
        }
        match name.get(..5)? {
            "MnR01" => Some(Self::Driftless),
            "MnR02" => Some(Self::Farm),
            "MnR03" => Some(Self::Valley),
            "MnR04" => Some(Self::Park),
            "MnR05" => Some(Self::Bluffs),
            "MnR06" => Some(Self::Pines),
            "MnR07" => Some(Self::Lakes),
            "MnR08" => Some(Self::Boreal),
            "MnR15" => Some(Self::Shiner),
            "MnR16" => Some(Self::RedRiver),
            "MnR18" => Some(Self::Mille),
            _ => None,
        }
    }
}
pub(super) struct Art<'a> {
    region: Region,
    name: &'a str,
    bank: &'a str,
    blocks: &'a [u16],
    layout: &'a [u8],
    width: i32,
    height: i32,
    light: Light,
    snow: bool,
    roles: Vec<[Role; 4]>,
    forests: Vec<bool>,
    terrace_panels: Vec<bool>,
    canopy_clearings: std::collections::BTreeSet<(i32,i32)>,
    chart: [i32; 2],
    joins: [bool; 4],
    base_lawn: Color,
    base_path: Color,
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Role {
    Floor,
    Grass,
    GroveFloor,
    Sapling,
    Understory,
    Wall,
    Water,
    Other,
}
fn role(token: &str) -> Role {
    match token {
        "FLOOR" => Role::Floor,
        "TALL_GRASS" => Role::Grass,
        "WALL" => Role::Wall,
        "WATER" | "WATER_21" | "ICE" | "ICE_23" | "ICE_2B" => Role::Water,
        _ => Role::Other,
    }
}
fn tint(a: Color, b: Color, w: u16) -> Color {
    std::array::from_fn(|i| ((u16::from(a[i]) * (16 - w) + u16::from(b[i]) * w + 8) / 16) as u8)
}
impl<'a> Art<'a> {
    pub(super) fn new(
        source: &ResolvedRenderSource<'a>,
        layout: &'a [u8],
        tiles: &[BattleTransitionTile],
        snow: bool,
    ) -> Option<Self> {
        let region = Region::from_map(&source.map.map_name)?;
        let bank = source.tileset.tileset_id.as_str();
        // Only the expressly reviewed map/asset combinations. A farmhouse,
        // cave or borrowed decorative sheet cannot accidentally inherit this.
        let supported = match region {
            Region::Driftless => bank == "mn_outdoor_johto_stairs",
            Region::Farm => bank == "mn_prairie_kanto",
            Region::Park => bank == "mn_river_park",
            Region::Shiner => bank == "mn_shiner_narrows",
            Region::RedRiver => bank == "mn_prairie_headwaters",
            Region::Mille => matches!(bank, "mn_r18_shore" | "mn_headwaters"),
            Region::Kettle => bank == "mn_north_shore",
            Region::Boreal => matches!(
                bank,
                "mn_winter_headwaters_stairs" | "mn_winter_headwaters" | "mn_headwaters_thaw"
            ),
            _ => {
                matches!(bank, "mn_outdoor_headwaters_stairs" | "mn_headwaters")
                    || bank == "johto" && source.map.map_name.starts_with("MnMississippi")
            }
        };
        if !supported
            || !matches!(
                source.map.attributes.environment.as_deref(),
                Some("ROUTE" | "FOREST")
            )
        {
            return None;
        }
        let light = Light::for_time(&source.art_key.time_of_day)?;
        let mut terrace_panels = Vec::with_capacity(layout.len() / 16);
        let roles = layout
            .chunks_exact(16)
            .enumerate()
            .map(|(i, panel)| {
                let block = i as u16;
                let cells = tileset_collision_tokens(source.tileset, block);
                let art = panel.try_into().expect("chunks_exact yields a complete metatile");
                terrace_panels.push(cells.is_some_and(|roles| {
                    terrace_panel(bank, block, art, roles)
                }));
                let grove = cells.is_some_and(|roles| {
                    route_geology::island_grove(bank, block, art, roles).is_some()
                });
                let plant = cells.and_then(|roles| understory(bank, block, art, roles));
                std::array::from_fn(|q| {
                    let Some(token) = cells.and_then(|s| s.get(q)) else {
                        return Role::Other;
                    };
                    match token.as_str() {
                        "WALL" if plant == Some(q) => Role::Understory,
                        "CUT_TREE" if grove => Role::Sapling,
                        "FLOOR" if grove => Role::GroveFloor,
                        _ => role(token),
                    }
                })
            })
            .collect::<Vec<_>>();
        let forests = layout
            .chunks_exact(16)
            .enumerate()
            .map(|(i, glyphs)| {
                roles[i].contains(&Role::Understory)
                    || roles[i] == [Role::Wall; 4] && forest_recipe(bank, i as u16, glyphs)
            })
            .collect();
        // The untouched encounter blades and small plants keep their native
        // background pigment. Use that exact colour at the adjacent painted
        // woodland floor so no seam is introduced around a tall-grass pocket.
        let lawn_glyph = if region == Region::Shiner {
            0x2c
        } else if bank.starts_with("mn_winter_headwaters") {
            0xe0
        } else {
            5
        };
        let base_lawn = if snow {
            light.illuminate([[236, 247, 254]; 4])[0]
        } else if region == Region::Park {
            light.illuminate([[148, 208, 148]; 4])[0]
        } else if region == Region::Farm {
            light.illuminate([[242, 211, 145]; 4])[0]
        } else if region == Region::Boreal {
            light.illuminate([[181, 239, 132]; 4])[0]
        } else {
            tiles.get(lawn_glyph)?.palette[0]
        };
        let base_path = if snow {
            light.illuminate([[221, 235, 245]; 4])[0]
        } else if region == Region::Farm {
            light.illuminate([[252, 229, 177]; 4])[0]
        } else {
            tiles
                .get(if region == Region::Shiner { 0x39 } else { 6 })?
                .palette[0]
        };
        let name = source.map.map_name.as_str();
        let chart = chart_origin(name);
        let family = section_family(name);
        let joins = ["north", "east", "south", "west"].map(|direction| {
            source.map.attributes.connections.iter().any(|c| {
                c.direction.eq_ignore_ascii_case(direction)
                    && section_family(&c.target_map) == family
            })
        });
        Some(Self {
            region,
            name,
            bank,
            blocks: &source.map.blocks,
            layout,
            width: i32::from(source.map.attributes.width),
            height: i32::from(source.map.attributes.height),
            light,
            snow,
            roles,
            forests,
            terrace_panels,
            canopy_clearings: super::super::building_pixels::canopy_clearings(source.map,source.tileset),
            chart,
            joins,
            base_lawn,
            base_path,
        })
    }
    fn block(&self, x: i32, y: i32) -> Option<u16> {
        let (a, b) = (x.div_euclid(4), y.div_euclid(4));
        if a < 0 || b < 0 || a >= self.width || b >= self.height {
            return None;
        }
        self.blocks.get((b * self.width + a) as usize).copied()
    }
    fn glyph(&self, x: i32, y: i32) -> Option<u8> {
        let b = usize::from(self.block(x, y)?);
        self.layout
            .get(b * 16 + (y.rem_euclid(4) * 4 + x.rem_euclid(4)) as usize)
            .copied()
    }
    fn role(&self, block: u16, x: i32, y: i32) -> Role {
        self.roles.get(usize::from(block)).map_or(Role::Other, |r| {
            r[(y.rem_euclid(4) / 2 * 2 + x.rem_euclid(4) / 2) as usize]
        })
    }
    fn joined_point(&self, x: i32, y: i32) -> Option<(i32, i32)> {
        let w = self.width * 4;
        let h = self.height * 4;
        if (y < 0 && !self.joins[0])
            || (x >= w && !self.joins[1])
            || (y >= h && !self.joins[2])
            || (x < 0 && !self.joins[3])
        {
            return None;
        }
        Some((x.clamp(0, w - 1), y.clamp(0, h - 1)))
    }
    // A narrow windbreak shares one metatile with the face of the bluff.
    // A complete stand and the forest painter's neighbour lookup must
    // agree on each crown, including the middle rows of tall spruces.
    fn forest_square(&self, b: u16, x: i32, y: i32) -> bool {
        self.role(b, x, y) == Role::Wall
            && (self.forests.get(usize::from(b)) == Some(&true)
                || (self.terrace_panels.get(usize::from(b)) == Some(&true)
                    && matches!(self.glyph(x, y), Some(0x1e | 0x1f | 0x2e | 0x2f | 0x3e | 0x3f))))
    }
    fn forest(&self, x: i32, y: i32) -> bool {
        // At a reciprocal section seam the adjacent full tree stand
        // continues instead of leaving a straight strip of bare roots.
        // Never extend the paint into the other section's actual walking
        // square: only its own verified forest roles can draw the crown.
        self.joined_point(x * 2, y * 2)
            .filter(|&(a,b)| !self.canopy_clearings.contains(&(a.div_euclid(2),b.div_euclid(2))))
            .is_some_and(|(a, b)| {
                self.block(a, b).is_some_and(|block| self.forest_square(block, a, b))
            })
    }
    fn native_windbreak(&self,x:i32,y:i32)->Option<crystal_core::northstar::tree_seasons::WindbreakTree> {
        // Both halves of the authored source crown must remain genuine forest.
        if !matches!(self.name,"MnR03C00R00"|"MnR03C00R01")
            || !self.forest(x,y) || !self.forest(x,y^1) {return None;}
        let block=self.block(x*2,y*2)?;
        crystal_core::northstar::tree_seasons::movement_windbreak(self.name,self.bank,x,y,block)
    }
    fn kind(&self, b: u16, g: u8, x: i32, y: i32) -> Kind {
        let r = self.role(b, x, y);
        if r == Role::GroveFloor {
            return Kind::Lawn;
        }
        if self.region == Region::RedRiver && self.bank == "mn_prairie_headwaters" {
            let layout = self.layout.get(b as usize * 16..b as usize * 16 + 16);
            if r == Role::Floor && b == 0x83 && g == 0x35 && layout.is_some_and(|a| a == [0x35; 16])
            {
                return Kind::Stubble;
            }
            if r == Role::Grass
                && matches!(b, 0x84 | 0xe6..=0xe8)
                && matches!(g, 0x35 | 0x5b)
                && layout.is_some_and(|a| a.iter().all(|&g| matches!(g, 0x35 | 0x5b)))
            {
                return Kind::Grass; // adjacency only; never rewrite encounter blades
            }
            if r == Role::Floor && layout.is_some_and(|a| red_river_plain(b, a)) {
                return match g {
                    5 => Kind::Lawn,
                    6 => Kind::Trail,
                    _ => Kind::Other,
                };
            }
            return Kind::Other;
        }
        if self.region == Region::Shiner {
            if r != Role::Floor
                || !self
                    .layout
                    .get(b as usize * 16..b as usize * 16 + 16)
                    .is_some_and(|a| shiner_plain(b, a))
            {
                return Kind::Other;
            }
            return match g {
                0x23 | 0x39 => Kind::Trail,
                0x2c => Kind::Lawn,
                _ => Kind::Other,
            };
        }
        if self.region == Region::Farm {
            if r == Role::Grass && g == 0x82 {
                return Kind::Grass;
            }
            if r != Role::Floor {
                return Kind::Other;
            }
            return match g {
                0x80 | 0x81 => Kind::Stubble,
                0x11 => Kind::Soil,
                0x39 | 0x23 => Kind::Trail,
                _ => Kind::Other,
            };
        }
        if matches!(r, Role::Floor | Role::Grass) {
            if g == 4 && r == Role::Grass {
                return Kind::Grass;
            }
            if self.region == Region::Boreal && r == Role::Grass && matches!(g, 0xe3 | 0x62) {
                return Kind::Grass;
            }
            if g == 5 || (self.region == Region::Boreal && matches!(g, 0xe0..=0xe2)) {
                return Kind::Lawn;
            }
            if g == 6 && r == Role::Floor {
                return Kind::Trail;
            }
        }
        if r == Role::Floor && self.cliff_top(b, g) {
            return Kind::CliffTop;
        }
        Kind::Other
    }
    fn kind_at(&self, x: i32, y: i32) -> Kind {
        let Some((x, y)) = self.joined_point(x, y) else {
            return Kind::Other;
        };
        self.block(x, y)
            .zip(self.glyph(x, y))
            .map_or(Kind::Other, |(b, g)| self.kind(b, g, x, y))
    }
    fn cliff_family(&self) -> bool {
        matches!(
            self.bank,
            "mn_outdoor_johto_stairs"
                | "mn_outdoor_headwaters_stairs"
                | "mn_winter_headwaters_stairs"
                | "mn_headwaters_thaw"
                | "mn_headwaters"
        )
    }
    fn cliff_top(&self, b: u16, g: u8) -> bool {
        if !self.cliff_family() {
            return false;
        }
        let common = matches!(
            b,
            0x68..=0x72
                | 0x73
                | 0x80
                | 0x81
                | 0x86
                | 0x88
                | 0x89
                | 0x9d
                | 0x9e
                | 0x9f
                | 0xbe
                | 0xbf
                | 0xc1
                | 0xc2
        );
        match self.bank {
            "mn_outdoor_johto_stairs" => {
                g == 0x3c && common || matches!(b, 0xbd..=0xbf) && matches!(g, 0x3c | 0x79)
            }
            "mn_outdoor_headwaters_stairs" => {
                g == 0x3c && common
                    || matches!(b, 0xf7 | 0xf8 | 0xfb) && matches!(g, 0x3c | 0x65..=0x67)
            }
            "mn_winter_headwaters_stairs" => {
                g == 0x3c && common
                    || matches!(b, 0xab | 0xad | 0xaf) && matches!(g, 0x3c | 0x77..=0x79)
            }
            // Thaw and plain Headwaters contain several isolated rocky
            // ledges; classify only the explicitly matched cliff glyph.
            "mn_headwaters_thaw" | "mn_headwaters" => g == 0x3c && matches!(b, 0x68..=0x72 | 0x73),
            _ => false,
        }
    }
    fn cliff_face(&self, b: u16, g: u8, x: i32, y: i32) -> bool {
        if !self.cliff_family() || self.role(b, x, y) != Role::Wall {
            return false;
        }
        let art = self
            .layout
            .get(usize::from(b) * 16..usize::from(b) * 16 + 16);
        let native = art.is_some_and(|a| {
            a.iter().any(|&v| v == 0x3c) && a.iter().any(|&v| matches!(v, 0x3b | 0x3d | 0x4c))
        });
        // Only the stratum-face glyphs, never the sloped lip, stair, cave
        // threshold, railing or shoreline shape that shares a glyph number.
        native
            && matches!(b, 0x68..=0x73 | 0x80 | 0x81 | 0x86 | 0x88 | 0xc1 | 0xc2)
            && matches!(g, 0x3b..=0x3d | 0x4b..=0x4d)
    }

    // The Driftless notice shares its metatile with three limestone squares.
    // Use the same unlit cap ink under the board, including in snow.
    pub(super) fn bluff_sign_ground(&self, block: u16) -> Option<Color> {
        (self.region == Region::Driftless
            && self.terrace_panels.get(usize::from(block)) == Some(&true))
            .then(|| cliff_palette(self.region, self.snow, false)[0])
    }

    pub(super) fn park(
        &self,
        position: [i32; 2],
        block: u16,
        glyph: u8,
        animated: bool,
        frame: &mut BattleTransitionTile,
    ) -> bool {
        self.region == Region::Park
            && park::draw(
                self,
                position[0],
                position[1],
                block,
                glyph,
                animated,
                frame,
            )
    }
    pub(super) fn winter_crop(
        &self,
        [x, y]: [i32; 2],
        b: u16,
        g: u8,
        native: Palette,
        frame: &mut BattleTransitionTile,
    ) -> bool {
        // Authenticated full crop blocks only. Glyph 0x35 here is the
        // existing sparse crop gap, not free floor or a new encounter cell.
        if self.region != Region::RedRiver || !self.snow
            || self.block(x,y) != Some(b)
            || !matches!(b, 0x84 | 0xe6..=0xe8)
            || !matches!(g, 0x35 | 0x5b)
            || self.kind(b,g,x,y) != Kind::Grass
            || self.roles.get(usize::from(b)) != Some(&[Role::Grass;4])
        {
            return false;
        }
        let edge = [(x,y-1),(x+1,y),(x,y+1),(x-1,y)].iter()
            .any(|&(a,c)| self.kind_at(a,c) != Kind::Grass);
        frame.palette = red_river_winter::crop_palette(
            native, x+self.chart[0], y+self.chart[1], edge, self.light);
        true // indices and independently composited foreground mask stay original
    }
    // Use the full patch of turf under the two trees, including its own
    // time of day. The chart keeps the crowns aligned between sections.
    pub(super) fn lake_trees(
        &self,
        [x, y]: [i32; 2],
        block: u16,
        glyph: u8,
        tile: &mut BattleTransitionTile,
    ) -> Option<super::lakeside::Tile> {
        use crystal_core::northstar::lake_groves::{self, Crown};

        if !matches!(self.region, Region::Pines | Region::Lakes | Region::Mille | Region::Boreal)
            || tile.priority_from_row.is_some()
            || self.block(x, y) != Some(block)
            || self.glyph(x, y) != Some(glyph)
            || !self.forest_square(block, x, y)
            || self.canopy_clearings.contains(&(x.div_euclid(2), y.div_euclid(2)))
        {
            return None;
        }
        let [dx, dy] = self.chart;
        let pick = |col: i32, row: i32, i: usize| {
            let point = [col * 4 + 2 * (i % 2) as i32 - dx, row * 4 - dy];
            if let Some(crown) = lake_groves::half(self.name, point) {
                return crown;
            }
            let native = lake_groves::mixed_pick(col, row, i);
            if self.region == Region::Boreal && native == Crown::Birch && (col + row) % 3 != 0 {
                return Crown::Spruce;
            }
            native
        };
        Some(super::lakeside::stand(
            tile, [x + dx, y + dy], self.light, self.snow, Some(self.base_lawn),
            |u, v| self.forest(u - dx / 2, v - dy / 2), pick,
        ))
    }

    pub(super) fn draw(
        &self,
        [x, y]: [i32; 2],
        b: u16,
        g: u8,
        animated: bool,
        frame: &mut BattleTransitionTile,
    ) -> bool {
        if self.block(x, y).is_none()
            || (self.region == Region::Farm && (56..=71).contains(&x) && (44..=55).contains(&y))
        {
            return false;
        }
        // Special architectural park drawings are deliberately below the
        // native sculpture/bridge layers and above plain floor art.
        if self.region == Region::Park && park::draw(self, x, y, b, g, animated, frame) {
            return true;
        }
        if animated {
            return false;
        }
        if self.block(x, y) == Some(b) && self.glyph(x, y) == Some(g) {
            match self.role(b, x, y) {
                Role::Sapling => {
                    grove::sapling(frame, x, y, self.snow);
                    frame.palette = self.light.illuminate(frame.palette);
                    frame.palette[0] = self.base_lawn;
                    return true;
                }
                Role::Understory if self.snow => {
                    grove::winter_brush(frame, x, y, g);
                    frame.palette = self.light.illuminate(frame.palette);
                    frame.palette[0] = self.base_lawn;
                    return true;
                }
                Role::Understory => {
                    // Only change the backing ink in the original art. The
                    // colors above and below the flower heads use different
                    // ramps, but the outer corner is clear on all four tiles.
                    let corner = (x & 1) * 7 + (y & 1) * 56;
                    let paper = usize::from(frame.indices[corner as usize]);
                    if matches!(g, 0xec..=0xef | 0x6e | 0x6f) {
                        let shade = self.light.illuminate([[32, 81, 57]; 4])[0];
                        frame.palette = frame.palette.map(|c| tint(c, shade, 5));
                    }
                    frame.palette[paper] = self.base_lawn;
                    return true;
                }
                _ => {}
            }
        }
        if !matches!(
            self.region,
            Region::Farm | Region::RedRiver | Region::Kettle
        ) && self.forest_square(b, x, y)
            && self.block(x, y) == Some(b)
            && self.glyph(x, y) == Some(g)
            && !self.canopy_clearings.contains(&(x.div_euclid(2), y.div_euclid(2)))
        {
            let style = match self.region {
                Region::Driftless | Region::Valley | Region::Park => 0,
                Region::Bluffs => 1,
                _ => 2,
            };
            grove::southern_stand(
                frame,
                self.snow,
                x + self.chart[0],
                y + self.chart[1],
                style,
                |u, v| self.forest(u - self.chart[0] / 2, v - self.chart[1] / 2),
                |u,v| self.native_windbreak(u-self.chart[0]/2,v-self.chart[1]/2),
            );
            let edge = frame.palette[0];
            frame.palette = self.light.illuminate(frame.palette);
            // Meadow colour is already in the correct local clock ramp;
            // use it only where the exposed forest-floor ink is present.
            if !self.snow && edge == grove::SOUTH_FOREST_GROUND {
                frame.palette[0] = self.base_lawn;
            }
            return true;
        }
        if self.region == Region::Shiner
            && self.snow
            && self.role(b, x, y) == Role::Floor
            && frame.priority_from_row.is_none()
            && self
                .layout
                .get(b as usize * 16..b as usize * 16 + 16)
                .is_some_and(|a| shiner_rim(b, g, a))
        {
            frame.palette = self.light.illuminate([
                [219, 236, 242],
                [174, 195, 201],
                [117, 142, 151],
                [56, 86, 105],
            ]);
            return true;
        }
        if self.region == Region::Kettle
            && self.role(b, x, y) == Role::Wall
            && self
                .layout
                .get(b as usize * 16..b as usize * 16 + 16)
                .is_some_and(|a| kettle_recipe(b, a))
            && matches!(g,0x2b..=0x2d|0x3b..=0x3d|0x4b..=0x4d)
            && frame.priority_from_row.is_none()
        {
            kettle_rock(frame, x, y, b, g, self.snow, self.light);
            return true;
        }
        // A two-glyph rock face can share a walking square with its
        // cap, and a four-square drawing can also contain a pine or a
        // sign. Only the rock glyphs belong to the seasonal cliff.
        let terrace = self.terrace_panels.get(usize::from(b)) == Some(&true)
            && self.block(x, y) == Some(b)
            && self.glyph(x, y) == Some(g);
        if terrace && b == 0x0a {
            outcrop::paint(self, x, y, frame);
            return true;
        }
        if terrace && limestone::draw(self, [x, y], g, frame) {
            return true;
        }
        if (terrace && matches!(g, 0x3b | 0x3d | 0x4b..=0x4d))
            || (!terrace && self.cliff_face(b, g, x, y))
        {
            cliff_face(
                frame,
                x + self.chart[0],
                y + self.chart[1],
                g,
                self.snow,
                self.light,
                self.region,
            );
            return true;
        }
        let k = if terrace && g == 0x3c {
            Kind::CliffTop
        } else {
            self.kind(b, g, x, y)
        };
        if matches!(self.region, Region::Park | Region::Kettle) {
            return false;
        }
        if frame.priority_from_row.is_some()
            || (k == Kind::Lawn && self.role(b, x, y) == Role::Grass)
        {
            return false;
        }
        match k {
            Kind::CliffTop => {
                cliff_top(
                    frame,
                    x + self.chart[0],
                    y + self.chart[1],
                    self.snow,
                    self.light,
                    self.region,
                );
                if self.role(b, x, y) == Role::Floor {
                    limestone::margin(self, x, y, frame);
                }
                true
            }
            Kind::Stubble | Kind::Soil
                if matches!(self.region, Region::Farm | Region::RedRiver) =>
            {
                self.farm(frame, x, y, k);
                true
            }
            Kind::Lawn | Kind::Trail => {
                if !self.riverbank(frame, x, y, k) {
                    self.ground(frame, x, y, k);
                }
                true
            }
            _ => false,
        }
    }
    /// A narrow dry-side wash only where a reviewed native plain floor
    /// directly meets the actual water bank. Water animation, ice logic,
    /// bridge/rail, encounter blades and named ornament glyphs remain native.
    fn riverbank_sides(&self, x: i32, y: i32) -> [bool;4] {
        if !matches!(self.region, Region::Shiner | Region::RedRiver) {
            return [false;4];
        }
        [(x, y - 1), (x + 1, y), (x, y + 1), (x - 1, y)].map(|(u, v)| {
            self.joined_point(u, v).is_some_and(|(u, v)| {
                self.block(u, v).is_some_and(|b| {
                    self.role(b, u, v) == Role::Water
                        && self
                            .glyph(u, v)
                            .is_some_and(|g| native_river_water(self.region, b, g))
                })
            })
        })
    }

    // Admit the Red River's exact Johto 06 dry trail before the same ground
    // resampling that obscured the Prairie donor. Keep the existing river
    // bank wash and joined shoreline ownership; the bridge owner is earlier
    // in the field compositor. The original source recipes in kind() and the
    // downstream native trail guard both have to agree.
    pub(super) fn red_river_packed_trail_candidate(&self, [x,y]:[i32;2], b:u16, g:u8) -> bool {
        self.snow
            && self.name == "MnR16C00R00"
            && self.bank == "mn_prairie_headwaters"
            && g == 6
            && self.block(x,y) == Some(b)
            && self.glyph(x,y) == Some(g)
            && self.kind(b,g,x,y) == Kind::Trail
            && !self.riverbank_sides(x,y).into_iter().any(|wet| wet)
    }

    fn riverbank(&self, t: &mut BattleTransitionTile, x: i32, y: i32, k: Kind) -> bool {
        let sides = self.riverbank_sides(x,y);
        if !sides.into_iter().any(|v| v) {
            return false;
        }
        let lawn = k == Kind::Lawn;
        let base = if lawn { self.base_lawn } else { self.base_path };
        let scene = self.light.illuminate(if self.snow {
            [
                [178, 203, 216],
                [154, 185, 199],
                [122, 156, 173],
                [210, 228, 238],
            ]
        } else if lawn {
            [
                [119, 160, 88],
                [152, 149, 85],
                [106, 119, 74],
                [184, 204, 126],
            ]
        } else {
            [
                [190, 160, 112],
                [179, 146, 102],
                [135, 115, 87],
                [218, 193, 148],
            ]
        });
        t.palette = [
            base,
            tint(base, scene[0], 5),
            tint(base, scene[1], 10),
            tint(base, scene[2], 13),
        ];
        for (i, p) in t.indices.iter_mut().enumerate() {
            let u = (i % 8) as i32;
            let v = (i / 8) as i32;
            let wx = (x + self.chart[0]) * 8 + u;
            let wy = (y + self.chart[1]) * 8 + v;
            let distances = [v, 7 - u, 7 - v, u];
            let side = (0..4).filter(|&d| sides[d]).min_by_key(|&d| distances[d]);
            let Some(side) = side else { continue };
            let d = distances[side];
            let along = if side % 2 == 0 { wx } else { wy };
            let ridge =
                [1, 2, 3, 3, 2, 1, 1, 2, 2, 3, 2, 1][along.div_euclid(2).rem_euclid(12) as usize];
            let hash = landscape::variation(wx.div_euclid(2), wy.div_euclid(2));
            *p = if d == 0 && along.rem_euclid(11) >= 3 {
                2
            } else if d <= ridge && hash % 7 == 0 {
                3
            } else if d <= ridge {
                if d < ridge {
                    1
                } else if hash % 3 == 0 {
                    1
                } else {
                    0
                }
            } else if hash % 23 == 0 {
                1
            } else {
                0
            };
        }
        true
    }

    fn ground(&self, t: &mut BattleTransitionTile, x: i32, y: i32, k: Kind) {
        let adjoining = [
            self.kind_at(x, y - 1),
            self.kind_at(x + 1, y),
            self.kind_at(x, y + 1),
            self.kind_at(x - 1, y),
        ];
        let path = k == Kind::Trail;
        let grass = self.base_lawn;
        let road = self.base_path;
        // The route's meadow and road share the same two low-contrast
        // detail inks. Never draw a fake new encounter grass patch.
        let lawn_detail = tint(
            grass,
            if self.snow {
                self.light.illuminate([[155, 188, 204]; 4])[0]
            } else {
                self.light.illuminate([[80, 140, 83]; 4])[0]
            },
            3,
        );
        let dust_detail = tint(
            road,
            if self.snow {
                self.light.illuminate([[154, 178, 197]; 4])[0]
            } else {
                self.light.illuminate([[194, 164, 119]; 4])[0]
            },
            3,
        );
        t.palette = [grass, lawn_detail, road, dust_detail];
        for (i, p) in t.indices.iter_mut().enumerate() {
            let u = (i % 8) as i32;
            let v = (i / 8) as i32;
            let wx = (x + self.chart[0]) * 8 + u;
            let wy = (y + self.chart[1]) * 8 + v;
            let distances = [v, 7 - u, 7 - v, u];
            let edge = adjoining
                .iter()
                .zip(distances)
                .enumerate()
                .filter_map(|(side, (kind, d))| {
                    let other = if path {
                        matches!(kind, Kind::Lawn | Kind::Grass | Kind::Stubble)
                    } else {
                        *kind == Kind::Trail
                    };
                    let along = if side % 2 == 0 { wx } else { wy };
                    other.then_some((d, along, side))
                })
                .min_by_key(|a| a.0);
            let mut is_path = path;
            if let Some((d, along, side)) = edge {
                // A curved verge varies continuously across neighbouring
                // glyphs. The path never changes by a full movement tile.
                let n: i32 = [0, 1, 2, 3, 3, 2, 1, 0, 0, 1, 2, 2]
                    [(along.div_euclid(2) + side as i32 * 3).rem_euclid(12) as usize];
                if d < if path { n } else { n.saturating_sub(2) } {
                    is_path = !path
                }
            }
            let noise = landscape::variation(wx.div_euclid(2), wy.div_euclid(2));
            // Quiet texture in little groups, not a 32px tiled confetti field.
            let fleck = if self.snow {
                noise % 29 == 0 && (wx + wy) % 2 == 0
            } else {
                noise % 19 == 0 && (wx + 2 * wy).rem_euclid(3) != 0
            };
            *p = if is_path {
                if fleck { 3 } else { 2 }
            } else if fleck {
                1
            } else {
                0
            };
        }
    }
    fn farm(&self, t: &mut BattleTransitionTile, x: i32, y: i32, k: Kind) {
        let soil = k == Kind::Soil;
        let adjacent = [
            self.kind_at(x, y - 1),
            self.kind_at(x + 1, y),
            self.kind_at(x, y + 1),
            self.kind_at(x - 1, y),
        ];
        // Only the reviewed Red River FLOOR stubble recipe reaches here.
        // Keep clear-weather farms and all other geography on native art.
        if self.region == Region::RedRiver && self.snow && k == Kind::Stubble {
            red_river_winter::paint(t, x + self.chart[0], y + self.chart[1], adjacent, self.light);
            return;
        }
        let palette = if self.snow {
            if soil {
                [
                    [225, 237, 244],
                    [207, 223, 234],
                    [183, 203, 215],
                    [162, 178, 187],
                ]
            } else {
                [
                    [235, 244, 249],
                    [220, 232, 240],
                    [187, 197, 193],
                    [166, 178, 177],
                ]
            }
        } else if soil {
            [
                [222, 172, 103],
                [210, 153, 87],
                [187, 128, 73],
                [169, 108, 66],
            ]
        } else {
            [
                [242, 211, 145],
                [230, 195, 123],
                [218, 175, 100],
                [198, 153, 83],
            ]
        };
        t.palette = self.light.illuminate(palette);
        let green_verge = self.region == Region::RedRiver && adjacent.contains(&Kind::Lawn);
        if green_verge {
            t.palette[3] = self.base_lawn;
        }
        for (i, p) in t.indices.iter_mut().enumerate() {
            let (u, v) = ((i % 8) as i32, (i / 8) as i32);
            let wx = (x + self.chart[0]) * 8 + u;
            let wy = (y + self.chart[1]) * 8 + v;
            // Plough west fields east/west, east fields north/south. Runs
            // are global and don't restart at each metatile.
            let east = if self.region == Region::RedRiver {
                wx >= 128 * 8
            } else {
                x >= 64
            };
            let (across, along) = if east { (wx, wy) } else { (wy, wx) };
            let row = (across + if east { 2 } else { 0 }).rem_euclid(10);
            let end = adjacent.iter().zip([v, 7 - u, 7 - v, u]).any(|(kind, d)| {
                !matches!(kind, Kind::Stubble | Kind::Soil | Kind::Grass) && d < 2
            });
            let fleck = landscape::variation(along.div_euclid(4), across.div_euclid(10)) % 7;
            let verge = green_verge
                && adjacent.iter().zip([v, 7 - u, 7 - v, u]).enumerate().any(
                    |(side, (kind, d))| {
                        let along = if side % 2 == 0 { wx } else { wy };
                        let width =
                            [1, 1, 2, 3, 3, 2, 1, 2][along.div_euclid(2).rem_euclid(8) as usize];
                        *kind == Kind::Lawn && d < width
                    },
                );
            *p = if verge {
                3
            } else if end {
                0
            } else if soil {
                match row {
                    0 => 2,
                    1 if !self.snow => 3,
                    1 | 2 => 1,
                    8 if fleck == 1 => 1,
                    _ => 0,
                }
            } else if row == 2 && along.rem_euclid(11) < 4 && fleck != 0 {
                if self.snow || green_verge { 2 } else { 3 }
            } else if row <= 1 && along.rem_euclid(16) < 11 {
                1
            } else {
                0
            };
        }
    }
}
/// Coordinates of the original connected section chart in 8px drawings.
/// Most numbered routes use 64x48 movement-cell sections. Confluence has
/// a short western cap and variable widths, so its exact chart is explicit.
fn section_family(name: &str) -> &str {
    if name == "MnMilleLacs" {
        return "MnR18";
    }
    if name.starts_with("MnMississippiConfluence") {
        "MnMississippiConfluence"
    } else if name.starts_with("MnMississippiUpstreamWoods") {
        "MnMississippiUpstreamWoods"
    } else {
        name.get(..5).unwrap_or(name)
    }
}
pub(super) fn chart_origin(name: &str) -> [i32; 2] {
    if name == "MnMilleLacs" {
        return [160, -4];
    }
    let suffix = name.get(name.len().saturating_sub(6)..).unwrap_or_default();
    let col = suffix
        .get(1..3)
        .and_then(|s| s.parse::<i32>().ok())
        .unwrap_or(0);
    let row = suffix
        .get(4..6)
        .and_then(|s| s.parse::<i32>().ok())
        .unwrap_or(0);
    if name.starts_with("MnMississippiConfluence") {
        return [
            (match col {
                0 => 0,
                1 => 12,
                2 => 76,
                3 => 140,
                _ => 0,
            }) * 2,
            if col == 0 { 16 } else { 0 },
        ];
    }
    [col * 128, row * 96]
}
// A fern, pair of flowers or mushrooms can occupy one lower quadrant of
// the native forest drawing. Leave the adjoining crowns and their shade.
fn understory(bank: &str, id: u16, art: &[u8; 16], roles: &[String]) -> Option<usize> {
    if bank != "mn_outdoor_headwaters_stairs"
        || roles.len() != 4
        || !roles.iter().all(|role| role == "WALL")
    {
        return None;
    }
    let (column, plant) = match id {
        0xc7 | 0xd4 | 0xde => (0, [0xef, 0xee, 0xed, 0xec]),
        0xd5 | 0xe3 => (0, [0x73, 0x70, 0x6f, 0x6e]),
        0xd1 | 0xdb | 0xe4 => (2, [0x73, 0x70, 0x6f, 0x6e]),
        0xd9 | 0xe5 => (0, [0xe1, 0xe0, 0xd5, 0xd4]),
        0xca | 0xd7 => (2, [0xe1, 0xe0, 0xd5, 0xd4]),
        _ => return None,
    };
    let quad = |x: usize| [art[8 + x], art[9 + x], art[12 + x], art[13 + x]];
    (quad(column) == plant
        && art[..8]
            .iter()
            .chain(&quad(2 - column))
            .all(|g| matches!(g, 0xf0..=0xfe)))
        .then_some(2 + column / 2)
}

fn forest_recipe(bank: &str, id: u16, glyphs: &[u8]) -> bool {
    if bank=="mn_outdoor_headwaters_stairs"&&crystal_core::northstar::tree_seasons::route3_north::known_recipe(id) {
        return crystal_core::northstar::tree_seasons::route3_north::exact_recipe(id,glyphs);
    }
    let legacy = id == 5
        && glyphs
            == [
                0x1e, 0x1f, 0x1e, 0x1f, 0x2e, 0x2f, 0x2e, 0x2f, 0x2e, 0x2f, 0x2e, 0x2f, 0x3e, 0x3f,
                0x3e, 0x3f,
            ];
    legacy
        || match bank {
            "mn_outdoor_johto_stairs" => {
                matches!(id, 0xa5 | 0xa6 | 0xb0..=0xb5)
                    && glyphs.iter().all(|g| matches!(g,0x9d..=0x9f|0xc8..=0xcb))
            }
            "mn_outdoor_headwaters_stairs"
            | "mn_headwaters"
            | "mn_river_park"
            | "mn_r18_shore"
            | "mn_shiner_narrows" => glyphs.iter().all(|g| matches!(g, 0xf0..=0xfe)),
            "mn_winter_headwaters_stairs" => {
                matches!(id,0x8e|0x8f|0x90|0x93..=0x95|0x9b..=0x9d|0xa0|0xa4|0xa6)
            }
            "mn_winter_headwaters" => matches!(id,0x86..=0x88|0x8a|0x8c..=0x8f|0x92|0x94|0x95),
            "mn_headwaters_thaw" => {
                matches!(id,0x8a|0xa1|0xba|0xbb|0xbf..=0xc1|0xc6|0xc8|0xcc|0xd0|0xd5|0xd6|0xd8|0xdb..=0xdd|0xe4)
            }
            _ => false,
        }
}
// Route-specific released native metatile recipes; only plain dry ground
// glyphs are eligible. Mixed flowers keep their exact ornament cell.
fn shiner_plain(b: u16, a: &[u8]) -> bool {
    match b {
        1 => {
            a == [
                0x23, 0x23, 0x23, 0x23, 0x39, 0x23, 0x23, 0x23, 0x23, 0x23, 0x23, 0x23, 0x23, 0x23,
                0x39, 0x23,
            ]
        }
        0x0a => a == [0x2c; 16],
        0x31 => a == [0x39; 16],
        0xe3 => {
            a == [
                0x39, 0x39, 0x2c, 0x2c, 0x39, 0x39, 0x39, 0x2c, 0x39, 0x39, 0x2c, 0x2c, 0x39, 0x39,
                0x39, 0x2c,
            ]
        }
        0xe4 => {
            a == [
                0x2c, 0x39, 0x39, 0x39, 0x2c, 0x39, 0x39, 0x39, 0x2c, 0x2c, 0x39, 0x39, 0x2c, 0x2c,
                0x39, 0x39,
            ]
        }
        0xe6 => {
            a == [
                0x39, 0x39, 0x39, 0x39, 0x39, 0x39, 0x39, 0x39, 0x2c, 0x39, 0x39, 0x2c, 0x2c, 0x2c,
                0x2c, 0x2c,
            ]
        }
        0xe7 => {
            a == [
                0x2c, 0x2c, 0x2c, 0x2c, 0x39, 0x2c, 0x2c, 0x39, 0x39, 0x39, 0x39, 0x39, 0x39, 0x39,
                0x39, 0x39,
            ]
        }
        _ => false,
    }
}
fn red_river_plain(b: u16, a: &[u8]) -> bool {
    match b {
        1 => a == [6; 16],
        2 => a == [5; 16],
        4 => a == [5, 5, 5, 5, 5, 3, 5, 3, 3, 5, 3, 5, 5, 5, 5, 5],
        0xef => a == [5, 5, 5, 5, 6, 5, 5, 6, 6, 6, 6, 6, 6, 6, 6, 6],
        0xf0 => a == [5, 6, 6, 6, 5, 6, 6, 6, 5, 5, 6, 6, 5, 5, 6, 6],
        0xf1 => a == [6, 6, 6, 6, 6, 6, 6, 6, 5, 6, 6, 5, 5, 5, 5, 5],
        0xf4 => a == [6, 6, 5, 5, 6, 6, 6, 5, 6, 6, 5, 5, 6, 6, 6, 5],
        _ => false,
    }
}
fn native_river_water(region: Region, b: u16, g: u8) -> bool {
    match region {
        Region::Shiner => {
            matches!(b,0x43|0x93..=0xaa|0xb2..=0xb7)
                && matches!(g, 0x14 | 0x33 | 0x54 | 0x90..=0x9f)
        }
        Region::RedRiver => {
            matches!(
                b,
                0x35 | 0x54 | 0x55 | 0x58 | 0x59 | 0x79 | 0x7a | 0xf2 | 0xf3 | 0xf5 | 0xf9
            ) && matches!(g,0x14|0x3b..=0x3d|0x4b..=0x4d|0x5c|0x5d)
        }
        _ => false,
    }
}

// Dry cliff lip which is not governed by the lake's WATER collision switch.
fn shiner_rim(b: u16, g: u8, a: &[u8]) -> bool {
    match (b, g) {
        (0x88, 0x6c) => {
            a == [
                0x23, 0x23, 0x23, 0x6c, 0x23, 0x39, 0x23, 0x6c, 0x23, 0x23, 0x23, 0x6c, 0x39, 0x23,
                0x23, 0x6c,
            ]
        }
        (0x89, 0x6d) => {
            a == [
                0x6d, 0x23, 0x23, 0x23, 0x6d, 0x23, 0x39, 0x23, 0x6d, 0x23, 0x23, 0x23, 0x6d, 0x23,
                0x23, 0x23,
            ]
        }
        (0x8d, 0x6d) => {
            a == [
                0x64, 0x64, 0x6d, 0x23, 0x60, 0x61, 0x6d, 0x23, 0x6e, 0x6f, 0x6d, 0x39, 0x66, 0x66,
                0x6d, 0x23,
            ]
        }
        _ => false,
    }
}
// Authenticated North Shore Kettle basalt pieces, never borrowed bridge,
// cave-mouth, waterfall or floor glyphs. The divided falls stay open water.
fn kettle_recipe(id: u16, a: &[u8]) -> bool {
    let expected: [u8; 16] = match id {
        0x0a => outcrop::DRAWING,
        0x89 => [
            0x2b, 0x2c, 0x2c, 0x2d, 0x3b, 0x3c, 0x3c, 0x3d, 0x3b, 0x3c, 0x3c, 0x3d, 0x3b, 0x3c,
            0x3c, 0x3d,
        ],
        0x8a => [
            0x3b, 0x3c, 0x3c, 0x3d, 0x3b, 0x3c, 0x3c, 0x3d, 0x3b, 0x3c, 0x3c, 0x3d, 0x3b, 0x3c,
            0x3c, 0x3d,
        ],
        0x8b => [
            0x3b, 0x3c, 0x3c, 0x3d, 0x3b, 0x3c, 0x3c, 0x3d, 0x3b, 0x3c, 0x4c, 0x4d, 0x3b, 0x3c,
            0x3d, 0x14,
        ],
        0x8c => [
            0x3b, 0x3c, 0x3d, 0x14, 0x3b, 0x3c, 0x3d, 0x14, 0x3b, 0x4b, 0x4d, 0x14, 0x4b, 0x4d,
            0x14, 0x14,
        ],
        _ => return false,
    };
    a == expected
}
fn kettle_rock(
    t: &mut BattleTransitionTile,
    x: i32,
    y: i32,
    b: u16,
    g: u8,
    snow: bool,
    light: Light,
) {
    let cap = matches!(g, 0x2b..=0x2d);
    // The wet central basalt spine is darker than the exposed rim. Cold
    // caps carry actual settled powder with dark wet faces below it.
    let wet = b != 0x0a;
    t.palette = light.illuminate(match (snow, cap, wet) {
        (true, true, _) => [
            [232, 246, 250],
            [177, 203, 212],
            [111, 141, 153],
            [49, 78, 94],
        ],
        (true, false, true) => [
            [181, 211, 223],
            [130, 160, 174],
            [83, 110, 125],
            [40, 68, 86],
        ],
        (true, false, false) => [
            [210, 225, 228],
            [162, 184, 193],
            [100, 132, 145],
            [52, 80, 92],
        ],
        (false, true, _) => [
            [155, 171, 133],
            [119, 137, 116],
            [87, 102, 91],
            [47, 73, 67],
        ],
        (false, false, true) => [[134, 158, 151], [98, 124, 124], [71, 96, 104], [36, 64, 75]],
        (false, false, false) => [
            [163, 161, 137],
            [129, 139, 123],
            [90, 110, 105],
            [47, 78, 80],
        ],
    });
    for (i, p) in t.indices.iter_mut().enumerate() {
        let (u, v) = ((i % 8) as i32, (i / 8) as i32);
        let (px, py) = (x * 8 + u, y * 8 + v);
        let ledge = (py + [0, 1, 2, 1, 0, -1, -2, -1][px.div_euclid(5).rem_euclid(8) as usize])
            .rem_euclid(13);
        let columns = (px + py.div_euclid(13) * 17).rem_euclid(29);
        let grain = landscape::variation(px.div_euclid(3), py.div_euclid(2)) % 19;
        // Preserve the native irregular basalt facets; avoid a dark
        // rectangular frame around each repeated block. Fine shear lines
        // interrupt just the existing midtone, never flatten the facets.
        if *p == 3 {
            continue;
        }
        if cap && snow && v < 1 + (px.div_euclid(3).rem_euclid(3)) && *p < 2 {
            *p = 0;
        } else if *p == 1 && ledge == 0 && grain < 8 || *p == 2 && columns == 0 && ledge > 4 {
            *p = 2;
        } else if *p == 1 && ledge == 1 && grain < 6 {
            *p = 0;
        }
    }
}
// Some native uphill lips use directional collision. The complete
// drawing authenticates the ridge without treating all UP_WALL, tree
// or shoreline tiles as exposed stone.
fn terrace_panel(bank: &str, block: u16, art: &[u8; 16], roles: &[String]) -> bool {
    if route_geology::mixed_terrace(bank, block, art, roles) {
        return true;
    }
    if !matches!(
        bank,
        "mn_outdoor_headwaters_stairs" | "mn_outdoor_johto_stairs" | "mn_winter_headwaters_stairs"
    ) {
        return false;
    }
    match block {
        0x0a => roles == ["WALL"; 4] && *art == outcrop::DRAWING,
        // The two short drops share the same low lip. The wooded
        // stair has a grass tread, the open bluff has limestone.
        0x57 | 0x81 => {
            let tread = if block == 0x57 { 5 } else { 0x3c };
            roles == ["HOP_DOWN", "HOP_DOWN", "WALL", "WALL"]
                && art[..12] == [tread; 12]
                && art[12..] == [0x4c; 4]
        }
        0x68..=0x72 => {
            roles.len() == 4
                && roles.iter().all(|role| matches!(role.as_str(), "UP_WALL" | "WALL" | "FLOOR"))
                && art.contains(&0x3c)
                && art.iter().all(|&g| matches!(g, 0x2b..=0x2d | 0x3b..=0x3d | 0x4b..=0x4d))
        }
        0x9d if bank == "mn_outdoor_headwaters_stairs" => {
            roles == ["WALL", "FLOOR", "FLOOR", "FLOOR"]
                && route_geology::quadrant(art, 0) == [0x2c, 0x2c, 0x3c, 0x3c]
                && route_geology::quadrant(art, 1) == [0x5b, 0x9d, 0x5b, 0x9d]
                && route_geology::quadrant(art, 2) == [0x3c; 4]
                && route_geology::quadrant(art, 3) == [6; 4]
        }
        _ => false,
    }
}

fn cliff_palette(region: Region, snow: bool, face: bool) -> Palette {
    if snow {
        if face {
            [
                [205, 216, 219],
                [163, 181, 193],
                [116, 140, 158],
                [68, 92, 114],
            ]
        } else {
            [
                [230, 240, 246],
                [209, 223, 232],
                [178, 197, 208],
                [147, 168, 183],
            ]
        }
    } else if matches!(region, Region::Driftless | Region::Valley) {
        if face {
            [
                [228, 189, 129],
                [196, 146, 91],
                [151, 108, 72],
                [90, 65, 59],
            ]
        } else {
            [
                [225, 180, 116],
                [213, 161, 98],
                [197, 145, 89],
                [161, 116, 78],
            ]
        }
    } else if face {
        [
            [212, 185, 139],
            [176, 137, 91],
            [131, 104, 78],
            [84, 77, 72],
        ]
    } else {
        [
            [216, 180, 120],
            [201, 162, 107],
            [183, 143, 92],
            [153, 119, 79],
        ]
    }
}
fn cliff_face(
    t: &mut BattleTransitionTile,
    x: i32,
    y: i32,
    g: u8,
    snow: bool,
    light: Light,
    region: Region,
) {
    t.palette = light.illuminate(cliff_palette(region, snow, true));
    let east = matches!(g, 0x3d | 0x4d);
    for (i, p) in t.indices.iter_mut().enumerate() {
        let (u, v) = ((i % 8) as i32, (i / 8) as i32);
        let px = x * 8 + u;
        let py = y * 8 + v;
        // Cross-bedded limestone: fault lines align in world-space and
        // stagger between strata instead of repeating identical boulders.
        let bend = [0, 0, 1, 1, 2, 2, 1, 0][px.div_euclid(7).rem_euclid(8) as usize];
        let stratum = (py + bend).rem_euclid(7);
        let crack = (px + (py.div_euclid(7) * 11)).rem_euclid(31);
        let seam = crack <= 1 && stratum >= 2;
        // Retain the existing masonry/rock silhouette rather than flattening
        // its boulders into brickwork. Broken sediment lines shade midtones.
        if *p == 3 {
            continue;
        }
        let exposure = landscape::variation(px.div_euclid(13), py.div_euclid(7)) % 5;
        *p = if (east && u >= 6) || (!east && g == 0x3b && u <= 1) {
            3
        } else if stratum == 0 && exposure < 2 || seam && *p == 2 {
            2
        } else if stratum == 1 && exposure < 3 {
            0
        } else {
            *p
        };
    }
}
fn cliff_top(
    t: &mut BattleTransitionTile,
    x: i32,
    y: i32,
    snow: bool,
    light: Light,
    region: Region,
) {
    t.palette = light.illuminate(cliff_palette(region, snow, false));
    for (i, p) in t.indices.iter_mut().enumerate() {
        let (u, v) = ((i % 8) as i32, (i / 8) as i32);
        let px = x * 8 + u;
        let py = y * 8 + v;
        let swell = [0, 1, 2, 4, 5, 4, 2, 1][px.div_euclid(9).rem_euclid(8) as usize];
        let band = (py + swell + px.div_euclid(13)).rem_euclid(39);
        let exposure = landscape::variation(px.div_euclid(17), py.div_euclid(13)) % 7;
        let chip = landscape::variation(px.div_euclid(3), py.div_euclid(2)) % 31;
        *p = if band <= 1 && exposure < 3 && chip % 4 != 0 {
            if snow { 1 } else { 2 }
        } else if band < 4 && exposure < 4 || (chip == 1 && u % 3 == 1) {
            1
        } else if chip == 0 && v % 3 == 0 {
            if snow { 2 } else { 3 }
        } else {
            0
        };
    }
}
/// Frozen lakes still read as real basins; texture stays inside the existing
/// ice collision quantum, and fishing holes remain exactly as before.
pub(super) fn ice_edge(
    source: &ResolvedRenderSource<'_>,
    layout: &[u8],
    [x, y]: [i32; 2],
    frame: &mut BattleTransitionTile,
) {
    // This runs only after seasonal_water_paint has authenticated live
    // dynamic frozen water. The same thin shore bevel belongs on every
    // standing basin, not just the initial Lakes/Boreal route art.
    let width = i32::from(source.map.attributes.width) * 2;
    let height = i32::from(source.map.attributes.height) * 2;
    let tx = x.div_euclid(2);
    let ty = y.div_euclid(2);
    let dry = |a: i32, b: i32| {
        if a < 0 || b < 0 || a >= width || b >= height {
            return false;
        }
        let id = (b / 2 * (width / 2) + a / 2) as usize;
        let Some(&block) = source.map.blocks.get(id) else {
            return false;
        };
        let cell = (b.rem_euclid(2) * 2 + a.rem_euclid(2)) as usize;
        tileset_collision_tokens(source.tileset, block)
            .and_then(|roles| roles.get(cell))
            .is_some_and(|raw| {
                // The thin bank has its own rim on the decorative half.
                // A second bevel at the grid edge would cut across the ice.
                role(raw) != Role::Water
                    && !(raw == "BUOY" && super::lake_lip::Bank::at(source, layout, block).is_some())
            })
    };
    // A static park wall may contain some water artwork, but only a true
    // frozen water cell gets this shore fringe. Coping is drawn separately.
    if dry(tx, ty) {
        return;
    }
    let sides = [
        dry(tx, ty - 1),
        dry(tx + 1, ty),
        dry(tx, ty + 1),
        dry(tx - 1, ty),
    ];
    for (i, p) in frame.indices.iter_mut().enumerate() {
        let u = x.rem_euclid(2) * 8 + (i % 8) as i32;
        let v = y.rem_euclid(2) * 8 + (i / 8) as i32;
        let px = x * 8 + (i % 8) as i32;
        let py = y * 8 + (i / 8) as i32;
        for (s, d) in [v, 15 - u, 15 - v, u].into_iter().enumerate() {
            if sides[s] {
                let along = if s % 2 == 0 { px } else { py };
                shore_rime(p, d, along);
            }
        }
    }
}

pub(super) fn shore_rime(ink: &mut u8, distance: i32, along: i32) {
    let ridge = [1, 1, 2, 3, 3, 2, 1, 0][along.div_euclid(3).rem_euclid(8) as usize];
    if distance == ridge + 2 && along.rem_euclid(19) < 13 {
        *ink = 2;
    } else if distance <= ridge + 1 && along.rem_euclid(7) > 2 {
        *ink = 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reviewed_western_floor_recipes_and_dry_shore_own_no_water_or_encounters() {
        assert!(shiner_plain(
            0xe3,
            &[
                0x39, 0x39, 0x2c, 0x2c, 0x39, 0x39, 0x39, 0x2c, 0x39, 0x39, 0x2c, 0x2c, 0x39, 0x39,
                0x39, 0x2c
            ]
        ));
        assert!(!shiner_plain(0xe3, &[0x14; 16]));
        assert!(red_river_plain(
            0xef,
            &[5, 5, 5, 5, 6, 5, 5, 6, 6, 6, 6, 6, 6, 6, 6, 6]
        ));
        assert!(!red_river_plain(0x84, &[0x5b; 16]));
        assert!(!native_river_water(Region::RedRiver, 0xca, 0x14)); // actual bridge
        let mut layout = vec![0; 0x85 * 16];
        layout[2 * 16..3 * 16].fill(5);
        layout[0x35 * 16..0x36 * 16].fill(0x14);
        layout[0x83 * 16..0x84 * 16].fill(0x35);
        layout[0x84 * 16..0x85 * 16].fill(0x5b);
        let blocks = [2, 0x35, 0x83, 0x84];
        let mut roles = vec![[Role::Floor; 4]; 0x85];
        roles[0x35] = [Role::Water; 4];
        roles[0x84] = [Role::Grass; 4];
        let mut art = Art {
            region: Region::RedRiver,
            name:"MnR16C00R00",
            bank: "mn_prairie_headwaters",
            blocks: &blocks,
            layout: &layout,
            width: 2,
            height: 2,
            light: Light::Day,
            snow: false,
            roles,
            canopy_clearings: Default::default(),
            terrace_panels: Vec::new(),
            forests: vec![false; 0x85],
            chart: [0, 0],
            joins: [false; 4],
            base_lawn: [169, 231, 119],
            base_path: [244, 230, 173],
        };
        let tile = || BattleTransitionTile {
            indices: [0; 64],
            palette: [[0; 3]; 4],
            priority_from_row: None,
        };
        let mut ground = tile();
        assert!(art.draw([3, 1], 2, 5, false, &mut ground));
        assert!(ground.indices.iter().any(|&v| v >= 2)); // actual dark sediment
        assert!(ground.indices.iter().any(|&v| v == 0)); // dry floor retained
        let mut untouched = tile();
        assert!(!art.draw([4, 1], 0x35, 0x14, true, &mut untouched));
        assert!(!art.draw([4, 4], 0x84, 0x5b, false, &mut untouched));
        assert_eq!(untouched.indices, [0; 64]);
        let mut flower = tile();
        flower.priority_from_row = Some(3);
        assert!(!art.draw([3, 1], 2, 5, false, &mut flower));
        let mut clear_field = tile();
        assert!(art.draw([1, 4], 0x83, 0x35, false, &mut clear_field));
        assert_eq!(clear_field.palette[3], art.base_lawn); // original clear headland
        art.snow = true;
        art.base_lawn = [236, 247, 254];
        let mut snow = tile();
        assert!(art.draw([3, 1], 2, 5, false, &mut snow));
        assert_eq!(snow.palette[0], [236, 247, 254]);
        assert_ne!(ground.palette, snow.palette);
        let mut field = tile();
        assert!(art.draw([1, 4], 0x83, 0x35, false, &mut field));
        assert_eq!(field.palette[0], art.base_lawn); // clean snowy headland
        assert_eq!(field.palette, red_river_winter::WINTER_FIELD);
        let native_crop = [[236,247,254],[220,233,238],[157,151,136],[100,111,128]];
        let mut blades = tile();
        blades.indices = std::array::from_fn(|i| (i%4) as u8);
        blades.priority_from_row = Some(2);
        let indices = blades.indices;
        assert!(art.winter_crop([4,4],0x84,0x5b,native_crop,&mut blades));
        assert_eq!(blades.indices,indices);
        assert_eq!(blades.priority_from_row,Some(2));
        assert_eq!(blades.palette[3],native_crop[3]);
        assert!(!art.winter_crop([1,4],0x83,0x35,native_crop,&mut blades));
        assert!(!art.winter_crop([4,1],0x35,0x14,native_crop,&mut blades));
        art.snow = false;
        assert!(!art.winter_crop([4,4],0x84,0x5b,native_crop,&mut blades));

        // Real full 06 road beside the real 14 water block: only the dry
        // interior can receive packed snow; the shoreline wash still owns
        // the last glyph next to the river. No summer or other map claims.
        let mut road_layout=layout.clone();
        road_layout[16..32].fill(6);
        let road_blocks=[1,0x35,0x83,0x84];
        let mut road=Art{blocks:&road_blocks,layout:&road_layout,snow:true,..art};
        assert!(road.red_river_packed_trail_candidate([1,1],1,6));
        assert!(!road.red_river_packed_trail_candidate([3,1],1,6));
        assert!(road.riverbank_sides(3,1).into_iter().any(|wet|wet));
        assert!(!road.red_river_packed_trail_candidate([1,1],2,6));
        assert!(!road.red_river_packed_trail_candidate([1,1],1,5));
        assert!(!road.red_river_packed_trail_candidate([4,1],0x35,0x14));
        road.snow=false;
        assert!(!road.red_river_packed_trail_candidate([1,1],1,6));
        road.snow=true;
        road.name="MnR16C01R00";
        assert!(!road.red_river_packed_trail_candidate([1,1],1,6));
    }

    #[test]
    fn west_world_identity_and_kettle_basalt() {
        assert_eq!(Region::from_map("MnR15C00R00"), Some(Region::Shiner));
        assert_eq!(Region::from_map("MnR16C01R00"), Some(Region::RedRiver));
        assert_eq!(section_family("MnMilleLacs"), "MnR18");
        assert_eq!(chart_origin("MnMilleLacs"), [160, -4]);
        let mut a = [
            0x3b, 0x3c, 0x3c, 0x3d, 0x3b, 0x3c, 0x3c, 0x3d, 0x3b, 0x3c, 0x3c, 0x3d, 0x3b, 0x3c,
            0x3c, 0x3d,
        ];
        assert!(kettle_recipe(0x8a, &a));
        a[8] = 0x14;
        assert!(!kettle_recipe(0x8a, &a));
        assert!(!kettle_recipe(0x35, &a));
    }

    #[test]
    fn kettle_source_paint_respects_roles_and_winter() {
        let b = 10;
        let mut layout = vec![0; 16 * 11];
        layout[160..176].copy_from_slice(&[
            0x2b, 0x2c, 0x2c, 0x2d, 0x3b, 0x3c, 0x3c, 0x3d, 0x3b, 0x3c, 0x3c, 0x3d, 0x4b, 0x4c,
            0x4c, 0x4d,
        ]);
        let blocks = [b];
        let mut art = Art {
            region: Region::Kettle,
            name:"MnDevilsKettle",
            bank: "mn_north_shore",
            blocks: &blocks,
            layout: &layout,
            width: 1,
            height: 1,
            light: Light::Day,
            snow: true,
            roles: vec![[Role::Wall; 4]; 11],
            canopy_clearings: Default::default(),
            terrace_panels: Vec::new(),
            forests: vec![false; 11],
            chart: [0, 0],
            joins: [false; 4],
            base_lawn: [1, 2, 3],
            base_path: [4, 5, 6],
        };
        let tile = || BattleTransitionTile {
            indices: [1; 64],
            palette: [[0; 3]; 4],
            priority_from_row: None,
        };
        let mut winter = tile();
        assert!(art.draw([1, 0], b, 0x2c, false, &mut winter));
        assert!(winter.palette[0][2] > 230);
        art.snow = false;
        let mut green = tile();
        assert!(art.draw([1, 0], b, 0x2c, false, &mut green));
        assert!(green.palette[0][2] < 180);
        let mut held = tile();
        held.priority_from_row = Some(7);
        assert!(!art.draw([1, 0], b, 0x2c, false, &mut held));
        assert_eq!(held.indices, [1; 64]);
        assert!(!art.draw([1, 0], b, 0x2c, true, &mut green));
        art.roles[b as usize][0] = Role::Water;
        assert!(!art.draw([1, 0], b, 0x2c, false, &mut green));
        assert!(!art.draw([1, 0], b, 0x14, false, &mut green));
    }

    #[test]
    fn sectional_terrain_has_a_common_world_pixel_origin() {
        assert_eq!(chart_origin("MnR08C01R01"), [128, 96]);
        assert_eq!(chart_origin("MnMississippiConfluenceC00R00"), [0, 16]);
        assert_eq!(chart_origin("MnMississippiConfluenceC02R00"), [152, 0]);
        assert!(Region::from_map("MnR09C00R00").is_none());
    }

    #[test]
    fn tree_filter_does_not_replace_embedded_landmarks() {
        assert!(forest_recipe(
            "mn_outdoor_headwaters_stairs",
            7,
            &[0xf1; 16]
        ));
        let mut decorated = [0xf1; 16];
        decorated[5] = 0x19;
        assert!(!forest_recipe(
            "mn_outdoor_headwaters_stairs",
            7,
            &decorated
        ));
        assert!(!forest_recipe("johto", 7, &[0xf1; 16]));
    }

    #[test]
    fn rock_outline_and_priority_survive_repainting() {
        let mut tile = BattleTransitionTile {
            indices: std::array::from_fn(|n| (n % 4) as u8),
            palette: [[0; 3]; 4],
            priority_from_row: Some(3),
        };
        cliff_face(&mut tile, 27, 20, 0x3d, true, Light::Day, Region::Bluffs);
        for i in (3..64).step_by(4) {
            assert_eq!(tile.indices[i], 3);
        }
        assert_eq!(tile.priority_from_row, Some(3));
    }

    #[test]
    fn route3_native_mixed_half_keeps_one_shared_family_per_source_half() {
        use crystal_core::northstar::tree_seasons::WindbreakTree::*;
        let blocks=[0,0,0,0xbe];
        let layout=vec![0;16*0xbf];
        let mut roles=vec![[Role::Floor;4];0xbf];roles[0xbe]=[Role::Wall;4];
        let mut forests=vec![false;0xbf];forests[0xbe]=true;
        let mut art=Art {region:Region::Valley,name:"MnR03C00R01",bank:"mn_headwaters",
            blocks:&blocks,layout:&layout,width:4,height:1,light:Light::Day,snow:false,
            terrace_panels: Vec::new(),
            roles,forests,canopy_clearings:Default::default(),chart:[0,0],joins:[false;4],
            base_lawn:[1,2,3],base_path:[4,5,6]};
        // Authentic $BE block at x=3,y=0: 8px x=12 hardwood half, x=14 conifer.
        let left=art.native_windbreak(6,0).unwrap();let right=art.native_windbreak(7,0).unwrap();
        assert!(matches!(left,Oak|Maple));assert!(matches!(right,Spruce|Cedar));
        for snow in [false,true] {art.snow=snow;assert_eq!(art.native_windbreak(6,1),Some(left));
            assert_eq!(art.native_windbreak(7,1),Some(right));}
        assert!(art.native_windbreak(5,0).is_none());
        art.canopy_clearings.insert((6,1));
        assert!(art.native_windbreak(6,0).is_none());
    }

    #[test]
    fn farm_bridge_keeps_its_native_paint_layer() {
        let blocks = vec![1; 20 * 20];
        let layout = vec![5; 32];
        let art = Art {
            region: Region::Farm,
            name:"MnR02C00R00",
            bank: "mn_prairie_kanto",
            blocks: &blocks,
            layout: &layout,
            width: 80,
            height: 80,
            light: Light::Day,
            snow: false,
            roles: vec![[Role::Floor; 4]; 2],
            canopy_clearings: Default::default(),
            terrace_panels: Vec::new(),
            forests: vec![false; 2],
            chart: [0, 0],
            joins: [false; 4],
            base_lawn: [1, 2, 3],
            base_path: [4, 5, 6],
        };
        let mut tile = BattleTransitionTile {
            indices: [1; 64],
            palette: [[0; 3]; 4],
            priority_from_row: None,
        };
        assert!(!art.draw([60, 48], 1, 5, false, &mut tile));
        assert_eq!(tile.indices, [1; 64]);
    }
}

/// Authenticate ice-current edges with the same exact source WATER
/// permissions and river shelf mask as gameplay. A fishing hole, dry bank,
/// standing pond, Superior, bridge and permanent puzzle are not river leads.
pub(super) fn river_ice_edge(source:&ResolvedRenderSource<'_>,[x,y]:[i32;2],frame:&mut BattleTransitionTile) {
    use crystal_core::{northstar::winter_water as winter,world::map::TilePosition};
    let map=source.map.map_name.as_str();
    if !winter::river_ice_map(map){return;}
    let (tx,ty)=(x.div_euclid(2),y.div_euclid(2));
    let pos=|a:i32,b:i32|TilePosition::new(a as i16,b as i16);
    let width=i32::from(source.map.attributes.width)*2;let height=i32::from(source.map.attributes.height)*2;
    let raw_water=|a:i32,b:i32| {
        if !(0..width).contains(&a)||!(0..height).contains(&b){return false;}
        source.map.blocks.get((b/2*(width/2)+a/2) as usize)
            .and_then(|block|tileset_collision_tokens(source.tileset,*block))
            .and_then(|r|r.get((b.rem_euclid(2)*2+a.rem_euclid(2)) as usize))
            .is_some_and(|token|token=="WATER")
    };
    if !raw_water(tx,ty)||!winter::river_ice_at(map,pos(tx,ty))||winter::standing_basin(map,pos(tx,ty)){return;}
    let current=|a:i32,b:i32|raw_water(a,b)&&!winter::seasonal_basin(map,pos(a,b));
    let sides=[current(tx,ty-1),current(tx+1,ty),current(tx,ty+1),current(tx-1,ty)];
    if !sides.iter().any(|s|*s){return;}
    let chart=chart_origin(map);
    for (i,p) in frame.indices.iter_mut().enumerate() {
        let u=x.rem_euclid(2)*8+(i%8)as i32;let v=y.rem_euclid(2)*8+(i/8)as i32;
        let px=(x+chart[0])*8+(i%8)as i32;let py=(y+chart[1])*8+(i/8)as i32;
        let left=(tx*2+chart[0])*8;let top=(ty*2+chart[1])*8;
        let distances=[v,15-u,15-v,u];
        // At corners use the closest physical edge; no diagonal double tint.
        if let Some(s)=(0..4).filter(|&s|sides[s]).min_by_key(|&s|distances[s]) {
            let along=if s%2==0{px}else{py};let line=[top,left+16,top+16,left][s];
            if let Some(ink)=super::dynamic_ice::river_fringe(along,line,distances[s],s){*p=ink;}
        }
    }
}
