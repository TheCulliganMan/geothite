//! Geographic flowering ground covers instead of identical rows of red roses.
//! Preserve every animated flower cell's existing alpha, silhouette, current
//! phase and underlay. Only occupied petal pixels gain local flower pigments
//! and an internally outlined pollen accent. Full authored FLOOR beds only.
use super::super::tileset_collision_tokens;
use super::{
    BattleTransitionTile, Ground, ResolvedRenderSource,
    landscape::Light,
    northern_floor::{contour, hash},
    regional_meadows::{Region, salt},
    world_art_south::chart_origin,
};
const BED: [u8; 16] = [5, 5, 5, 5, 5, 3, 5, 3, 3, 5, 3, 5, 5, 5, 5, 5];
const SOURCE: [u8; 64] = [
    1, 0, 1, 0, 2, 2, 1, 0, 0, 1, 0, 2, 1, 1, 2, 1, 1, 0, 2, 1, 2, 2, 1, 2, 0, 2, 2, 1, 2, 2, 1, 2,
    2, 1, 2, 2, 1, 1, 2, 0, 2, 1, 2, 2, 2, 2, 0, 1, 1, 2, 1, 1, 2, 0, 1, 0, 0, 1, 2, 2, 0, 1, 0, 1,
];
// Eight Route8, five Route10, nine Itasca and two Tamarack beds retain the raw night petal palette because the
// thaw bank does not mark a night meadow. Day already uses dormant pigments.
// Authenticate the complete atlas recipe and the source placement, rather
// than classifying arbitrary bright pixels as flowers.
const R8_BEDS: [(usize,usize);8] = [(5,18),(9,18),(11,18),(1,19),(2,19),(9,19),(10,19),(11,19)];
const R10_BEDS: [(usize,usize);5] = [(1,1),(12,1),(1,5),(4,5),(12,5)];
const R14_NORTH_BEDS: [(usize,usize);6] = [(13,2),(14,2),(5,12),(6,12),(3,14),(13,20)];
const R14_SOUTH_BEDS: [(usize,usize);3] = [(12,1),(11,5),(12,5)];
const R20_EAST_BEDS: [(usize,usize);2] = [(21,1),(22,4)];
const R8_NIGHT: super::Palette = [[123,115,198],[115,57,140],[107,0,66],[0,0,0]];
const DORMANT: super::Palette = [[236,247,254],[220,230,227],[161,150,126],[91,115,126]];

pub(super) fn thaw_beds_dormant_night(source: &ResolvedRenderSource<'_>, layout: &[u8],
    tiles: &[BattleTransitionTile], ground: Ground) -> Option<super::Palette> {
    let (bank,w,h,sites) = match source.map.map_name.as_str() {
        "MnR08C00R01" => ("mn_headwaters_thaw",32,24,R8_BEDS.as_slice()),
        // route_training::iron_descent::PINES moves the original (4,4)
        // bed to (12,5), matching the current actual native map.
        "MnR10C01R00" => ("mn_iron_descent_thaw",16,20,R10_BEDS.as_slice()),
        "MnR14C00R00" => ("mn_itasca_thaw",32,24,R14_NORTH_BEDS.as_slice()),
        "MnR14C00R01" => ("mn_itasca_thaw",32,8,R14_SOUTH_BEDS.as_slice()),
        "MnR20C01R01" => ("mn_tamarack_thaw",32,8,R20_EAST_BEDS.as_slice()),
        _ => return None,
    };
    if source.tileset.tileset_id != bank
        || !matches!(ground, Ground::Snow) || !matches!(Light::for_time(&source.art_key.time_of_day)?, Light::Night)
        || source.map.attributes.width != w || source.map.attributes.height != h
        || layout.get(64..80)? != BED || !tileset_collision_tokens(source.tileset,4)
            .is_some_and(|r|r.len()==4 && r.iter().all(|v|v=="FLOOR"))
    { return None; }
    let actual: Vec<_> = source.map.blocks.iter().enumerate().filter_map(|(i,&b)|
        (b==4).then_some((i%usize::from(w),i/usize::from(w)))).collect();
    if actual != sites { return None; }
    let tile = tiles.get(3)?;
    if tile.indices != SOURCE || tile.palette != R8_NIGHT || tile.priority_from_row.is_some() { return None; }
    Some(Light::Night.illuminate(DORMANT))
}

