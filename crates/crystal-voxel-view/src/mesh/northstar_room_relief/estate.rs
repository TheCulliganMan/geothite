//! The contents of the illustrated Aldercrest furniture, in local
//! two-square bays. Model every part inside its existing solid footprint.

use bevy::math::{Quat, Vec3};

use super::{Kit, Paint, signature, stacks};
use crate::mesh::housewares::{self, Suite};

const EBONY: Paint = [0.075, 0.025, 0.04];
const WALNUT: Paint = [0.232, 0.074, 0.037];
const VENEER: Paint = [0.428, 0.151, 0.065];
const BRASS: Paint = [0.84, 0.441, 0.104];
const GOLD: Paint = [0.97, 0.668, 0.255];
const IVORY: Paint = [0.92, 0.807, 0.584];
const VELVET: Paint = [0.32, 0.019, 0.057];
const PETROL: Paint = [0.023, 0.172, 0.174];

fn cushion(k: &mut Kit<'_>, [l, r, y, z, d]: [f32; 5], cloth: Paint) {
    k.block([l, r, y, y + 1.65, z, d], cloth);
    k.block(
        [l + 0.18, r - 0.18, y + 1.65, y + 1.98, z + 0.18, d - 0.18],
        cloth,
    );
    k.block([l, r, y + 0.67, y + 0.82, d, d + 0.045], GOLD);
}

fn bed(k: &mut Kit<'_>, west: bool) {
    let velvet = if west { PETROL } else { VELVET };
    let quilt = if west {
        [0.028, 0.38, 0.4]
    } else {
        [0.58, 0.041, 0.104]
    };
    k.block([1., 15., 2., 4.6, 0.7, 15.3], WALNUT);
    k.block([1., 15., 4.6, 5., 0.7, 15.3], BRASS);
    k.block([1.4, 14.6, 5., 7.6, 1., 15.], IVORY);
    // Tall scalloped headboard, shallow footboard, turned corner posts.
    for (z, h) in [(0.68, 17.), (14.8, 8.)] {
        k.block([1., 15., 2.3, h, z, z + 0.6], WALNUT);
        k.block([1.4, 14.6, h, h + 0.68, z, z + 0.66], BRASS);
        for x in [1., 15.] {
            k.ring(
                [x, z + 0.3],
                &[
                    (0.72, 0., EBONY),
                    (0.72, 2., BRASS),
                    (0.48, 2.6, WALNUT),
                    (0.56, h, WALNUT),
                    (0.79, h + 0.5, BRASS),
                    (0.38, h + 1.3, WALNUT),
                    (0.83, h + 2., GOLD),
                    (0.62, h + 2.74, BRASS),
                    (0., h + 3.24, BRASS),
                ],
            );
        }
    }
    k.block([2., 14., 8., 16.3, 1.28, 1.58], velvet);
    for x in [4., 6., 8., 10., 12.] {
        let h = 19.1 - (x - 8_f32).abs() * 0.31;
        k.block([x - 1., x + 1., 17.65, h, 0.72, 1.22], VENEER);
        for y in [11.7, 14.5] {
            k.block([x - 0.14, x + 0.14, y, y + 0.36, 1.58, 1.7], BRASS);
        }
    }
    for l in [2., 8.2] {
        cushion(k, [l, l + 5.8, 7.6, 1.7, 4.84], IVORY);
    }
    k.block([1.1, 14.9, 5.8, 8.4, 5., 14.8], velvet);
    k.block([1.25, 14.75, 8.4, 8.67, 5., 6.25], IVORY);
    for i in 0..5 {
        for j in 0..3 {
            let x = 2.8 + i as f32 * 2.6;
            let z = 7.72 + j as f32 * 2.56;
            let color = if (i + j) % 2 == 0 { quilt } else { GOLD };
            k.face(
                [
                    [x, 8.44, z - 1.16],
                    [x - 1.18, 8.44, z],
                    [x, 8.44, z + 1.16],
                    [x + 1.18, 8.44, z],
                ],
                color,
            );
            k.block([x - 0.26, x + 0.26, 8.45, 8.5, z - 0.26, z + 0.26], IVORY);
        }
    }
}

pub(super) fn upholstery(k: &mut Kit<'_>, gallery: bool) {
    if gallery && k.plot.z == 10 {
        bed(k, k.plot.x == 2);
        return;
    }
    // The long parlor settee opens east. The upstairs sofa faces north.
    let side = if gallery {
        stacks::Aisle::North
    } else {
        stacks::Aisle::East
    };
    let cloth = if gallery { VELVET } else { PETROL };
    let mut part = |mut b: [f32; 6], c| {
        // Leave the end seat accessible from the gap by the tea table.
        b[4] *= 0.75;
        b[5] *= 0.75;
        side.block(k, b, c);
    };
    for x in [1.7, 13.4] {
        for z in [2.9, 12.1] {
            part([x, x + 0.9, 0., 3.1, z, z + 0.9], WALNUT);
            part([x, x + 0.9, 0.35, 0.86, z, z + 0.9], BRASS);
        }
    }
    part([0.65, 15.35, 2.8, 4.3, 1., 14.35], WALNUT);
    part([0.7, 15.3, 4.3, 4.65, 1.1, 14.33], BRASS);
    part([0.95, 15.05, 4.65, 15., 1.5, 3.7], WALNUT);
    part([1.45, 14.55, 6.6, 14.5, 3.7, 5.15], cloth);
    part([0.75, 15.25, 15., 15.56, 1.3, 3.86], BRASS);
    for x in [1.5, 8.1] {
        part([x, x + 6.4, 4.65, 7., 4., 14.3], cloth);
        part([x, x + 6.4, 6.1, 6.32, 14.3, 14.42], GOLD);
    }
    for x in [0.55, 13.95] {
        part([x, x + 1.5, 4.65, 9.2, 3.65, 13.9], WALNUT);
        part([x - 0.14, x + 1.64, 9.2, 10.12, 3.5, 14.14], cloth);
    }
    for i in 0..5 {
        let x = 3. + 2.4 * i as f32;
        for y in [9.1, 12.3] {
            part([x, x + 0.33, y, y + 0.4, 5.15, 5.25], BRASS);
        }
    }
}

