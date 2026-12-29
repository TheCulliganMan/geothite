//! The trail and field boards sit on opposite sides of the same path.
//! Keep the individual visit positions of the three signed exhibits.

use super::{Gate, Place};
use crate::mesh::housewares::{Prop, Suite};

fn piece(suite: Suite, name: &'static str) -> Prop {
    Prop::new(suite, name, [0.; 3])
}

fn chart(name: &'static str, standing: bool) -> [Prop; 2] {
    [
        piece(Suite::Annex, if standing { "WallChart" } else { "Drafting" }),
        piece(Suite::Watersheds, name),
    ]
}

fn reports(item: &'static str) -> [Prop; 3] {
    [
        piece(Suite::Checkpoints, "Reports"),
        Prop::new(Suite::CrossingDesk, item, [-7., 9.76, 2.928]).turned(0., 0.928),
        Prop::new(Suite::CrossingDesk, "Ledger", [7., 9.76, 2.928]).turned(0., 0.928),
    ]
}

pub(super) fn fittings(gate: Gate, put: &mut Place<'_>) {
    let (west, east) = match gate {
        Gate::Headwaters => ("Cubbies", "Oars"),
        Gate::Forest => ("Archive", "Cubbies"),
        Gate::Cedar => ("Oars", "Cubbies"),
        Gate::Detroit => return,
    };
    for (x, rack) in [(0, west), (8, east)] {
        put(
            b'W',
            [x, 0, 2, 2],
            &[
                piece(Suite::Gatehouse, "SideRoof"),
                piece(Suite::Gatehouse, "TrailLamp"),
                piece(Suite::Watchposts, rack),
            ],
            None,
        );
    }
    let boat = [
        piece(Suite::PortageRack, "Carry"),
        piece(Suite::PortageRack, "Canoe"),
        piece(Suite::PortageRack, "Paddles"),
        piece(Suite::PortageRack, "Rainpack"),
    ];
    let shore = [piece(Suite::Checkpoints, "Shoreline")];
    let notice = [piece(Suite::Checkpoints, "Bulletin")];
    match gate {
        Gate::Headwaters => {
            put(b'W', [0, 8, 2, 2], &chart("Headwaters", true), None);
            put(b'W', [8, 8, 2, 2], &boat, None);
            put(b'D', [2, 10, 2, 2], &chart("HeadwaterRoute", false), None);
            put(b'D', [6, 10, 2, 2], &reports("Gauge"), None);
            put(b'W', [0, 12, 2, 2], &reports("Notes"), None);
            put(b'W', [2, 14, 6, 2], &[piece(Suite::Headwaters, "Headwaters")], None);
        }
        Gate::Forest => {
            put(b'W', [0, 8, 2, 2], &[piece(Suite::Watchposts, "Archive")], None);
            put(b'W', [8, 8, 2, 2], &[piece(Suite::GearLockers, "Reserves")], None);
            put(b'D', [2, 10, 2, 2], &notice, None);
            put(b'D', [6, 10, 2, 2], &reports("Notes"), None);
            put(b'D', [2, 12, 2, 2], &[piece(Suite::Checkpoints, "Bench")], None);
            put(b'W', [2, 14, 6, 2], &[piece(Suite::TallTimber, "Logger")], None);
        }
        Gate::Cedar => {
            put(b'W', [0, 8, 2, 2], &boat, None);
            put(b'W', [8, 8, 2, 2], &[piece(Suite::GearLockers, "Stores")], None);
            put(b'W', [2, 10, 2, 2], &chart("LakePassage", false), None);
            put(b'W', [4, 10, 2, 2], &shore, None);
            put(b'W', [6, 10, 2, 2], &reports("Notes"), None);
        }
        Gate::Detroit => {}
    }
}