fn supported(map: &str, bank: &str) -> bool {
    (map.starts_with("MnR")
        && map
            .as_bytes()
            .get(3..5)
            .is_some_and(|v| v.iter().all(u8::is_ascii_digit))
        || map.starts_with("MnMississippi")
        || map.starts_with("MnBoundary")
        || matches!(
            map,
            "MnLeechLake"
                | "MnMilleLacs"
                | "MnLakeItasca"
                | "MnDetroitLakesApproach"
                | "MnTallTaleTrail"
                | "MnMaraisCedarApproach"
                | "MnStaplesRailJunction"
                | "MnRochester"
        ))
        && matches!(
            bank,
            "johto"
                | "mn_headwaters"
                | "mn_outdoor_headwaters_stairs"
                | "mn_outdoor_johto_stairs"
                | "mn_prairie_headwaters"
                | "johto_modern"
                | "mn_north_shore"
                | "mn_outdoor_modern_stairs_glacier_rail"
                | "mn_boundary_safari"
                | "mn_r18_shore"
                | "johto_glacier_rail"
                | "mn_itasca_thaw"
                | "mn_headwaters_thaw"
                | "mn_detroit_lakes_glacier_rail"
                | "mn_marais_shore"
                | "mn_iron_descent_thaw"
                | "mn_tamarack_thaw"
        )
}
// In the private seasonal banks the old flower-bed donor was packed at
// two new addresses and given the green lawn palette. Its exact petal drawing
// is still present in clear weather, but reads only as a dull green stamp.
fn private_bed(map: &str, bank: &str) -> Option<(u8, u8)> {
    match (map.get(..5)?, bank) {
        ("MnR08", "mn_winter_headwaters_stairs")
        | ("MnR10", "mn_iron_descent_thaw")
        | ("MnR14", "mn_itasca_thaw" | "mn_winter_itasca_trail")
        | ("MnR20", "mn_winter_tamarack") => Some((0xe4, 0xe5)),
        ("MnR09", "mn_winter_iron_range") => Some((0xea, 0xeb)),
        _ => None,
    }
}
fn private_native_palette(frame: &BattleTransitionTile, light: Light) -> bool {
    const GREEN: [[u8; 3]; 3] = [[181, 239, 132], [135, 202, 103], [52, 137, 87]];
    let expected = light.illuminate([GREEN[0], GREEN[1], GREEN[2], frame.palette[3]]);
    frame.palette[..3] == expected[..3]
        || frame.palette[..3] == GREEN
        || frame.palette[..3] == [[87, 117, 135], [66, 100, 111], [29, 71, 89]]
}
fn region(map: &str, env: &str) -> Region {
    if map == "MnStaplesRailJunction" {
        Region::Prairie
    } else if map.starts_with("MnR01") || map.starts_with("MnR03") {
        Region::Valley
    } else {
        Region::for_map(map, env)
    }
}
// Two native-sized blossom color ramps per geographical source. A whole
// contiguous 32px bed shares one dominant species; sparsely a nearby grove
// or moist bank grows a different one. Highlights remain distinct at night.
fn pigment(region: Region, salt: i32, gx: i32, gy: i32, light: Light) -> [[u8; 3]; 3] {
    let (a, b) = match region {
        Region::Civic => (
            [[255, 210, 163], [218, 83, 107], [135, 58, 83]],
            [[240, 211, 255], [152, 92, 189], [103, 67, 138]],
        ),
        Region::Valley => (
            [[255, 247, 208], [222, 222, 170], [149, 146, 75]],
            [[206, 221, 255], [105, 150, 208], [75, 96, 151]],
        ),
        Region::Prairie => (
            [[255, 240, 152], [230, 171, 66], [140, 100, 64]],
            [[244, 210, 244], [172, 104, 173], [114, 76, 144]],
        ),
        Region::Headwaters => (
            [[243, 218, 255], [156, 103, 194], [100, 71, 134]],
            [[255, 226, 199], [217, 119, 131], [138, 74, 100]],
        ),
        Region::Shore => (
            [[224, 234, 255], [119, 148, 204], [71, 99, 145]],
            [[250, 220, 240], [197, 124, 178], [114, 83, 134]],
        ),
        Region::Northwood => (
            [[248, 240, 212], [207, 207, 151], [132, 130, 71]],
            [[243, 211, 255], [166, 115, 201], [109, 76, 150]],
        ),
        Region::Border => (
            [[255, 220, 188], [222, 136, 115], [146, 86, 79]],
            [[223, 231, 255], [123, 154, 208], [79, 98, 146]],
        ),
    };
    let patch = contour(
        gx.div_euclid(4) * 32 + 16,
        gy.div_euclid(4) * 32 + 16,
        76,
        64,
        salt + 377,
    );
    let colors = if patch > 164 { b } else { a };
    light.illuminate([[0; 3], colors[0], colors[1], colors[2]])[1..]
        .try_into()
        .expect("three occupied flower inks")
}
fn petals(frame: [u8; 64], gx: i32, gy: i32, salt: i32) -> [u8; 64] {
    let direction = hash(gx + salt, gy - salt) % 2;
    std::array::from_fn(|i| {
        let c = frame[i];
        if c == 0 {
            return 0;
        }
        let x = i % 8;
        let y = i / 8;
        let u = if direction == 0 { x } else { 7 - x };
        // Current animated blossoms retain all their occupied pixels. Only
        // inner original petal pigment can host a small pollen/shadow accent;
        // requiring occupied neighbours avoids a new dark edge/grass shape.
        if c == 2
            && (1..7).contains(&x)
            && (1..7).contains(&y)
            && frame[i - 1] != 0
            && frame[i + 1] != 0
            && frame[i - 8] != 0
            && frame[i + 8] != 0
            && (u + 2 * y) % 7 == 4
        {
            3
        } else {
            c
        }
    })
}
pub(super) struct Art<'a> {
    blocks: &'a [u16],
    beds: Vec<bool>,
    flower: u8,
    private: bool,
    width: i32,
    height: i32,
    chart: [i32; 2],
    region: Region,
    salt: i32,
    light: Light,
}
impl<'a> Art<'a> {
    pub(super) fn new(
        source: &ResolvedRenderSource<'a>,
        layout: &[u8],
        native: &[BattleTransitionTile],
        ground: Ground,
    ) -> Option<Self> {
        let map = source.map.map_name.as_str();
        let env = source.map.attributes.environment.as_deref()?;
        let private = private_bed(map, &source.tileset.tileset_id);
        let (lawn, flower) = private.unwrap_or((5, 3));
        if ground != Ground::Green
            || !matches!(env, "ROUTE" | "FOREST" | "TOWN")
            || (private.is_none() && !supported(map, &source.tileset.tileset_id))
            || native.get(usize::from(flower))?.indices != SOURCE
            || native.get(usize::from(flower))?.priority_from_row.is_some()
            || (private.is_some()
                && !native.get(usize::from(lawn)).is_some_and(|t| {
                    const SOURCE_LAWN: &[u8; 64] =
                        b"1010100001210101101020100001010010101010010101210000101000010100";
                    t.priority_from_row.is_none()
                        && t.indices
                            .iter()
                            .zip(SOURCE_LAWN)
                            .all(|(&a, &v)| a == v - b'0')
                }))
        {
            return None;
        }
        let beds = layout
            .chunks_exact(16)
            .enumerate()
            .map(|(b, g)| {
                g.iter()
                    .copied()
                    .eq(BED.map(|v| if v == 5 { lawn } else { flower }))
                    && tileset_collision_tokens(source.tileset, b as u16)
                        .is_some_and(|r| r.len() == 4 && r.iter().all(|v| v == "FLOOR"))
            })
            .collect::<Vec<_>>();
        if !beds.contains(&true) {
            return None;
        }
        Some(Self {
            blocks: &source.map.blocks,
            beds,
            flower,
            private: private.is_some(),
            width: i32::from(source.map.attributes.width),
            height: i32::from(source.map.attributes.height),
            chart: chart_origin(map),
            region: region(map, env),
            salt: salt(map),
            light: Light::for_time(&source.art_key.time_of_day)?,
        })
    }
    pub(super) fn private(&self) -> bool {
        self.private
    }
    pub(super) fn draw(
        &self,
        [x, y]: [i32; 2],
        b: u16,
        g: u8,
        frame: &mut BattleTransitionTile,
    ) -> bool {
        let (bx, by) = (x.div_euclid(4), y.div_euclid(4));
        let i = (y.rem_euclid(4) * 4 + x.rem_euclid(4)) as usize;
        if g != self.flower
            || BED[i] != 3
            || bx < 0
            || by < 0
            || bx >= self.width
            || by >= self.height
            || self.blocks.get((by * self.width + bx) as usize) != Some(&b)
            || !self.beds.get(usize::from(b)).copied().unwrap_or(false)
            || frame.priority_from_row.is_some()
            || (self.private
                && (frame.indices != SOURCE || !private_native_palette(frame, self.light)))
        {
            return false;
        }
        let (gx, gy) = (x + self.chart[0], y + self.chart[1]);
        let old = frame.indices;
        frame.indices = petals(old, gx, gy, self.salt);
        debug_assert!(
            frame
                .indices
                .iter()
                .zip(old)
                .all(|(&a, b)| (a == 0) == (b == 0))
        );
        frame.palette[1..].copy_from_slice(&pigment(self.region, self.salt, gx, gy, self.light));
        true
    }
}
#[cfg(test)]
pub(super) fn proof(map: &str, env: &str, gx: i32, gy: i32, time: &str) -> Option<[[u8; 3]; 3]> {
    let c = chart_origin(map);
    Some(pigment(
        region(map, env),
        salt(map),
        gx + c[0],
        gy + c[1],
        Light::for_time(time)?,
    ))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn authored_flowers_retain_all_animated_phase_holes_and_bed_hue() {
        assert_eq!(
            private_bed("MnR20C00R01", "mn_winter_tamarack"),
            Some((0xe4, 0xe5))
        );
        assert_eq!(
            private_bed("MnR09C01R01", "mn_winter_iron_range"),
            Some((0xea, 0xeb))
        );
        assert_eq!(private_bed("MnR20C01R00", "mn_tamarack_thaw"), None);
        let mut changed = 0;
        for y in -16..16 {
            for x in -16..16 {
                for phase in 0..4 {
                    let mut frame = SOURCE;
                    frame.rotate_left(phase);
                    let out = petals(frame, x, y, 71);
                    assert!(out.iter().zip(frame).all(|(&a, b)| (a == 0) == (b == 0)));
                    changed += out.iter().zip(frame).filter(|&(&a, b)| a != b).count();
                }
                let p = pigment(Region::Prairie, 71, x, y, Light::Day);
                assert_eq!(
                    p,
                    pigment(
                        Region::Prairie,
                        71,
                        x.div_euclid(4) * 4,
                        y.div_euclid(4) * 4,
                        Light::Day
                    )
                );
            }
        }
        assert!(changed > 100);
    }
}