fn prop(k: &mut Kit<'_>, suite: Suite, name: &str, x: f32, z: f32, turn: f32) {
    let at = Vec3::from_array(k.point([x, 10.5, z]));
    let scale = housewares::unit(k.grid) * 0.88;
    suite.attach(
        &mut k.mesh.solid,
        name,
        at,
        scale,
        Quat::from_rotation_y(turn),
    );
}

pub(super) fn cabinet(k: &mut Kit<'_>, map: &str) {
    use Suite::{Fairday, Florist, Library, Outfitter, Sewing, Stationery, Stoneware, Study};

    let address = (map, k.plot.x, k.plot.z);
    if matches!(
        address,
        ("MnDuluthManorHall", 2, 4) | ("MnDuluthManorGallery", 6, 2)
    ) {
        stacks::case(k, stacks::Aisle::South, 18.);
        return;
    }
    if address == ("MnDuluthManorHall", 4, 16) {
        // A small round occasional table with a turned column. The near
        // side is open for knees, and the book is within the reader's reach.
        k.ring(
            [9.2, 9.],
            &[
                (4.6, 0., WALNUT),
                (4.6, 0.65, VENEER),
                (4.1, 0.96, GOLD),
                (2., 1.8, WALNUT),
                (1., 3.1, VENEER),
                (1.25, 4.3, BRASS),
                (0.85, 5.5, VENEER),
                (2.5, 6.45, WALNUT),
                (5.85, 6.58, WALNUT),
                (6.1, 7.28, GOLD),
                (5.9, 7.7, VENEER),
                (0., 7.7, VENEER),
            ],
        );
        let at = Vec3::from_array(k.point([9.3, 7.7, 9.]));
        let unit = housewares::unit(k.grid);
        for (suite, node, dx, dz, yaw) in [
            (Library, "book", -3.65, 1.35, 0.23),
            (Stoneware, "cup", 4.3, -1.75, -0.35),
        ] {
            let center = at + Vec3::new(dx, 0., dz) * unit;
            suite.attach(
                &mut k.mesh.solid,
                node,
                center,
                unit * 0.7,
                Quat::from_rotation_y(yaw),
            );
        }
        return;
    }
    // Group the contents on the same table as the corresponding drawings.
    // The old cabinet's closed side might be right up against another unit.
    let turn = match address {
        ("MnDuluthManorHall", 22, 2) | ("MnDuluthManorAttic", 22, 6) => stacks::Aisle::West,
        ("MnDuluthManorGallery", 2, 14 | 16) => stacks::Aisle::East,
        (_, _, 16) => stacks::Aisle::North,
        _ => stacks::Aisle::South,
    };
    if signature::cabinet(k) {
        return;
    }
    for x in [1., 13.9] {
        for z in [1., 13.9] {
            k.block([x, x + 1.1, 0., 2., z, z + 1.1], WALNUT);
        }
    }
    k.block([0.66, 15.34, 1.7, 9.56, 0.75, 15.25], WALNUT);
    for x in [1.16, 8.16] {
        for y in [2.15, 5.74] {
            turn.block(k, [x, x + 6.68, y, y + 3.22, 15.25, 15.45], VENEER);
            turn.block(
                k,
                [x + 2.47, x + 4.21, y + 1.45, y + 1.87, 15.45, 15.78],
                GOLD,
            );
        }
    }
    k.block([0.46, 15.54, 9.56, 9.86, 0.47, 15.53], BRASS);
    super::cap(k, 9.86, 10.5, [0.25, 15.75, 0.25, 15.75]);
    let (left, right) = match address {
        ("MnDuluthManorHall", 22, 2) => ((Stoneware, "bowl"), (Stoneware, "pitcher")),
        ("MnDuluthManorHall", 22, 4) => ((Outfitter, "boat"), (Stationery, "bell")),
        ("MnDuluthManorHall", 2, 10) => ((Stationery, "bell"), (Library, "ledger")),
        ("MnDuluthManorHall", 22, 16) => ((Stoneware, "cup"), (Stoneware, "bowl")),
        ("MnDuluthManorGallery", 14, 8) => ((Stationery, "bell"), (Outfitter, "boat")),
        ("MnDuluthManorGallery", 22, 14) => ((Sewing, "loom"), (Sewing, "thread")),
        ("MnDuluthManorAttic", 18, 2) => ((Fairday, "train"), (Stationery, "bell")),
        ("MnDuluthManorAttic", 22, 6) => ((Library, "book"), (Study, "lamp")),
        ("MnDuluthManorAttic", 20, 12) => ((Outfitter, "boat"), (Fairday, "train")),
        ("MnDuluthManorAttic", 2, 16) => ((Library, "stack"), (Outfitter, "boat")),
        _ => ((Florist, "potleaf"), (Library, "book")),
    };
    prop(k, left.0, left.1, 4.33, 7., 0.17);
    prop(k, right.0, right.1, 11.65, 9., -0.16);
}
