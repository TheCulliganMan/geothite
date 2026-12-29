//! The original drawing and the expanded civic hall can name the same
//! display. Assemble the same mount and object after either source matches.

use bevy::math::{Quat, Vec3};

use super::{Suite, SurfaceMeshData};

#[derive(Clone, Copy)]
pub(in crate::mesh) struct Exhibit {
    pub(in crate::mesh) name: &'static str,
    support: &'static str,
    subject: (Suite, &'static str),
    height: f32,
    scale: f32,
    yaw: f32,
}

impl Exhibit {
    pub(in crate::mesh) fn new(name: &'static str) -> Option<Self> {
        let subject = match name {
            "owletch" => (Suite::Plaques, "Owletch"),
            "pine" => (Suite::Florist, name),
            "gear" => (Suite::BenchTools, name),
            "train" => (Suite::Fairday, name),
            "boat" => (Suite::Outfitter, name),
            "rock" => (Suite::FieldKit, name),
            "cup" | "bowl" => (Suite::Stoneware, name),
            _ => return None,
        };
        let (scale, yaw) = match name {
            "owletch" => (1.551, 0.),
            "pine" => (1.561, 0.),
            "gear" => (1.708, -0.181),
            "boat" => (1.581, -0.237),
            "train" => (1.683, 0.237),
            "rock" => (1.881, 0.116),
            "bowl" => (1.714, 0.148),
            "cup" => (1.923, -0.428),
            _ => return None,
        };
        let (support, height) = match name {
            "pine" | "bowl" | "cup" => ("Rotunda", 12.518),
            "owletch" if Suite::Exhibits.has("Easel") => ("Island", 21.598),
            "owletch" => return None,
            _ => ("Island", 9.424),
        };
        (subject.0.has(subject.1) && Suite::Exhibits.has(support))
            .then_some(Self { name, support, subject, height, scale, yaw })
    }

    pub(in crate::mesh) fn place(self, out: &mut SurfaceMeshData, at: Vec3, unit: Vec3) {
        let Self { name, support, subject: (suite, node), height, scale, yaw } = self;
        Suite::Exhibits.attach(out, support, at, unit, Quat::IDENTITY);
        let plinth = at - Vec3::Z * (1.021 * unit.z);
        if name == "owletch" {
            let shelf = plinth + Vec3::Y * (9.424 * unit.y);
            Suite::Exhibits.attach(out, "Easel", shelf, unit, Quat::IDENTITY);
        }
        let pivot = plinth + Vec3::Y * (height * unit.y);
        suite.attach(out, node, pivot, unit * scale, Quat::from_rotation_y(yaw));
    }
}
