//! Tiny field effects keyed to the action the script actually selected.

use image::{Rgba, RgbaImage};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Mark {
    rows: [u8; 8],
    ink: [u8; 3],
}

pub(super) fn action(label: &str) -> Option<Mark> {
    let part = label.strip_prefix("MnAssist")?.strip_suffix("Text")?;
    let role = ["Bank", "Ladder", "Cell", "Rope"]
        .iter()
        .find_map(|scene| part.strip_prefix(scene))?;
    let (rows, ink) = match role {
        "Grass" => (
            [0x03, 0x1f, 0x3d, 0x7b, 0x77, 0x2e, 0x50, 0x80],
            [122, 235, 85],
        ),
        "Fire" => (
            [0x08, 0x0c, 0x1c, 0x3a, 0x7e, 0x76, 0x66, 0x3c],
            [255, 109, 41],
        ),
        "Water" => (
            [0x08, 0x18, 0x18, 0x3c, 0x7e, 0x5e, 0x6e, 0x3c],
            [69, 195, 255],
        ),
        "Call" => (
            [0x0f, 0x0f, 0x09, 0x09, 0x0f, 0x39, 0x78, 0x30],
            [255, 235, 169],
        ),
        "Electric" => (
            [0x0e, 0x1c, 0x38, 0x7e, 0x3c, 0x18, 0x30, 0x20],
            [255, 211, 56],
        ),
        "Ice" => (
            [0x18, 0x5a, 0x3c, 0xff, 0xff, 0x3c, 0x5a, 0x18],
            [158, 245, 255],
        ),
        "Bug" => (
            [0x42, 0x24, 0x99, 0xff, 0x7e, 0xff, 0x99, 0x18],
            [202, 231, 87],
        ),
        "Rock" => (
            [0x00, 0x1c, 0x3e, 0x6f, 0xdb, 0xb7, 0xfe, 0x00],
            [231, 183, 114],
        ),
        "Ground" => (
            [0x00, 0x08, 0x1c, 0x36, 0x63, 0x00, 0xff, 0x00],
            [236, 146, 78],
        ),
        "Steel" => (
            [0x3c, 0x7e, 0xe7, 0xc3, 0xc3, 0xe7, 0x7e, 0x3c],
            [179, 210, 236],
        ),
        "Dark" => (
            [0x1c, 0x38, 0x70, 0x70, 0x72, 0x7e, 0x3c, 0x00],
            [174, 144, 227],
        ),
        "Poison" => (
            [0x30, 0x48, 0x30, 0x06, 0x69, 0x96, 0x90, 0x60],
            [219, 115, 239],
        ),
        "Psychic" => (
            [0x3c, 0x42, 0x99, 0xa5, 0x9d, 0x41, 0x3e, 0x00],
            [255, 140, 192],
        ),
        "Dragon" => (
            [0x41, 0x63, 0x77, 0x3e, 0x1c, 0x36, 0x22, 0x00],
            [157, 141, 255],
        ),
        "Ghost" => (
            [0x3c, 0x7e, 0xff, 0x99, 0xff, 0xff, 0xdb, 0x81],
            [194, 161, 255],
        ),
        "Fairy" => (
            [0x18, 0x18, 0x3c, 0xe7, 0xe7, 0x3c, 0x18, 0x18],
            [255, 162, 207],
        ),
        _ => return None,
    };
    Some(Mark { rows, ink })
}

impl Mark {
    pub(super) fn draw(self) -> RgbaImage {
        let mut art = RgbaImage::new(26, 14);
        let [r, g, b] = self.ink;
        for outline in [true, false] {
            for (y, row) in self.rows.into_iter().enumerate() {
                for x in 0..8 {
                    if row & (0x80 >> x) == 0 {
                        continue;
                    }
                    let (x, y) = (x + 9, y as u32 + 2);
                    if outline {
                        for (i, j) in [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)] {
                            art.put_pixel(i, j, Rgba([36, 22, 48, 237]));
                        }
                    } else {
                        art.put_pixel(x, y, Rgba([r, g, b, 255]));
                    }
                }
            }
        }
        for (x, y) in [(3, 9), (22, 5)] {
            for (i, j) in [(x - 2, y), (x + 2, y), (x, y - 2), (x, y + 2)] {
                art.put_pixel(i, j, Rgba([r, g, b, 255]));
            }
            for (i, j) in [(x, y), (x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)] {
                art.put_pixel(i, j, Rgba([255, 255, 233, 255]));
            }
        }
        art
    }
}

#[test]
fn every_authored_assist_has_its_own_signal() {
    let story: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../../../planning/minnesota/story.json"
    ))
    .expect("authored story");
    let mut actions = std::collections::BTreeSet::new();
    for room in story["beacon_dialogue"]
        .as_object()
        .expect("Beacon dialogue")
        .values()
    {
        for label in room.as_object().expect("dialogue labels").keys() {
            if !label.starts_with("MnAssist") {
                continue;
            }
            if ["AskText", "ChooseText", "AloneText", "RestText"]
                .iter()
                .any(|s| label.ends_with(s))
            {
                assert!(action(label).is_none());
            } else {
                actions.insert(
                    action(label)
                        .unwrap_or_else(|| panic!("no signal for {label}"))
                        .draw()
                        .into_raw(),
                );
            }
        }
    }
    assert_eq!(actions.len(), 16);
}
