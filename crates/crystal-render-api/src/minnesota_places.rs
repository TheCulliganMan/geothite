//! Floor inlays, trails and water details shared by both graphical views.
//! Positions belong to the map that owns the surface, including at a connection.

pub mod flights;
pub mod haulage;
mod landmarks;
pub mod lower_passage;
mod outdoors;
mod rooms;
pub mod spring;
pub mod superior;
pub mod stillroot;
mod survey;

pub use landmarks::{Inlay, inlay};
pub use survey::{Survey, survey};

/// The four glyphs of hematite gravel on otherwise ordinary walking dust.
/// Other mine sheets reuse these slots for ladder hardware.
pub fn iron_gravel(map: &str, block: u16, column: u8, row: u8, glyph: u16) -> bool {
    let left = match (map, block) {
        ("MnR09Cave1F" | "MnIronDrillApproach", 0x51) => 2,
        ("MnR09Cave1F", 0x52) => 0,
        _ => return false,
    };
    (left..left + 2).contains(&column)
        && (2..4).contains(&row)
        && glyph == 0x41 + 2 * u16::from(row - 2) + u16::from(column - left)
}

/// A flat drawing on a room floor, path, or water surface.
#[derive(Clone, Copy, Debug)]
pub struct Print {
    /// West edge in 16-pixel movement squares.
    pub x: i32,
    /// North edge in 16-pixel movement squares.
    pub y: i32,
    /// Rows of native pixels. A dot exposes the original surface, including
    /// animated water. Digits 0 through 3 select a pigment.
    pub art: &'static [&'static str],
    /// Daylight colors in sRGB order.
    pub inks: [[u8; 3]; 4],
}

impl Print {
    /// Visit opaque horizontal runs as (west, east, row, pigment).
    /// Coordinates are local pixels and the east edge is exclusive.
    pub fn runs(self, mut put: impl FnMut(i32, i32, i32, usize)) {
        for (dy, row) in self.art.iter().enumerate() {
            let mut left = self.x * 16;
            for run in row.as_bytes().chunk_by(|a, b| a == b) {
                let right = left + run.len() as i32;
                if let b'0'..=b'3' = run[0] {
                    put(
                        left,
                        right,
                        self.y * 16 + dy as i32,
                        usize::from(run[0] - b'0'),
                    );
                }
                left = right;
            }
        }
    }
}

/// Visit the authored details of a compiled Minnesota map in paint order.
/// Other regions and unknown names produce no drawings.
pub fn draw(map: &str, put: &mut impl FnMut(Print)) {
    draw_details(map, &mut |print, _| put(print));
}

/// Outdoor artwork retains its identity across palette and seasonal changes.
/// Indoor floor art and landmark diagrams use their own routing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OutdoorDetail {
    Lily,
    Eddy,
    Wake,
    Shimmer,
    Shoal,
    WhiteCap,
    Aster,
    Sedge,
    Fern,
    Clover,
    Maple,
    Wheat,
    LoobitTracks,
    VelvawnTracks,
    Shale,
    Frost,
    Drift,
    Shards,
    SpireImprint,
    Thistle,
    PineSeal,
    Millwheel,
    Sail,
    NorthStar,
    Rosette,
    Arch,
    Braid,
    Slabs,
    Seams,
    Pennants,
    VelvawnSnow,
    LoobitSnow,
    Slate,
    RedSlag,
    Care,
    Shop,
    Cup,
}

/// Visit the same artwork as [`draw`] with its outdoor motif when applicable.
pub fn draw_details(map: &str, put: &mut impl FnMut(Print, Option<OutdoorDetail>)) {
    if map.starts_with("Mn") {
        outdoors::draw(map, &mut |print, motif| put(print, Some(motif)));
        rooms::draw(map, &mut |print| put(print, None));
        landmarks::draw(map, &mut |print| put(print, None));
    }
}

