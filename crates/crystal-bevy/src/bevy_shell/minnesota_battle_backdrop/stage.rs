//! One retained LCD surface. Scenery runs at 6.25 Hz. The two character
//! pictures, the object VM, and text stay entirely in their existing layers.
//! A move or trainer entrance can repaint the lighting at the script's pace
//! without replaying the scenery, allocating Bevy entities or ticking the VM.
use std::time::Duration;

use bevy::prelude::{Assets, Component, Image, Query, Res, ResMut, Sprite, Time};
use crystal_core::battle::damage::Weather;
use crystal_core::northstar::weather::Sky;
use crystal_core::world::encounters::TimeOfDay;
use crystal_runtime::RuntimeShellSnapshot;

use super::duel::{Duel, Entrance};
use super::spotlight::Strike;
use super::{Landscape, Scene, Shore, cave_pixels, facility, geology, halls};
use super::{atmosphere, baptism};
use crate::bevy_shell::{BattleScene, BevyRuntimeShell, double_motion, northstar_opening};

pub(super) fn scenery_phase(elapsed_ms: u128) -> i32 {
    const STEP_MS: u128 = 160;
    ((elapsed_ms / STEP_MS) % 72_000) as i32
}

pub(super) enum Setting {
    Outdoor {
        landscape: Landscape,
        period: TimeOfDay,
        sky: Sky,
        snowy: bool,
        frozen: bool,
        flakes: bool,
        rain: bool,
        near: Shore,
        far: Shore,
    },
    Hall(String),
    Porch,
    Cavern(cave_pixels::Style),
    Soudan(crystal_render_api::VisualSoudan),
    Tunnel,
}

impl Setting {
    pub(super) fn draw(&self, scene: &mut Scene, doubles: bool, weather: Weather) {
        let mut falling_snow = false;
        let mut shower = false;
        match self {
            Self::Porch => baptism::paint(scene, doubles),
            Self::Soudan(station) => {
                super::soudan::paint(scene, *station);
                atmosphere::underground(scene, false);
            }
            Self::Cavern(style) => {
                geology::draw(scene, *style, doubles);
                atmosphere::underground(scene, geology::pool(*style));
            }
            Self::Tunnel => {
                scene.cavern();
                atmosphere::underground(scene, false);
            }
            Self::Hall(name) => {
                if !halls::paint(scene, name, doubles) && !facility::paint(scene,name,doubles) {
                    scene.gym();
                }
            }
            Self::Outdoor {
                landscape,
                period,
                sky,
                snowy,
                frozen,
                flakes,
                rain,
                near,
                far,
            } => {
                let water=matches!(far, Shore::Water | Shore::IceHole);
                scene.outdoors(*landscape, *period, *snowy, water, *frozen);
                let dry=matches!(landscape, Landscape::Prairie|Landscape::Pines)&&!water;
                let (x,y,radius)=if doubles {(119,48,44)}else{(124,54,36)};
                if dry {
                    scene.ground_foothold(x,y,radius,*far);
                    scene.ground_foothold(40,93,54,*near);
                } else {
                    scene.foothold(x,y,radius,*far);
                    scene.foothold(40,93,54,*near);
                }
                scene.light(*period);
                atmosphere::outdoor(scene, *landscape, *period, *near, *snowy);
                if weather == Weather::None {
                    atmosphere::forecast(scene, *sky, *near);
                }
                falling_snow = *flakes;
                shower = *rain;
            }
        }
        // Battle weather supersedes local precipitation, including indoors.
        atmosphere::weather(scene, weather, falling_snow, shower);
    }
}

#[derive(Clone, Copy, Default, Eq, PartialEq)]
enum Cue {
    #[default]
    Quiet,
    Portrait(Entrance),
    Move(Strike),
}

#[derive(Component)]
pub(in crate::bevy_shell) struct Stage {
    setting: Setting,
    duel: Option<Duel>,
    doubles: bool,
    scripted: bool,
    reduced: bool,
    motion_probe_second: Option<u64>,
    weather: Weather,
    background: Scene,
    last: Cue,
}

