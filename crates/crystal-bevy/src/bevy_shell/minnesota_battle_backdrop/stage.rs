//! One retained LCD surface. Scenery runs at 12.5 Hz. The two character
//! pictures, the object VM, and text stay entirely in their existing layers.
//! A move or trainer entrance can repaint the lighting at the script's pace
//! without replaying the scenery, allocating Bevy entities or ticking the VM.
use bevy::prelude::{Assets, Component, Image, Query, Res, ResMut, Sprite, Time};
use crystal_core::battle::damage::Weather;
use crystal_core::northstar::weather::Sky;
use crystal_core::world::encounters::TimeOfDay;
use crystal_runtime::RuntimeShellSnapshot;

use super::duel::{Duel, Entrance};
use super::spotlight::Strike;
use super::{Landscape, Scene, Shore, cave_pixels, geology, halls};
use super::{atmosphere, baptism};
use crate::bevy_shell::{BattleScene, BevyRuntimeShell, double_motion, northstar_opening};

pub(super) enum Setting {
    Outdoor {
        landscape: Landscape,
        period: TimeOfDay,
        sky: Sky,
        snowy: bool,
        rain: bool,
        near: Shore,
        far: Shore,
    },
    Hall(String),
    Porch,
    Cavern(cave_pixels::Style),
    Tunnel,
}

impl Setting {
    pub(super) fn draw(&self, scene: &mut Scene, doubles: bool, weather: Weather) {
        let mut falling_snow = false;
        let mut shower = false;
        match self {
            Self::Porch => baptism::paint(scene, doubles),
            Self::Cavern(style) => {
                geology::draw(scene, *style, doubles);
                atmosphere::underground(scene, geology::pool(*style));
            }
            Self::Tunnel => {
                scene.cavern();
                atmosphere::underground(scene, false);
            }
            Self::Hall(name) => {
                if !halls::paint(scene, name, doubles) {
                    scene.gym();
                }
            }
            Self::Outdoor {
                landscape,
                period,
                sky,
                snowy,
                rain,
                near,
                far,
            } => {
                scene.outdoors(*landscape, *period, *snowy, *far == Shore::Water);
                if doubles {
                    scene.foothold(119, 48, 44, *far);
                } else {
                    scene.foothold(124, 54, 36, *far);
                }
                scene.foothold(40, 93, 54, *near);
                scene.foreground(*near);
                scene.light(*period);
                atmosphere::outdoor(scene, *landscape, *period, *near);
                if weather == Weather::None {
                    atmosphere::forecast(scene, *sky, *near);
                }
                falling_snow = *snowy;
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
    sample: Option<u64>,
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
            sample: None,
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
            && let Some(cue) = Entrance::sample(shell, self.reduced)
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

    fn redraw(&mut self, shell: &BevyRuntimeShell, tick: u64) -> bool {
        let snapshot = shell.battle_message_scene.as_deref().or_else(|| {
            shell
                .cached_snapshot
                .as_ref()
                .map(|(_, scene)| scene.as_ref())
        });
        if self.sample.is_none_or(|last| last / 12 != tick / 12) {
            self.reduced = northstar_opening::prefers_reduced_motion();
        }
        self.sample = Some(tick);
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
            (tick % 72_000) as i32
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
    let tick = (time.elapsed().as_millis() / 80) as u64;
    for (sprite, mut stage) in &mut canvases {
        if stage.redraw(&shell, tick)
            && let Some(mut image) = images.get_mut(&sprite.image)
        {
            image.data = Some(stage.compose());
        }
    }
}