/// Existing Mankato prints with authentic positions, art and pigments.
/// Semantic identification lets the dimensional renderer give only these
/// native designs smoother stonework or low living foliage. The classic
/// renderer continues to draw precisely the original source print.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MankatoPrint {
    Cup,
    Millwheel,
    Braid,
    Care,
    Shop,
    Arch,
    Aster,
    Fern,
    Clover,
}
pub fn mankato_print(print: &Print) -> Option<MankatoPrint> {
    outdoors::mankato_print(print)
}

/// Only the three authored Mankato stone slab prints, not generic paths.
pub fn mankato_slab_print(print:&Print)->bool {outdoors::mankato_slab_print(print)}

/// Exact native Route19 north low herb prints; original LCD art unchanged.
pub fn route19_native_herb(map: &str, print: &Print) -> Option<MankatoPrint> {
    outdoors::route19_native_herb(map, print)
}

/// Original Boundary Waters two joined trail braids and one short entry mark.
pub fn boundary_braid(map: &str, print: &Print) -> bool { outdoors::boundary_braid(map, print) }

/// Exact original Moorhead clinic, market and millwheel paving seals.
pub fn moorhead_paving_seal(print: &Print) -> Option<MankatoPrint> {
    outdoors::moorhead_paving_seal(print)
}

/// Exact original Winona clinic and market enamel paving seals.
pub fn winona_service_seal(print: &Print) -> Option<MankatoPrint> {
    outdoors::winona_service_seal(print)
}

/// The original Winona clinic-side stepping-stone print, not the wharf stencil.
pub fn winona_forecourt_slabs(print:&Print)->bool {outdoors::winona_forecourt_slabs(print)}

/// Exact original Rochester worn-stone path seams, not a new stepping prop.
pub fn rochester_stone_seams(print:&Print)->bool{outdoors::rochester_stone_seams(print)}
/// Authentic fallen maple leaf litter, never an architectural emblem.
pub fn maple_print(print:&Print)->bool {outdoors::maple(print)}

/// The exact native floating lily motif, not an eddy, wake or ripple.
pub fn water_lily_print(print: &Print) -> bool { outdoors::lily(print) }

/// Exact existing thistle pixels and pigment identity; only the dimensional
/// renderer replaces this native stencil by its physical botanical model.
pub fn thistle_print(print:&Print)->bool {outdoors::thistle(print)}

/// True only for a physical snow drift, frost or snow-track motif. Callers
/// suppress it on live thawed ground without removing architectural art.
pub fn snow_only(print: &Print) -> bool {
    outdoors::snow_only(print)
}

/// The winter pigments of a recognized native low-vegetation print, if any.
pub fn winter_vegetation_inks(print: &Print) -> Option<[[u8; 3]; 4]> {
    outdoors::winter_vegetation_inks(print)
}

/// The same authored ink identity has different rights on native ground.
/// A frost/track/drift print is physical snow, not a permanent blue decal.
/// Seasonal lake surfaces already have their own pressure-crack, fishing hole
/// and shelter art: never paint a second floor mark over those live aliases.
/// Ordinary water motion retains its source colors on open water; live
/// floating leaves and flowers go dormant on snowy winter rivers.
pub fn seasonal_ground_inks(
    print: &Print,
    snow: bool,
    seasonal_ice: bool,
    liquid: bool,
) -> Option<[[u8;3];4]> {
    if seasonal_ice || snow_only(print) && (!snow || liquid) || snow && water_lily_print(print) {
        return None;
    }
    Some(if snow {winter_vegetation_inks(print).unwrap_or(print.inks)}else{print.inks})
}


#[cfg(test)]
mod tests {
    use super::{Print, draw};

    #[test]
    fn runs_preserve_clear_space_and_local_origin() {
        let art = Print {
            x: 4,
            y: 7,
            art: &["..112..0", "33333333"],
            inks: [[0; 3]; 4],
        };
        let mut runs = Vec::new();
        art.runs(|x, end, y, ink| runs.push((x, end, y, ink)));
        assert_eq!(
            runs,
            [
                (66, 68, 112, 1),
                (68, 69, 112, 2),
                (71, 72, 112, 0),
                (64, 72, 113, 3)
            ]
        );
    }

