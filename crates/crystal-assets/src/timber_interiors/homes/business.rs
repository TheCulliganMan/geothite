//! Public rooms in the Minneapolis house banks. All placements are art only.
use super::Plan;
use super::urban::wall;

pub(super) fn furnish(name: &str, p: &mut Plan<'_>) {
    let Some(site) = name.strip_prefix("MnMinneapolis") else {
        return;
    };
    let palette = match (site, p.width, p.height) {
        ("GrainExchange", 10, 8) => {
            wall(
                p,
                1,
                &[
                    "mplsMill",
                    "mplsTower",
                    "mplsFalls",
                    "mplsArch",
                    "mplsSkyline",
                    "mplsMill",
                ],
            );
            // Two price boards over the samples and a stone trading floor.
            // The wheat seal, book ledgers and both exit carpets stay put.
            wall(p, 8, &["mplsQuoteUp", "mplsQuoteDown"]);
            for y in 1..7 {
                for x in 0..p.width {
                    let tile = p.tile(x, y);
                    if tile.starts_with("ash") || tile.starts_with("pine")
                        || tile.starts_with("hallmorning") || tile.starts_with("galleryWest")
                        || tile.starts_with("galleryEast")
                    {
                        let slab = match (x, y) {
                            (0, _) => "paversWest",
                            (9, _) => "paversEast",
                            (_, 1) => "paversShade",
                            _ => "pavers",
                        };
                        p.paint(x, y, slab);
                    }
                }
            }
            p.paint(8, 2, "mplsFlour");
            p.paint(9, 2, "displaywheat");
            "mplsMill"
        }
        ("ToolWorkshop", 16, 8) => {
            expanded_floor(p);
            wall(p, 1, &["displaygear", "mplsBike"]);
            wall(
                p,
                4,
                &[
                    "mplsTower",
                    "mplsMill",
                    "mplsArch",
                    "mplsSkyline",
                    "displayboots",
                    "displaygear",
                    "displaymallet",
                    "mplsParcel",
                    "displayjar",
                    "displaylamp",
                    "displaygear",
                    "displayclock",
                ],
            );
            shelf(
                p,
                8,
                &[
                    "planes",
                    "toolsTable",
                    "mixedBooks",
                    "ledger",
                    "sideboard",
                    "books",
                    "planes",
                    "toolsTable",
                ],
            );
            // The gear at (9,4) stays on the first bench. The second
            // bench is a repair station, rather than a repeated gear.
            p.paint(13, 3, "leftBenchgear");
            p.paint(14, 3, "rightBenchmallet");
            p.paint(13, 4, "leftApronmallet");
            p.paint(14, 4, "rightApronboots");
            "mplsMill"
        }
        ("BoatHouse", 12, 8) => {
            expanded_floor(p);
            wall(p, 1, &["canoeRackLeft", "canoeRackRight"]);
            wall(p, 8, &["mplsMill", "mplsFalls", "mplsArch", "mplsSkyline"]);
            p.paint(0, 6, "displayboots");
            p.paint(11, 6, "displayreel");
            "mplsLakes"
        }
        ("CouriersDesk", 12, 8) => {
            expanded_floor(p);
            wall(p, 1, &["mplsBike", "mplsMailbox"]);
            wall(
                p,
                8,
                &["displaystamp", "mplsParcel", "displayletters", "mplsKeys"],
            );
            shelf(p, 8, &["paper", "mixedBooks", "mplsParcel", "mplsParcel"]);
            p.paint(3, 3, "leftBenchlog");
            p.paint(4, 3, "rightBenchstamp");
            p.paint(11, 6, "mplsParcel");
            "mplsCedar"
        }
        ("ArrivalInfo", 12, 8) => {
            expanded_floor(p);
            wall(p, 1, &["mplsBike", "mplsPrint"]);
            wall(
                p,
                8,
                &[
                    "displaymap",
                    "railClockLeft",
                    "railClockRight",
                    "displaytrain",
                ],
            );
            shelf(p, 8, &["paper", "mixedBooks", "books", "ledger"]);
            // Keep the route board at the original reading position.
            for (i, (a, b)) in [
                ("displayticket", "displayclock"),
                ("paper", "books"),
                ("displaymap", "displaytrain"),
                ("sideboard", "mixedBooks"),
            ]
            .into_iter()
            .enumerate()
            {
                p.paint(8, 2 + i, a);
                p.paint(11, 2 + i, b);
            }
            "mplsLakes"
        }
        ("Bookbinder", 8, 8) => {
            wall(p, 1, &["mplsShears", "mplsPrint"]);
            p.paint(0, 2, "displaythread");
            p.paint(6, 4, "displaystack");
            "mplsCedar"
        }
        ("PrintShop", 8, 8) => {
            wall(p, 1, &["mplsPrint", "mplsSkyline"]);
            p.paint(6, 2, "displaystack");
            p.paint(7, 2, "displayquill");
            "mplsMill"
        }
        ("ArtsStudio", 8, 8) => {
            wall(p, 1, &["mplsPrint", "mplsArch"]);
            p.paint(1, 2, "displaypaint");
            p.paint(5, 4, "displayjar");
            "mplsCedar"
        }
        ("PatternStudio", 8, 8) => {
            wall(
                p,
                1,
                &[
                    "mplsShears",
                    "displaythread",
                    "mplsSash",
                    "mplsTower",
                    "displayloom",
                ],
            );
            p.paint(6, 0, "displaycloth");
            p.paint(7, 0, "displaythread");
            shelf(p, 6, &["loom", "spools"]);
            "mplsGarden"
        }
        ("Greenhouse", 8, 8) => {
            wall(
                p,
                3,
                &[
                    "mplsSash",
                    "mplsSash",
                    "mplsSkyline",
                    "mplsSash",
                    "mplsSash",
                ],
            );
            p.paint(0, 4, "potrose");
            p.paint(7, 3, "potiris");
            "mplsGarden"
        }
        ("CommunityKitchen", 8, 8) => {
            wall(
                p,
                1,
                &[
                    "mplsMill",
                    "mplsTower",
                    "mplsSkyline",
                    "mplsSash",
                    "mplsFlour",
                    "displaybread",
                ],
            );
            p.paint(0, 2, "displayfruit");
            p.paint(0, 6, "displaybowl");
            p.paint(0, 7, "flourBin");
            "mplsCedar"
        }
        ("CommunityLibrary", 12, 10) => {
            wall(
                p,
                1,
                &[
                    "mplsPrint",
                    "displaystack",
                    "mplsMill",
                    "mplsFalls",
                    "mplsArch",
                    "mplsSkyline",
                    "displaybook",
                    "mplsSash",
                ],
            );
            p.paint(4, 2, "displaymap");
            p.paint(10, 4, "displayquill");
            "mplsLakes"
        }
        ("FieldClub", 12, 10) => {
            wall(p, 10, &["mplsSash", "displaycamera"]);
            p.paint(10, 2, "displaytent");
            p.paint(11, 2, "displayboots");
            "mplsGarden"
        }
        ("MusicRoom", 12, 14) => {
            wall(p, 2, &["mplsNote", "mplsSkyline"]);
            wall(p, 8, &["mplsTower", "mplsNote"]);
            "mplsCedar"
        }
        ("CornerHome", 20, 14) => {
            // The installed CornerHome is an arcade. Preserve the machine
            // faces, coin and prize clerks, and the CORNER marquee.
            wall(p, 0, &["mplsCrown", "displayprize"]);
            wall(p, 4, &["mplsSkyline", "mplsTower"]);
            wall(p, 12, &["mplsArch", "mplsSkyline"]);
            wall(p, 16, &["displayprize", "mplsCrown"]);
            "mplsCedar"
        }
        _ => return,
    };
    p.palette(palette);
}

