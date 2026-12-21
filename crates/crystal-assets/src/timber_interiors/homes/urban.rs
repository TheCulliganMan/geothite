//! Minneapolis homes. Windows face the mill district, the river or a planted
//! courtyard. Keep paper, tools and other readable props at their addresses.
use super::Plan;

pub(super) fn furnish(name: &str, p: &mut Plan<'_>) {
    let Some(home) = name.strip_prefix("MnMinneapolis") else {
        return;
    };
    if p.height != 8 {
        return;
    }
    let palette = match (home, p.width) {
        ("BridgeHome", 8) => {
            wall(p, 0, &["railClockLeft", "railClockRight"]);
            wall(p, 2, &["mplsMill", "mplsFalls", "mplsArch", "mplsSkyline"]);
            "mplsLakes"
        }
        ("CedarHome", 8) => {
            wall(
                p,
                0,
                &[
                    "displaykettle",
                    "mplsSash",
                    "mplsSkyline",
                    "mplsSash",
                    "mplsBike",
                    "displaypie",
                ],
            );
            "mplsCedar"
        }
        ("GardenFlat" | "GardenersHome", 8) => {
            // Thin the double row of pots into a continuous side aisle.
            p.open(1, 4, "paversEdge");
            p.open(1, 5, "paversEdge");
            p.open(6, 2, "paversShade");
            if home == "GardenFlat" {
                p.paint(0, 0, "mplsMailbox");
                wall(
                    p,
                    2,
                    &[
                        "mplsKeys",
                        "mplsSash",
                        "mplsSkyline",
                        "mplsSash",
                        "displayrose",
                        "mplsSash",
                    ],
                );
                p.paint(0, 4, "pillow");
                p.paint(0, 5, "bedSpread2");
                p.paint(7, 3, "potleaf");
                p.paint(4, 4, "leftBenchpie");
                p.paint(5, 4, "rightBenchmug");
            } else {
                wall(
                    p,
                    3,
                    &["mplsSash", "mplsSash", "mplsTower", "mplsSash", "mplsSash"],
                );
                p.paint(0, 4, "displayboots");
                p.paint(0, 5, "potleaf");
                p.paint(7, 3, "displaysprouts");
            }
            "mplsGarden"
        }
        ("LakeCabin", 8) => {
            wall(p, 0, &["mplsPrint", "canoeRackLeft", "canoeRackRight"]);
            p.paint(0, 6, "displayboots");
            // Retain the loon rug by the window, clear its repeated copy.
            boards(p, 4, 4, 2, 2);
            "mplsLakes"
        }
        ("RiverNaturalist", 8) => {
            wall(p, 1, &["mplsArch", "mplsFalls"]);
            p.paint(6, 2, "displaycamera");
            p.paint(7, 2, "displaybook");
            p.open(4, 4, "oakBoard");
            p.open(4, 5, "oakJoin");
            "mplsGarden"
        }
        ("DispatcherHouse", 10) => {
            wall(p, 1, &["mplsTower", "mplsMill", "mplsArch", "mplsSkyline"]);
            "mplsMill"
        }
        ("CooperativeFlat", 10) => {
            apartment(p, ["mplsSash", "mplsTower", "mplsSash", "mplsSash"]);
            p.paint(6, 6, "oakBoard");
            p.paint(6, 7, "joistsSW");
            "mplsGarden"
        }
        ("ToolFlat", 10) => {
            apartment(p, ["mplsSkyline", "mplsArch", "mplsMill", "mplsBike"]);
            boards(p, 6, 4, 1, 2);
            "mplsMill"
        }
        ("MillForemanHome", 10) => {
            wall(p, 1, &["mplsPrint", "displayclock"]);
            wall(p, 4, &["mplsTower", "mplsMill", "mplsFalls", "mplsArch"]);
            boards(p, 6, 4, 1, 2);
            "mplsMill"
        }
        ("AnglerHome", 10) => {
            wall(p, 1, &["displaybait", "mplsPrint"]);
            boards(p, 4, 2, 2, 2);
            "mplsLakes"
        }
        ("MillWorkersHouse", 12) => {
            wall(p, 1, &["mplsKeys", "mplsBike"]);
            wall(p, 4, &["mplsMill", "mplsTower", "mplsSkyline", "mplsMill"]);
            boards(p, 8, 2, 2, 2);
            "mplsMill"
        }
        ("NortheastHome", 12) => {
            wall(p, 1, &["mplsBike", "mplsPrint"]);
            wall(
                p,
                4,
                &["mplsSkyline", "mplsTower", "mplsSkyline", "mplsSash"],
            );
            boards(p, 4, 6, 2, 1);
            p.paint(4, 7, "joistsSW");
            p.paint(5, 7, "joistsSE");
            "mplsCedar"
        }
        ("RiverFamilyHome", 12) => {
            wall(p, 1, &["mplsPrint", "displaypaddle"]);
            wall(p, 8, &["mplsMill", "mplsFalls", "mplsArch", "mplsSkyline"]);
            boards(p, 6, 4, 2, 2);
            "mplsLakes"
        }
        _ => return,
    };
    p.palette(palette);
    // Legacy room extensions reused the old bottom and side borders in
    // the middle of walkable floor. Only replace those interior seams.
    for y in 2..7 {
        for x in 1..p.width - 1 {
            if matches!(
                p.tile(x, y),
                "joistsSW" | "joistsSE" | "oakWest" | "oakEast" | "ashSouth" | "herringboneSouth"
            ) {
                boards(p, x, y, 1, 1);
            }
        }
    }
}

fn apartment(p: &mut Plan<'_>, panes: [&'static str; 4]) {
    wall(p, 1, &["mplsMailbox", "mplsKeys"]);
    wall(p, 4, &panes);
}

pub(super) fn wall(p: &mut Plan<'_>, start: usize, tiles: &[&'static str]) {
    for (offset, &tile) in tiles.iter().enumerate() {
        p.paint(start + offset, 0, tile);
    }
}

fn boards(p: &mut Plan<'_>, left: usize, top: usize, width: usize, height: usize) {
    for y in top..top + height {
        for x in left..left + width {
            let board = if y == 2 {
                "oakShade"
            } else if (x + y) % 2 == 0 {
                "oakBoard"
            } else {
                "oakJoin"
            };
            p.paint(x, y, board);
        }
    }
}
