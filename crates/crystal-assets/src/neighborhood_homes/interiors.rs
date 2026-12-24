//! Winona and Rochester houses. Each uses a four-row private sheet whose
//! width is unchanged when the installed residential aisles are opened.

use super::super::street_homes::Layout;

pub(super) fn layout(map: &str) -> Layout {
    plan(map).expect("each neighborhood door has a room plan")
}

/// Match the same installed floor plan before painting its furniture.
pub(crate) fn template(map: &str, width: usize, blocks: &[u16]) -> Option<&'static str> {
    let room = plan(map)?;
    (room.blocks == blocks && blocks.len() == width * 4).then_some(room.template)
}

// The southern 0x0b holds both carpet cells on its bottom edge. Its upper
// pair stays clear for the arrival and for stepping sideways after entering.
#[rustfmt::skip]
fn plan(map: &str) -> Option<Layout> {
    Some(match map {
        "MnWinonaNetHouse" => Layout {
            template: "MnMinneapolisBoatHouse",
            blocks: &[
                0x04, 0x04, 0x05, 0x1d, 0x04, 0x04,
                0x01, 0x02, 0x44, 0x44, 0x44, 0x07,
                0x0c, 0x0d, 0x44, 0x0f, 0x44, 0x07,
                0x06, 0x0b, 0x44, 0x44, 0x44, 0x07,
            ],
            resident: (3, 3),
            facing: "LEFT",
        },
        "MnWinonaQuiltHouse" => Layout {
            template: "MnStPaulFairCraftHouse",
            blocks: &[
                0x04, 0x05, 0x1d, 0x04, 0x04, 0x04,
                0x06, 0x44, 0x44, 0x44, 0x01, 0x02,
                0x42, 0x44, 0x44, 0x44, 0x0c, 0x0d,
                0x06, 0x0b, 0x44, 0x44, 0x44, 0x07,
            ],
            resident: (8, 4),
            facing: "RIGHT",
        },
        "MnWinonaBirdHouse" => Layout {
            template: "MnMinneapolisGardenFlat",
            blocks: &[
                0x0e, 0x32, 0x16, 0x41,
                0x30, 0x42, 0x42, 0x07,
                0x2c, 0x42, 0x2e, 0x07,
                0x06, 0x0b, 0x43, 0x44,
            ],
            resident: (5, 2),
            facing: "UP",
        },
        "MnRochesterTeaHouse" => Layout {
            template: "MnMinneapolisRiverNaturalist",
            blocks: &[
                0x04, 0x05, 0x29, 0x04,
                0x30, 0x41, 0x42, 0x1f,
                0x0f, 0x42, 0x2c, 0x31,
                0x06, 0x0b, 0x44, 0x07,
            ],
            resident: (3, 4),
            facing: "RIGHT",
        },
        "MnRochesterCameraHouse" => Layout {
            template: "MnMinneapolisBookbinder",
            blocks: &[
                0x04, 0x05, 0x05, 0x1a,
                0x41, 0x45, 0x0f, 0x07,
                0x43, 0x2d, 0x45, 0x07,
                0x06, 0x0b, 0x47, 0x07,
            ],
            resident: (4, 4),
            facing: "LEFT",
        },
        "MnRochesterBikeHouse" => Layout {
            template: "MnMinneapolisCouriersDesk",
            blocks: &[
                0x04, 0x1e, 0x05, 0x1d, 0x04, 0x04,
                0x42, 0x44, 0x44, 0x01, 0x02, 0x07,
                0x06, 0x0f, 0x44, 0x0c, 0x0d, 0x44,
                0x06, 0x0b, 0x44, 0x44, 0x44, 0x44,
            ],
            resident: (6, 4),
            facing: "RIGHT",
        },
        _ => return None,
    })
}
