//! The lakes page is a view of the existing permit and story flags.

use std::collections::BTreeSet;

use crystal_assets::boundary_calls::{CAMPS, MANIFEST, REWARDED};
use crystal_core::world::map::TilePosition;

use super::{Entry, Landscape, RuntimeShellSnapshot, Section, note};

/// Each outdoor map is 64 tiles across. The last row is just 16 tiles high.
fn origin(map: &str) -> Option<[u8; 2]> {
    match map {
        "MnBoundarySafariC00R00" => Some([0, 0]),
        "MnBoundarySafariC01R00" => Some([64, 0]),
        "MnBoundarySafariC00R01" => Some([0, 48]),
        "MnBoundarySafariC01R01" => Some([64, 48]),
        "MnBoundarySafariC00R02" => Some([0, 96]),
        "MnBoundarySafariC01R02" => Some([64, 96]),
        _ => None,
    }
}

fn position(map: &str, tile: TilePosition) -> Option<[u8; 2]> {
    let [x, y] = origin(map)?;
    let dx = u8::try_from(tile.x).ok()?;
    let dy = u8::try_from(tile.y).ok()?;
    (dx < 64 && dy < 48.min(112 - y)).then(|| [x + dx, y + dy])
}

pub(super) fn local(modpack: &str, map: &str) -> bool {
    modpack.split('+').any(|part| part == MANIFEST)
        && (origin(map).is_some()
            || matches!(
                map,
                "MnBoundaryWaters" | "MnPreservePineEntry" | "MnBoundaryRootBeerCabin"
            ))
}

pub(super) fn entry(snapshot: &RuntimeShellSnapshot, index: usize) -> Entry {
    let world = &snapshot.overworld;
    page(
        &snapshot.progression.active_event_flags,
        index,
        position(&world.map_name, world.tile),
        snapshot
            .safari
            .as_ref()
            .map(|trip| (trip.steps_remaining, trip.balls_remaining)),
    )
}

