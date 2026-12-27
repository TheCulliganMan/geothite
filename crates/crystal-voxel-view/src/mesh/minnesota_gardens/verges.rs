//! Small stands of wild plants on the exposed side of a verified tree plot.
//! All parts stay within 0.45 cells of the planting point.

use std::f32::consts::TAU;

use bevy::prelude::Vec3;

use super::{CREAM, GOLD, LEAF, Paint, ROSE, SCARLET};
use crate::mesh::{self, SurfaceMeshData};
use crate::minnesota;
use crate::minnesota::habitat::Habitat;

fn rosette(mesh: &mut SurfaceMeshData, root: Vec3, unit: f32, turn: f32) {
    for i in 0..7 {
        let axis = super::radial(turn + TAU * i as f32 / 7.);
        let lift = 0.173 + 0.062 * (i % 3) as f32;
        super::blade(
            mesh,
            root,
            (axis * 0.385 + Vec3::Y * lift) * unit,
            Vec3::Y.cross(axis) * (0.111 * unit),
            [0.084, 0.349, 0.042, 1.],
        );
    }
}

fn flower(mesh: &mut SurfaceMeshData, base: Vec3, unit: f32, angle: f32, petals: Paint) {
    let head = base + Vec3::Y * (unit * 0.90);
    for direction in [Vec3::X, Vec3::NEG_Z, Vec3::NEG_X, Vec3::Z] {
        super::blade(mesh, base, head - base, direction * (0.033 * unit), LEAF);
    }
    for i in 0..9 {
        let axis = super::radial(angle + TAU * i as f32 / 9.);
        super::blade(
            mesh,
            head,
            (axis * 0.284 - Vec3::Y * 0.089) * unit,
            Vec3::Y.cross(axis) * (0.101 * unit),
            petals,
        );
    }
    let disk = if petals == GOLD {
        [0.145, 0.034, 0.008, 1.]
    } else {
        GOLD
    };
    for i in 0..4 {
        let axis = super::radial(angle + TAU * i as f32 / 4.);
        super::blade(
            mesh,
            head,
            (axis * 0.107 + Vec3::Y * 0.067) * unit,
            Vec3::Y.cross(axis) * (0.069 * unit),
            disk,
        );
    }
}

fn berry_canes(mesh: &mut SurfaceMeshData, root: Vec3, unit: f32, turn: f32) {
    for i in 0..5 {
        let axis = super::radial(turn + TAU * i as f32 / 5.);
        let height = 0.487 + (i % 3) as f32 * 0.157;
        let twig = (axis * 0.269 + Vec3::Y * height) * unit;
        let side = Vec3::Y.cross(axis);
        let tip = root + twig;
        for d in [axis, side, -axis, -side] {
            super::blade(
                mesh,
                root,
                twig,
                d * (unit * 0.036),
                [0.426, 0.063, 0.018, 1.],
            );
            super::blade(
                mesh,
                tip,
                (d * 0.090 + Vec3::Y * 0.056) * unit,
                Vec3::Y.cross(d) * (unit * 0.071),
                SCARLET,
            );
        }
        mesh::append_solid_quad(
            mesh,
            [axis, side, -axis, -side]
                .map(|d| (tip + (d * 0.061 + Vec3::Y * 0.034) * unit).to_array()),
            Vec3::Y.to_array(),
            CREAM,
        );
    }
}

pub(super) fn append(
    mesh: &mut SurfaceMeshData,
    map: &str,
    point: [f32; 2],
    root: Vec3,
    unit: f32,
    turn: f32,
    snow_ground: Option<bool>,
) {
    if minnesota::snow_at(snow_ground, map, point) >= 0.5 {
        berry_canes(mesh, root, unit, turn);
        return;
    }
    let area = Habitat::at(map, point);
    if matches!(area, Habitat::Superior | Habitat::Granite) {
        super::spire(mesh, root, unit * 0.95, turn);
        return;
    }
    rosette(mesh, root, unit, turn);
    let petals = match area {
        Habitat::Bluffs | Habitat::Prairie => GOLD,
        Habitat::Fen | Habitat::Lakes | Habitat::Bottomland => ROSE,
        _ => CREAM,
    };
    let axis = super::radial(turn) * (unit * 0.178);
    flower(mesh, root - axis, unit * 0.86, turn, petals);
    flower(mesh, root + axis, unit * 0.63, turn + 0.64, petals);
}
