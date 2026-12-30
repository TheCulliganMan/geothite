//! Fixed apparatus is merged into the room. Only the two axle meshes
//! carry radial offsets for the common shadow, prepass and color vertex path.
use std::f32::consts::FRAC_PI_2;
use std::sync::OnceLock;

use bevy::math::{Quat, Vec3};

use super::{Machine, SOURCE_TILE_HEIGHT};
use crate::model_storage::{include_model, pieces};
use crate::scenery_finish::{ATLAS_LIGHT_UV, rotor};

fn model(name: &str) -> Option<&'static pieces::Piece> {
    static CONTROLS: OnceLock<Option<pieces::Collection>> = OnceLock::new();
    static FLOORS: OnceLock<Option<pieces::Collection>> = OnceLock::new();
    if matches!(name, "DrainGrille" | "ServiceFloor") {
        return FLOORS
            .get_or_init(|| {
                pieces::read(include_model!("models/northstar_geology/minebeds.glb"), 28_000)
            })
            .as_ref()?
            .get(name);
    }
    CONTROLS.get_or_init(|| {
        pieces::read(include_model!("models/northstar_geology/machines.glb"), 205_000)
    }).as_ref()?.get(name)
}

impl Machine<'_> {
    fn mount(&mut self, name: &str, y: f32, yaw: f32, stopped: bool) {
        let Some(piece) = model(name) else {
            return;
        };
        let root = self.center + Vec3::Y * (self.scale.y * y);
        let scale = self.scale * SOURCE_TILE_HEIGHT;
        let turn = Quat::from_rotation_y(yaw);
        piece.append_finished(self.out, root, scale, turn, |p, normal, base, emission, finish| {
            if emission.max_element() > 0. {
                return (base + emission * 0.14, ATLAS_LIGHT_UV);
            }
            let motion = match name {
                "Spindle" if !stopped => rotor(86_710., p),
                "Rotor" => rotor(86_711., p),
                _ => finish,
            };
            let mut color = base;
            if stopped && name == "Headstock" && p.y > scale.y * 3.84 && p.x.abs() > scale.x * 2. {
                color = Vec3::new(0.12, 0.16, 0.21);
            }
            let lift = (p.y / scale.y).clamp(0., 1.);
            color *= 0.70 + 0.25 * lift + 0.17 * normal.y;
            (color, motion)
        });
    }

    pub(super) fn shutter(&mut self, along_x: bool) {
        self.mount("Shutter", 0., if along_x { 0. } else { FRAC_PI_2 }, false);
    }

    pub(super) fn valve(&mut self) {
        self.mount("Valve", 0., 0., false);
    }

    pub(super) fn instruments(&mut self) {
        // No fixed reading on the faces. Each pressure is a script value.
        self.mount("Meters", 0., 0., false);
    }

    pub(super) fn console(&mut self, top: f32) {
        self.mount("Lever", top, 0., false);
    }

    pub(super) fn fan(&mut self) {
        self.mount("FanCase", 0., 0., false);
        self.mount("Rotor", 0., 0., false);
    }

    pub(super) fn grille(&mut self, x: f32) {
        let center = self.center;
        self.center += Vec3::new(x, 0., 8.) * self.scale;
        self.mount("DrainGrille", 0., 0., false);
        self.center = center;
    }

    pub(super) fn drill(&mut self, stopped: bool) {
        self.mount("ServiceFloor", 0., 0., false);
        self.mount("Headstock", 0., 0., stopped);
        self.mount("Spindle", if stopped { 3. } else { 0. }, 0., stopped);
    }
}