struct Stop {
    location: &'static str,
    direction: [&'static str; 2],
    wildlife: [&'static str; 2],
}

const STOPS: [Stop; 4] = [
    Stop {
        location: "REED / SOUTHWEST",
        direction: ["EAST OF THE ENTRY GATE.", "LOOK FOR THE CATTAILS."],
        wildlife: ["MOSQUITAN IN THE GRASS.", "CROSSPOUT IN THE MARSH."],
    },
    Stop {
        location: "PINE / NORTHWEST",
        direction: ["LAND AT PINE PORTAGE.", "LOOK SOUTH OF THE PATH."],
        wildlife: ["CUT INTO THE THICKET FOR", "CROOKVEIL OR LATCHQUILL."],
    },
    Stop {
        location: "GRANITE / NORTHEAST",
        direction: ["LAND AT GRANITE DOCK.", "WALK SOUTHEAST TO CAMP."],
        wildlife: ["BANDRAKE IN THE GRASS.", "SOUTH CHANNEL TO QUIET."],
    },
    Stop {
        location: "QUIET / SOUTHEAST",
        direction: ["PADDLE SOUTH OF GRANITE.", "LAND BY THE CANOES."],
        wildlife: ["YODELOON ON THE LAKE.", "WATCH FOR LATCHUSK TOO."],
    },
];

fn page(
    flags: &BTreeSet<String>,
    index: usize,
    player: Option<[u8; 2]>,
    permit: Option<(u16, u8)>,
) -> Entry {
    let marks: Vec<_> = CAMPS.iter().map(|camp| flags.contains(camp.flag)).collect();
    let count = marks.iter().filter(|&&heard| heard).count();
    let heading = format!("CALLS {count}/4");
    let mut page = note(Landscape::Lakes { player }, &heading, [""; 4]);
    page.section = Section::Waters(index);
    page.body[0] = match permit {
        Some((steps, balls)) => format!("{steps} STEPS   {balls} BALLS"),
        None if flags.contains(REWARDED) => "MYSTIC WATER RECEIVED".into(),
        None => "FREE SHELTER EAST".into(),
    };
    if index == 0 {
        let lines = if flags.contains(REWARDED) {
            [
                "THE PORTAGE GUIDE",
                "VISIT HIM IN SE BASECAMP",
                "TO REPLAY THE TAPE.",
            ]
        } else if count == CAMPS.len() {
            [
                "ALL FOUR CALLS HEARD!",
                "SEE THE PORTAGE GUIDE",
                "IN SOUTHEAST BASECAMP.",
            ]
        } else if permit.is_none() {
            [
                "SAFARI / NORTH RANGER",
                "500 / CANOE OR SURF",
                "CAMP NOTES CARRY OVER.",
            ]
        } else {
            [
                "FIND THE FOUR CALLS",
                "READ CAMP SIGNS BY THE",
                "STONE RINGS. ANY ORDER.",
            ]
        };
        page.body[1..].clone_from_slice(&lines.map(str::to_owned));
    } else {
        let i = index - 1;
        let stop = &STOPS[i];
        let lines = if marks[i] {
            page.body[1] = format!("{} / {}", CAMPS[i].name, CAMPS[i].species);
            stop.wildlife
        } else {
            page.body[1] = stop.location.into();
            stop.direction
        };
        page.body[2..].clone_from_slice(&lines.map(str::to_owned));
    }
    page.marks = marks;
    page
}

pub(super) fn append_camps(entry: &Entry, lines: &mut Vec<String>) {
    for (camp, heard) in CAMPS.iter().zip(&entry.marks) {
        let call = if *heard { camp.species } else { "UNHEARD" };
        lines.push(format!("{} / {call}", camp.name));
    }
    lines.push("UP/DOWN CAMPS".into());
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use crystal_assets::boundary_calls::{CAMPS, MANIFEST, REWARDED};
    use crystal_core::world::map::TilePosition;

    use super::{Section, page, position};

    #[test]
    fn map_opens_locally_and_tracks_all_six_seams() {
        let home = Section::Waters(0);
        for map in [
            "MnBoundaryWaters",
            "MnPreservePineEntry",
            "MnBoundaryRootBeerCabin",
        ] {
            assert_eq!(Section::first(MANIFEST, map), home);
            assert_eq!(Section::first("northstar-halls-v1", map), Section::Trail);
            assert_eq!(position(map, TilePosition::new(0, 0)), None);
        }
        assert_eq!(Section::first(MANIFEST, "MnBoundaryIntake"), Section::Trail);
        for (map, expected) in [
            ("MnBoundarySafariC00R00", [0, 0]),
            ("MnBoundarySafariC01R00", [64, 0]),
            ("MnBoundarySafariC00R01", [0, 48]),
            ("MnBoundarySafariC01R01", [64, 48]),
            ("MnBoundarySafariC00R02", [0, 96]),
            ("MnBoundarySafariC01R02", [64, 96]),
        ] {
            assert_eq!(Section::first(MANIFEST, map), home);
            assert_eq!(position(map, TilePosition::new(0, 0)), Some(expected));
        }
        assert_eq!(
            position("MnBoundarySafariC01R02", TilePosition::new(63, 15)),
            Some([127, 111])
        );
        assert_eq!(
            position("MnBoundarySafariC01R02", TilePosition::new(63, 16)),
            None
        );
        assert_eq!(home.browse(-1, ""), Some(Section::Waters(4)));
        assert_eq!(Section::Waters(4).browse(1, ""), Some(home));
        assert_eq!(home.next(home, MANIFEST), Section::Trail);
        assert_eq!(Section::Trail.previous(home, MANIFEST), home);
        assert_eq!(home.previous(home, MANIFEST), Section::Detours(0));
    }

    #[test]
    fn every_call_subset_and_guide_receipt_fit_the_lcd() {
        for mask in 0u8..16 {
            let mut flags = BTreeSet::new();
            for (i, camp) in CAMPS.iter().enumerate() {
                if mask & (1 << i) != 0 {
                    flags.insert(camp.flag.into());
                }
            }
            for index in 0..=CAMPS.len() {
                let view = page(&flags, index, Some([61, 82]), Some((500, 30)));
                assert_eq!(view.heading, format!("CALLS {}/4", mask.count_ones()));
                assert_eq!(view.body[0], "500 STEPS   30 BALLS");
                assert!(view.body.iter().all(|s| s.is_ascii() && s.len() <= 25));
                let frame = view.render();
                assert!(frame.chunks_exact(4).all(|pixel| pixel[3] == 255));
                if index > 0 {
                    let camp = &CAMPS[index - 1];
                    assert_eq!(
                        view.body[1].contains(camp.species),
                        flags.contains(camp.flag)
                    );
                }
            }
            let home = page(&flags, 0, None, None);
            assert_eq!(home.body[1].contains("ALL FOUR"), mask == 15);
            if mask == 15 {
                flags.insert(REWARDED.into());
                let done = page(&flags, 0, None, None);
                assert!(done.body[0].contains("MYSTIC WATER"));
                assert_ne!(home.render(), done.render());
            }
        }
    }

    #[test]
    #[ignore = "set CRYSTAL_BOUNDARY_PREVIEW to a fresh PNG path"]
    fn render_four_calls_journal() -> anyhow::Result<()> {
        let output = std::path::PathBuf::from(std::env::var("CRYSTAL_BOUNDARY_PREVIEW")?);
        anyhow::ensure!(!output.try_exists()?, "use a new capture path");
        let flags = BTreeSet::from([CAMPS[0].flag.to_owned(), CAMPS[1].flag.to_owned()]);
        let frame = page(&flags, 3, Some([83, 30]), Some((302, 27))).render();
        let image = image::RgbaImage::from_raw(160, 144, frame).expect("LCD");
        image::imageops::resize(&image, 640, 576, image::imageops::FilterType::Nearest)
            .save(output)?;
        Ok(())
    }
}
