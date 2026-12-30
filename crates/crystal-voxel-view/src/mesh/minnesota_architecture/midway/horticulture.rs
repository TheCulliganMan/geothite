//! Painted awnings on the four horticulture booths across from the ring.

use std::sync::OnceLock;

use bevy::math::{Quat, Vec3};

use super::{Paint, Structure};
use crate::mesh::housewares;
use crate::model_storage::{include_model, pieces};

pub(in super::super) fn drape(
    stand: &mut Structure<'_>,
    address: [i32; 2],
    accent: Paint,
    snowy: bool,
) -> bool {
    if !matches!(address, [54 | 62 | 70 | 78, 40]) {
        return false;
    }
    static KIT: OnceLock<Option<pieces::Collection>> = OnceLock::new();
    let Some(parts) = KIT.get_or_init(|| {
        pieces::read(include_model!("models/northstar_furnishings/horticulture.glb"), 20_000)
    }) else {
        return false;
    };
    let (Some(frame), Some(canvas), Some(flags), Some(frost)) = (
        parts.get("Frame"), parts.get("Canvas"), parts.get("Flags"), parts.get("Frost"),
    ) else {
        return false;
    };
    let root = Vec3::new(stand.west, 0., stand.south);
    let unit = housewares::unit(stand.grid);
    let hue = Vec3::from_array(accent);
    housewares::place(stand.surface, frame, root, unit, Quat::IDENTITY, false);
    canvas.append_finished(stand.surface, root, unit, Quat::IDENTITY, |_, n, _, _, finish| {
        (hue * (0.82 + 0.16 * n.y), finish)
    });
    flags.append(stand.surface, root, unit, Quat::IDENTITY, |p, _, _, _| {
        let x = p.x / unit.x;
        let free = (x.min(64. - x) - 5.227) / 10.398;
        (hue, [86_742., free.clamp(0., 1.)])
    });
    if snowy {
        housewares::place(stand.surface, frost, root, unit, Quat::IDENTITY, false);
    }
    true
}