fn shelf(p: &mut Plan<'_>, x: usize, tiles: &[&'static str]) {
    for (i, &tile) in tiles.iter().enumerate() {
        p.paint(x + i, 1, tile);
    }
}

// Four legacy layouts were expanded by repeating the old south rail
// through the middle of the room. Retain one complete rug at the left,
// all bench faces and both exit cells. Finish the new outside perimeter.
fn expanded_floor(p: &mut Plan<'_>) {
    for y in 2..8 {
        for x in 0..p.width {
            let tile = p.tile(x, y);
            if (x < 2 && y < 4)
                || !(tile.starts_with("woven")
                    || tile.starts_with("ash")
                    || tile.starts_with("pine")
                    || tile.starts_with("herringbone")
                    || matches!(tile, "joistsSW" | "joistsSE" | "hallRail" | "oakWest" | "oakEast"))
            {
                continue;
            }
            let board = match (x, y) {
                (0, 7) => "oakWestCorner",
                (_, 7) if x + 1 == p.width => "oakEastCorner",
                (_, 7) if x % 2 == 0 => "joistsSW",
                (_, 7) => "joistsSE",
                (0, _) => "oakWest",
                (_, _) if x + 1 == p.width => "oakEast",
                (_, 2) => "oakShade",
                _ if (x + y) % 2 == 0 => "oakBoard",
                _ => "oakJoin",
            };
            p.paint(x, y, board);
        }
    }
}
