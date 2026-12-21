//! Compact homes use eight movement cells across. Keep the residents, their
//! readable work and the two exit squares at the original addresses.

use super::Plan;

pub(super) fn furnish(name: &str, p: &mut Plan<'_>) {
    if (p.width, p.height) != (8, 8) {
        return;
    }
    match name {
        "MnDriftlessFishingGuruHouse" | "MnRiverValleyFishingGuruHouse"
        | "MnPineCountryFishingGuruHouse" => fishing_cabin(p, name),
        "MnGrandMaraisArtistHouse" => {
            // Leave the easel and the artist's sightline through the window.
            p.paint(0, 0, "displaypaint");
            p.paint(5, 0, "displaycanvas");
            p.paint(6, 4, "displaycanvas");
            p.paint(7, 4, "displayjar");
        }
        "MnGrandMaraisFisherHouse" => {
            p.paint(0, 0, "displayboat");
            p.paint(2, 0, "displayreel");
            p.paint(7, 0, "displaybait");
            p.paint(6, 4, "displayboots");
            p.paint(6, 5, "nets");
        }
        "MnMinneapolisBridgeHome" => {
            // A station clock above the engineer's bench.
            p.paint(0, 0, "railClockLeft");
            p.paint(1, 0, "railClockRight");
            for (x, tile) in ["riverView4x0A", "riverView4x0B", "riverView4x0C", "riverView4x0D"]
                .into_iter()
                .enumerate()
            {
                p.paint(x + 2, 0, tile);
            }
        }
        "MnMinneapolisCedarHome" => {
            p.paint(0, 0, "displaykettle");
            p.paint(1, 0, "woodView4x0A");
            p.paint(2, 0, "woodView4x0B");
            p.paint(3, 0, "woodView4x0C");
            p.paint(4, 0, "woodView4x0D");
            p.paint(5, 0, "displaypie");
        }
        "MnMinneapolisGardenFlat" | "MnMinneapolisGardenersHome" => {
            // Thin the double row of pots into a continuous side aisle.
            p.open(1, 4, "paversEdge");
            p.open(1, 5, "paversEdge");
            p.open(6, 2, "paversShade");
            if name == "MnMinneapolisGardenFlat" {
                p.paint(0, 4, "potiris");
                p.paint(0, 5, "potrose");
                p.paint(7, 3, "potleaf");
            } else {
                p.paint(0, 4, "displayboots");
                p.paint(0, 5, "potleaf");
                p.paint(7, 3, "displaysprouts");
            }
        }
        "MnMinneapolisLakeCabin" => {
            // Replace the chandelier with a paddle rack. The display on
            // the right beside the door remains readable.
            p.paint(1, 0, "canoeRackLeft");
            p.paint(2, 0, "canoeRackRight");
            p.paint(0, 6, "displayboots");
        }
        "MnMinneapolisRiverNaturalist" => {
            p.paint(1, 0, "lakeView2x0A");
            p.paint(2, 0, "lakeView2x0B");
            p.paint(6, 2, "displaycamera");
            p.paint(7, 2, "displaybook");
            p.open(4, 4, "oakBoard");
            p.open(4, 5, "oakJoin");
        }
        _ => {}
    }
}

fn fishing_cabin(p: &mut Plan<'_>, name: &str) {
    // Unfold the old four-cell cabin and its two-cell entry into the unused
    // surround. The workbench, map, gear and photograph remain in place.
    if p.tile(0, 0) != "shadow" || p.tile(7, 7) != "shadow" {
        return;
    }
    let river = name == "MnRiverValleyFishingGuruHouse";
    let pine = name == "MnPineCountryFishingGuruHouse";
    for y in 2..=6 {
        for x in 0..8 {
            if p.tile(x, y) != "shadow" {
                continue;
            }
            if x == 0 && y <= 3 {
                p.paint(x, y, if y == 2 { "pillow" } else { "bedSpread4" });
            } else {
                let board = match (x, y) {
                    (0, _) => "oakWest",
                    (7, 2) => "oakEastShade",
                    (7, _) => "oakEast",
                    (_, 2) => "oakShade",
                    _ if (x + y) % 2 == 0 => "oakJoin",
                    _ => "oakBoard",
                };
                p.open(x, y, board);
            }
        }
    }
    for (x, board) in [
        (0, "oakWestCorner"), (1, "joistsSE"), (4, "joistsSW"),
        (5, "joistsSE"), (6, "joistsSW"), (7, "oakEastCorner"),
    ] {
        p.open(x, 7, board);
    }
    // Retire the old wall seams inside the wider floor.
    for y in 2..=6 {
        for x in 2..=5 {
            let board = match p.tile(x, y) {
                "oakWestShade" | "oakEastShade" => "oakShade",
                "oakWest" | "oakEast" | "oakEastCorner" | "joistsSW" => "oakBoard",
                _ => continue,
            };
            p.paint(x, y, board);
        }
    }
    p.paint(0, 0, "canoeRackLeft");
    p.paint(1, 0, "canoeRackRight");
    p.paint(0, 1, "sideboard");
    p.paint(1, 1, if pine { "displaymitten" } else { "displayboots" });
    p.paint(6, 0, if river { "displayboat" } else { "displayloon" });
    p.paint(7, 0, "lantern");
    p.paint(6, 1, if pine { "displaycamera" } else { "nets" });
    p.paint(7, 1, "travelChest");
    if river {
        p.paint(2, 0, "riverView3x1A");
        p.paint(3, 0, "riverView3x1B");
        p.paint(4, 0, "riverView3x1C");
    }
    let mat = if river {
        ["woventrout3A", "woventrout3B", "woventrout3C", "woventrout3D"]
    } else {
        ["wovenreel2A", "wovenreel2B", "wovenreel2C", "wovenreel2D"]
    };
    if !pine {
        for (i, tile) in mat.into_iter().enumerate() {
            p.paint(5 + i % 2, 4 + i / 2, tile);
        }
    }
}