    #[test]
    fn winona_survey_floor_has_no_retired_water_stencils() {
        let mut prints=Vec::new();
        draw("MnWinonaFieldStation",&mut |p|prints.push((p.x,p.y)));
        assert!(prints.is_empty(),"native dry station floor owns its own art: {prints:?}");
        // This is map-specific. Nearby station and authentic waterfront
        // prints still reach both rendering paths.
        let mut station=Vec::new();
        draw("MnWinonaStation",&mut |p|station.push((p.x,p.y)));
        assert!(station.contains(&(9,14))&&station.contains(&(12,14)));
    }

    #[test]
    fn champion_floor_uses_only_the_authored_axial_court() {
        let mut stamps=Vec::new();
        draw("MnLeagueChampion",&mut |p|stamps.push((p.x,p.y)));
        assert!(stamps.is_empty(),"retired narrow-room stamp covered the left edge: {stamps:?}");
        let mut outside=Vec::new();
        draw("MnWinonaStation",&mut |p|outside.push((p.x,p.y)));
        assert!(outside.contains(&(9,14))&&outside.contains(&(12,14)));
    }

    #[test]
    fn restored_hall_of_fame_excludes_retired_blue_floor_marks() {
        let mut stamps=Vec::new();
        draw("MnLeagueHallOfFame",&mut |p|stamps.push((p.x,p.y)));
        assert!(stamps.is_empty(),"retired original-size archive stamp: {stamps:?}");
    }

    #[test]
    fn gym_floor_art_is_owned_by_the_pack() {
        for city in [
            "Rochester",
            "Mankato",
            "Minneapolis",
            "StPaul",
            "StCloud",
            "Brainerd",
            "Bemidji",
            "Duluth",
        ] {
            draw(&format!("Mn{city}Gym"), &mut |_| {
                panic!("duplicate gym floor drawing in {city}")
            });
        }
    }

    #[test]
    fn actual_northern_town_prints_distinguish_snow_from_normal_decor() {
        for map in ["MnGrandRapids", "MnInternationalFalls", "MnBemidji"] {
            let (mut snow, mut normal) = (0, 0);
            draw(map, &mut |p| {
                if super::snow_only(&p) {
                    snow += 1;
                } else {
                    normal += 1;
                }
            });
            assert!(snow > 0 && normal > 0, "{map}");
        }
    }

    #[test]
    fn exact_route14_snow_marks_and_route8_leaves_follow_native_ground() {
        let mut winter=0;
        draw("MnR14C01R00",&mut |p| {
            if super::snow_only(&p) {
                winter+=1;
                assert_eq!(super::seasonal_ground_inks(&p,false,false,false),None);
                assert_eq!(super::seasonal_ground_inks(&p,true,false,false),Some(p.inks));
                assert_eq!(super::seasonal_ground_inks(&p,true,false,true),None,"no track or frost print on liquid");
                assert_eq!(super::seasonal_ground_inks(&p,true,true,false),None,"native ice and rod holes retain own art");
            }
        });
        assert_eq!(winter,11);
        let mut dormant=0;
        draw("MnR08C00R01",&mut |p| {
            if let Some(winter_inks)=super::winter_vegetation_inks(&p) {
                dormant+=1;
                assert_eq!(super::seasonal_ground_inks(&p,false,false,false),Some(p.inks));
                assert_eq!(super::seasonal_ground_inks(&p,true,false,false),Some(winter_inks));
            }
        });
        assert!(dormant>0);
        draw("MnMilleLacs",&mut |p| {
            if !super::snow_only(&p) {
                assert_eq!(super::seasonal_ground_inks(&p,true,true,false),None);
            }
        });
    }

    #[test]
    fn unknown_and_shared_maps_have_no_art() {
        for id in ["Pokecenter2F", "NewBarkTown", "MnUnknown", "MnWinonaHome3F"] {
            draw(id, &mut |_| panic!("unexpected floor drawing in {id}"));
        }
    }
}
