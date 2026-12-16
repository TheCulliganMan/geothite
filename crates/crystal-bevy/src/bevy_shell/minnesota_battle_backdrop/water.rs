//! Only the retained canvas owns this recipe. The battle, active combatants,
//! menus and camera stay independent of the twelve-step wave cycle.
use super::super::northstar_opening;
use super::{Landscape, Scene, Shore, cave_pixels, geology, halls};
use bevy::prelude::{Assets, Component, Image, Query, Res, ResMut, Sprite, Time};
use crystal_core::world::encounters::TimeOfDay;

struct Banks {
    terrain: Landscape,
    period: TimeOfDay,
    snowy: bool,
    near: Shore,
    far: Shore,
}

enum Setting {
    Shore(Banks),
    Boathouse,
    Cavern(cave_pixels::Style),
}

#[derive(Component)]
pub(in crate::bevy_shell) struct Water {
    setting: Setting,
    doubles: bool,
    tick: u64,
}

impl Water {
    pub(super) fn boathouse(doubles: bool) -> Self {
        Self {
            setting: Setting::Boathouse,
            doubles,
            tick: 0,
        }
    }

    pub(super) fn cavern(style: cave_pixels::Style, doubles: bool) -> Self {
        Self {
            setting: Setting::Cavern(style),
            doubles,
            tick: 0,
        }
    }

    pub(super) fn outdoor(
        terrain: Landscape,
        period: TimeOfDay,
        snowy: bool,
        afloat: bool,
        fishing: bool,
        shore: Shore,
        doubles: bool,
    ) -> Self {
        Self {
            setting: Setting::Shore(Banks {
                terrain,
                period,
                snowy,
                near: if afloat { Shore::Water } else { shore },
                far: if afloat || fishing {
                    Shore::Water
                } else {
                    shore
                },
            }),
            doubles,
            tick: 0,
        }
    }

    pub(super) fn visible(&self) -> bool {
        !matches!(&self.setting, Setting::Shore(b) if b.far != Shore::Water && b.near == Shore::Wheat)
    }

    pub(super) fn draw(&self, s: &mut Scene) {
        let b = match &self.setting {
            Setting::Cavern(style) => return geology::draw(s, *style, self.doubles),
            Setting::Boathouse => {
                halls::paint(s, "MnBrainerdGym", self.doubles);
                return;
            }
            Setting::Shore(b) => b,
        };
        s.outdoors(b.terrain, b.period, b.snowy, b.far == Shore::Water);
        if self.doubles {
            s.foothold(119, 48, 44, b.far);
        } else {
            s.foothold(124, 54, 36, b.far);
        }
        s.foothold(40, 93, 54, b.near);
        s.foreground(b.near);
        s.light(b.period);
    }
}

pub(in crate::bevy_shell) fn animate(
    time: Res<Time>,
    mut canvases: Query<(&Sprite, &mut Water)>,
    mut images: ResMut<Assets<Image>>,
) {
    let tick = (time.elapsed().as_millis() / 160) as u64;
    for (sprite, mut water) in &mut canvases {
        if tick == water.tick {
            continue;
        }
        water.tick = tick;
        if northstar_opening::prefers_reduced_motion() {
            continue;
        }
        let Some(mut image) = images.get_mut(&sprite.image) else {
            continue;
        };
        let mut scene = Scene::new((tick % 12) as i32);
        water.draw(&mut scene);
        image.data = Some(scene.0.into_flattened());
    }
}
