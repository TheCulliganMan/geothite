//! Dry House relief uses the same authored 16-pixel cells as the flat view.
//! Both halves of a display meet at the join of their two native rows.
use serde::Deserialize;

use super::{Kit, Paint, Plan};

const STEEL: Paint = [0.17, 0.24, 0.29];
const RUST: Paint = [0.46, 0.14, 0.06];
const IRON: Paint = [0.06, 0.08, 0.13];
const GOLD: Paint = [0.98, 0.65, 0.21];

#[derive(Deserialize)]
struct Floor {
    name: String,
    rows: Vec<String>,
}

pub(super) fn plan() -> Plan {
    let floor: Floor = serde_json::from_str(include_str!(
        "../../../../../planning/minnesota/towns/soudan-dry-house.json"
    ))
    .expect("Dry House illustration");
    let height = floor.rows.len();
    let width = floor.rows[0].split_ascii_whitespace().count();
    let rows = floor
        .rows
        .iter()
        .enumerate()
        .map(|(y, row)| {
            row.split_ascii_whitespace()
                .enumerate()
                .map(|(x, cell)| match (y, x, cell.starts_with('.')) {
                    (2..=9, 0, _) => "06W",
                    (2..=9, 1, _) => "06.",
                    (2..=9, 14, _) => "07.",
                    (2..=9, 15, _) => "07W",
                    (10.., _, true) => "0b.",
                    (_, _, true) => "00.",
                    (0..=1 | 10.., _, _) => "0aW",
                    _ => "0aD",
                })
                .collect()
        })
        .collect();
    Plan {
        map: floor.name,
        bank: "house".into(),
        width,
        height,
        style: "timber".into(),
        rows,
    }
}

pub(super) fn fixture(k: &mut Kit<'_>, plan: &Plan) -> bool {
    if plan.map != "MnSoudanDryHouse" {
        return false;
    }
    let (x, z) = (k.plot.x, k.plot.z);
    let start = k.mesh.solid.positions.len();
    match (x, z) {
        // Glazed transom and enamel lettering above the cages.
        (_, 0) => {
            k.block([0., 16., 0., 30., 0., 15.87], STEEL);
            k.front([0., 16., 22., 30., 15.9]);
            k.block([0., 16., 30., 30.8, 0., 16.], IRON);
        }
        (_, 1) => {
            k.block([0., 16., 0., 14., 0., 16.], STEEL);
            k.front([0., 16., 14., 22., 0.01]);
            k.block([0., 16., 13.7, 14.2, 0., 15.98], RUST);
        }
        (2..=3 | 6..=9 | 12..=13, 2) => {
            k.block([0., 16., 0., 16., 5., 15.91], IRON);
            k.front([0., 16., 8., 16., 15.96]);
            k.block([0., 16., 16., 17., 4.4, 16.], STEEL);
            if (6..=9).contains(&x) {
                for i in [1., 5., 9., 13.] {
                    k.block([i, i + 0.7, 17., 18., 4.5, 15.8], IRON);
                }
            }
        }
        (2..=3 | 6..=9 | 12..=13, 3) => {
            k.front([0., 16., 0.8, 8., 0.02]);
            k.block([0., 16., 0., 0.8, 0., 15.8], STEEL);
            if (6..=9).contains(&x) {
                for i in [1., 5., 9., 13.] {
                    k.block([i, i + 1.1, 0.8, 1., 1., 15.5], IRON);
                }
            } else {
                // Low benches beneath the drying chains and lamp rack.
                for i in [1., 13.] {
                    k.block([i, i + 1.5, 0.8, 3., 4., 12.], IRON);
                }
                k.block([0., 16., 3., 3.8, 3., 13.], RUST);
                k.block([0., 16., 3.8, 4., 4., 5.], GOLD);
            }
        }
        (2..=3 | 12..=13, 6..=7) => {
            let height = if x < 4 { 5.3 } else { 7.0 };
            k.block([0.1, 15.9, 0., height - 0.9, 0.1, 15.9], STEEL);
            k.block([0., 16., height - 0.9, height, 0., 16.], if x < 4 { IRON } else { RUST });
            k.top(height + 0.03);
            if z == 7 {
                k.block([0.6, 15.4, 1.1, 1.6, 15.91, 16.], GOLD);
            }
        }
        _ => return false,
    }
    k.mesh.solid.uvs[start..].fill(crate::scenery_finish::ATLAS_PAINT_UV);
    true
}
