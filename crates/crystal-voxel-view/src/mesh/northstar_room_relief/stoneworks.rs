//! The engraving room uses the facility bank. The clerk can move behind
//! the order counter and the east aisle continues past the sign-in desk.

use super::{GridGeometry, Kit, Plan, Plot, TerrainMeshData, installation, plans};
use crate::mesh::housewares::{Prop, Suite};

fn source(p: &Plan) -> bool {
    p.map == "MnStCloudStoneWorks" && p.bank == "facility" && (p.width, p.height) == (20, 10)
}

// The floor pass already ran under each occupied position.
pub(super) fn floor(k: &Kit<'_>) -> bool {
    k.plot.role == b'D' && source(&plans()[k.plot.plan])
}

pub(super) fn append(mesh: &mut TerrainMeshData, g: &GridGeometry, plots: &[Plot]) {
    use Suite::{
        BenchTools, Cabinetry, Checkout, Engravers, FieldKit, Florist, Granite, Library, Pantry,
        Pressroom, QuarryShed, Stationery, Study,
    };

    if plots.first().is_none_or(|p| !source(&plans()[p.plan])) {
        return;
    }
    let mut place = |rect, parts: &[Prop]| {
        installation::place(mesh, g, plots, b'D', rect, 0.12, parts);
    };
    let single = |suite, name| Prop::new(suite, name, [0.; 3]);
    for (x, name) in [
        (0, "Sash"), (2, "Rail"), (4, "Arch"), (6, "Arch"), (8, "Rail"), (10, "Sash"),
    ] {
        place([x, 0, 2, 1], &[single(QuarryShed, name)]);
    }
    place([0, 1, 1, 1], &[single(QuarryShed, "Locker")]);
    for (x, suite, item) in [
        (1, BenchTools, "box"),
        (2, BenchTools, "mallet"),
        (3, FieldKit, "rock"),
        (8, BenchTools, "gear"),
        (10, Library, "dispatch"),
        (11, Library, "ledger"),
    ] {
        let cabinet = if x % 2 == 0 { "Counter" } else { "sideboard" };
        place([x, 1, 1, 1], &[
            single(Cabinetry, cabinet),
            Prop::new(suite, item, [0., 10.024, 0.]),
        ]);
    }
    place([9, 1, 1, 1], &[single(QuarryShed, "Locker")]);
    place([0, 2, 2, 2], &[single(QuarryShed, "Lathe")]);
    let table = single(Pressroom, "PressTable");
    let vise = [table, Prop::new(Engravers, "Vise", [0., 10.255, 0.])];
    place([2, 2, 2, 2], &vise);
    place([11, 2, 1, 1], &[single(QuarryShed, "Locker")]);
    place([11, 3, 1, 1], &[single(Cabinetry, "travelChest")]);
    place([0, 4, 1, 1], &[single(Pantry, "farmPail")]);
    place([0, 5, 1, 1], &[single(Florist, "potagave")]);
    for (x, suite, item) in [
        (6, Library, "ledger"),
        (7, Stationery, "quill"),
        (8, Stationery, "bell"),
        (9, Checkout, "Change"),
        (10, Checkout, "Register"),
        (11, Library, "book"),
    ] {
        let rail = if x == 10 { "TillStand" } else { "TillRail" };
        place([x, 4, 1, 1], &[
            single(Checkout, rail),
            Prop::new(suite, item, [0., 10.329, 0.]),
        ]);
    }
    // Retain the unpolished sample at (3,7) and its original south approach.
    place([2, 6, 2, 2], &[single(Granite, "Dyad")]);
    place([10, 6, 2, 2], &[
        Prop::new(Cabinetry, "sideboard", [-8., 0., -8.]),
        Prop::new(Cabinetry, "Counter", [8., 0., -8.]),
        Prop::new(BenchTools, "gear", [-8., 10.024, -8.]),
        Prop::new(Study, "clock", [8., 10.024, -8.]),
        Prop::new(Cabinetry, "walnutDrawers", [-8., 0., 8.]),
        Prop::new(Florist, "potleaf", [8., 0., 8.]),
    ]);
    place([12, 0, 2, 2], &[single(Granite, "Dyad")]);
    place([14, 0, 2, 2], &vise);
    place([16, 0, 2, 2], &[table, Prop::new(Granite, "Case", [0., 10.255, 0.])]);
    place([18, 0, 2, 2], &[
        Prop::new(QuarryShed, "Rail", [0., 0., -8.]),
        Prop::new(Cabinetry, "walnutDrawers", [-8., 0., 8.]),
        Prop::new(Cabinetry, "walnutDrawers", [8., 0., 8.]),
    ]);
    place([14, 4, 2, 2], &[table, Prop::new(Engravers, "Banker", [0., 10.255, 0.])]);
}