impl Stage {
    pub(super) fn new(snapshot: &RuntimeShellSnapshot, setting: Setting) -> Self {
        let doubles = snapshot
            .battle
            .as_ref()
            .is_some_and(|battle| battle.is_double);
        let weather = snapshot
            .competitive_battle
            .as_ref()
            .map_or(Weather::None, |v| v.weather);
        let mut background = Scene::new(0);
        setting.draw(&mut background, doubles, weather);
        Self {
            setting,
            duel: Duel::from_snapshot(snapshot),
            doubles,
            scripted: snapshot.trainer.options.battle_scene == BattleScene::On,
            reduced: false,
            motion_probe_second: None,
            weather,
            background,
            last: Cue::Quiet,
        }
    }

    pub(super) fn still(&self) -> Vec<u8> {
        self.background.0.clone().into_flattened()
    }

    fn cue(&self, shell: &BevyRuntimeShell, snapshot: Option<&RuntimeShellSnapshot>) -> Cue {
        if shell.visible_battle_transition.is_some() {
            return Cue::Quiet;
        }
        // Keep static match cards legible even with motion disabled.
        if self.duel.is_some()
            && (!self.doubles || shell.visible_battle_sliding_intro.is_some())
            && let Some(cue) = Entrance::sample(shell, self.reduced || !self.scripted)
        {
            return Cue::Portrait(cue);
        }
        if self.reduced || !self.scripted {
            return Cue::Quiet;
        }
        if self.doubles {
            return double_motion::active(shell)
                .and_then(Strike::doubles)
                .map_or(Cue::Quiet, Cue::Move);
        }
        if let Some(snapshot) = snapshot
            && let Some(animation) = shell
                .visible_move_animations
                .front()
                .filter(|anim| anim.started)
            && let Some(strike) = Strike::at(snapshot, animation)
        {
            return Cue::Move(strike);
        }
        Cue::Quiet
    }

    fn redraw(&mut self, shell: &BevyRuntimeShell, elapsed: Duration) -> bool {
        let snapshot = shell.battle_message_scene.as_deref().or_else(|| {
            shell
                .cached_snapshot
                .as_ref()
                .map(|(_, scene)| scene.as_ref())
        });
        if self.motion_probe_second != Some(elapsed.as_secs()) {
            self.reduced = northstar_opening::prefers_reduced_motion();
            self.motion_probe_second = Some(elapsed.as_secs());
        }
        // A move can change the weather without displaying a competitive HUD.
        let weather = shell
            .shell
            .session()
            .state()
            .script_runtime
            .active_battle_combat
            .as_ref()
            .map(|combat| combat.weather)
            .or_else(|| snapshot?.competitive_battle.as_ref().map(|v| v.weather))
            .unwrap_or(self.weather);
        let phase = if self.reduced {
            0
        } else {
            scenery_phase(elapsed.as_millis())
        };
        let change = self.background.1 != phase || weather != self.weather;
        if change {
            self.weather = weather;
            self.background.1 = phase;
            self.setting
                .draw(&mut self.background, self.doubles, weather);
        }
        let cue = self.cue(shell, snapshot);
        let update = change || self.last != cue;
        self.last = cue;
        update
    }

    fn compose(&self) -> Vec<u8> {
        let mut s = Scene(self.background.0.clone(), self.background.1);
        match self.last {
            Cue::Quiet => {}
            Cue::Portrait(cue) => {
                if let Some(duel) = &self.duel {
                    duel.paint(&mut s, cue);
                }
            }
            Cue::Move(strike) => strike.paint(&mut s, matches!(self.setting, Setting::Porch)),
        }
        s.0.into_flattened()
    }
}

pub(in crate::bevy_shell) fn animate(
    time: Res<Time>,
    shell: Res<BevyRuntimeShell>,
    mut canvases: Query<(&Sprite, &mut Stage)>,
    mut images: ResMut<Assets<Image>>,
    #[cfg(feature = "voxel-view")] settings: Option<Res<crystal_voxel_view::VoxelViewSettings>>,
) {
    #[cfg(feature = "voxel-view")]
    if settings.is_some_and(|s| s.enabled) {
        return;
    }
    for (sprite, mut stage) in &mut canvases {
        if stage.redraw(&shell, time.elapsed())
            && let Some(mut image) = images.get_mut(&sprite.image)
        {
            // Idle scenery needs no portrait or attack scratch canvas.
            if matches!(stage.last, Cue::Quiet)
                && let Some(data) = image.data.as_deref_mut()
                && data.len() == stage.background.0.as_flattened().len()
            {
                data.copy_from_slice(stage.background.0.as_flattened());
            } else {
                image.data = Some(stage.compose());
            }
        }
    }
}
