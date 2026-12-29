//! The magnetic latch in Grand Marais and the independent gravity drive
//! at Split Rock. The two towers share their rendering path only.
use std::f32::consts::TAU;

use bevy::math::{IVec2, UVec2, Vec2, Vec4};
use crystal_render_api::{VisualWorldFrame, shore_lights::Light};

use crate::mesh::housewares::{Prop, Suite};
use super::super::{GridGeometry, Plan, Plot, TerrainMeshData, installation};

const CLIFF: &str = "MnR11SplitRockLighthouseLantern";
const PIER: &str = "MnGrandMaraisLighthouseLantern";
const NORTHWEST: IVec2 = IVec2::new(12, 8);

#[derive(Clone, Copy)]
struct Optic {
    width: u32,
    span: u32,
    light: Light,
}

impl Optic {
    fn on_map(map: &str) -> Option<Self> {
        match map {
            CLIFF => Some(Self { width: 16, span: 4, light: Light::SplitRock }),
            PIER => Some(Self { width: 14, span: 2, light: Light::GrandMarais }),
            _ => None,
        }
    }

    fn pieces(self) -> Vec<Prop> {
        let part = |name| Prop::new(Suite::Fresnel, name, [0.; 3]);
        if self.span == 2 {
            return vec![part("PierPedestal"), part("PierPrisms"), part("PierCarriage")];
        }
        let pinion = |x| Prop::new(Suite::Fresnel, "Pinion", [x, 0., 11.137]);
        vec![
            part("CliffPedestal"), part("CliffPrisms"), part("CliffCarriage"),
            pinion(-11.137), pinion(11.137),
        ]
    }

    fn rect(self) -> [usize; 4] {
        let span = self.span as usize;
        [NORTHWEST.x as usize / 2, NORTHWEST.y as usize / 2, span, span]
    }
}

pub(super) fn install(
    mesh: &mut TerrainMeshData,
    grid: &GridGeometry,
    plots: &[Plot],
    plan: &Plan,
) {
    let Some(optic) = Optic::on_map(&plan.map) else { return };
    let [x, z, w, h] = optic.rect();
    if (z..z + h).all(|j| (x..x + w).all(|i| plan.cell(i, j) == Some((0x3e, b'L')))) {
        installation::place(mesh, grid, plots, b'L', optic.rect(), 0.13, &optic.pieces());
    }
}

/// World XZ, angular speed and focal height. Positive heights illuminate
/// the room, -1 powers the panel alone and negative heights light the lake.
pub(crate) fn beacon(frame: &VisualWorldFrame, harbor_power: bool, still: bool) -> Vec4 {
    let map = frame.map_id.as_ref();
    if map == "MnGrandMaraisLighthouse" && harbor_power {
        return -Vec4::W;
    }
    let Some(optic) = Optic::on_map(map) else {
        return crate::mesh::shore_lights::signal(frame, harbor_power, still);
    };
    if map == PIER && !harbor_power
        || frame.source_map_size_core_tiles != Some(UVec2::new(optic.width, 14))
        || frame.tile_size.min_element() <= 0.
    {
        return Vec4::ZERO;
    }
    let start = NORTHWEST - frame.grid_origin;
    let end = start + IVec2::splat(2 * optic.span as i32);
    if start.min_element() < 0 || end.cmpgt(frame.grid_size.as_ivec2()).any() {
        return Vec4::ZERO;
    }
    // Source redraws and partial crops must not leave a beam in an empty room.
    let mut seen = 0;
    for t in frame.tiles.iter() {
        let local = IVec2::new(t.column as i32, t.row as i32) - start;
        if local.min_element() < 0 || local.max_element() >= (optic.span * 2) as i32 {
            continue;
        }
        let source = &t.source;
        if source.tileset_id.as_ref() != "lighthouse" || source.metatile_id != 0x3e
            || source.subtile_column != (local.x % 4) as u8
            || source.subtile_row != (local.y % 4) as u8
        {
            return Vec4::ZERO;
        }
        seen += 1;
    }
    if seen != optic.span * optic.span * 4 {
        return Vec4::ZERO;
    }
    let center = Vec2::new(frame.center.x, -frame.center.y)
        + ((start + end).as_vec2() - frame.grid_size.as_vec2()) * 0.5 * frame.tile_size;
    let speed = if still { 0. } else { TAU / optic.light.period() };
    Vec4::new(center.x, center.y, speed, (optic.light.focus() + 0.13) * frame.tile_size.y / 8.)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::SurfaceMeshData;
    use bevy::math::Vec3;

    #[test]
    fn both_optics_fit_their_mount_through_a_full_turn() {
        for (name, count, top) in [(CLIFF, 16, 36.2), (PIER, 4, 19.65)] {
            let optic = Optic::on_map(name).expect("tower");
            assert_eq!(optic.span * optic.span, count);
            let mut mesh = SurfaceMeshData::default();
            for piece in optic.pieces() {
                assert!(piece.ready());
                piece.install(&mut mesh, Vec3::ZERO, Vec3::ONE);
            }
            let r = optic.span as f32 * 8.;
            assert!(mesh.positions.iter().all(|&[x,y,z]|
                x.hypot(z) < r && (0.0..=top + 0.01).contains(&y)
            ));
            let height = mesh.positions.iter().map(|p| p[1]).fold(0., f32::max);
            assert!((height - top).abs() < 0.02);
        }
    }
}
