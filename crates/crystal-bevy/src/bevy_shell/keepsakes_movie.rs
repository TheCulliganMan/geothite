//! Keepsakes' wordless pre-title film. Uses the shell's input and music clocks.
//! 2060 LCD ticks + a 180-tick title reveal land on the opening score's cadence.
use anyhow::{Result, ensure};
use crystal_assets::AssetRoot;
use crystal_runtime::CrystalRuntime;
use image::RgbaImage;

mod chase;
mod dive;
mod dusk;
mod fair;
mod ice;
mod route;
mod starlight;
mod stone_arch;
mod storm;
mod surface;

use super::keepsakes_lake::{self as lake, Ink, NIGHT};
use super::keepsakes_runners;
use super::northstar_title_creature::Creature;
use super::northstar_volume::View;

pub(super) const FRAMES: u32 = 2060;
const RUN: i32 = 160;
const FROST: i32 = 480;
const BRIDGE: i32 = 800;
const FAIR: i32 = 1120;
const DIVE: i32 = 1440;
const SURFACE: i32 = 1760;

pub(super) fn enabled(runtime: &CrystalRuntime) -> bool {
    runtime
        .modpack()
        .id()
        .split('+')
        .any(|id| id == "northstar-keepsakes-v1")
}

pub(super) struct Movie {
    creature: Creature,
    landing: RgbaImage,
    runners: Option<keepsakes_runners::Runners>,
}
impl Movie {
    pub(super) fn load(root: &AssetRoot, view: View) -> Result<Self> {
        let title =
            crate::open_runtime_image(root.runtime_assets().join("gfx/title/northstar.png"))?
                .to_rgba8();
        ensure!(
            title.dimensions() == (160, 144),
            "Northstar opening needs the native title art"
        );
        let creature = Creature::from_title(&title, view);
        // Borrow the exact opening pose. The title itself owns the prompt.
        let landing = super::northstar_title_scene::Scene::new(title, View::Modeled)?.landing();
        let runners = (view == View::Modeled).then(keepsakes_runners::Runners::new);
        Ok(Self {
            creature,
            landing,
            runners,
        })
    }

    pub(super) fn frame(&self, tick: u32) -> RgbaImage {
        let mut out = RgbaImage::new(160, 144);
        let modeled = self.runners.is_some();
        let t = tick.min(FRAMES - 1) as i32;
        if t < RUN + 25 {
            dusk::lake(&mut out, t, modeled);
            starlight::opening(&mut out, t);
            if t < 15 {
                for p in out.pixels_mut() {
                    *p = mix(NIGHT, *p, 8 + t, 23);
                }
            }
            if t >= RUN - 12 {
                let mut chase = RgbaImage::new(160, 144);
                chase::draw(&mut chase, (t - RUN).max(0) as u32, self.runners.as_ref());
                sunrise(&mut out, &chase, t - RUN);
            }
        } else if t < DIVE {
            route::draw(&mut out, t, self.runners.as_ref());
            if (966..1096).contains(&t) {
                starlight::skip(&mut out, t - 966 + 252);
            }
            if (FAIR + 244..DIVE).contains(&t) {
                // The last fairground light falls into the lake.
                let travel = smooth(t - FAIR - 244, 74);
                let x = 112 - 25 * travel / 256;
                let y = 34 + travel * travel / 2350;
                starlight::star(&mut out, x, y, (t - FAIR - 244).min(5));
            }
            if t >= DIVE - 36 {
                let mut depth = RgbaImage::new(160, 144);
                lake::depths(&mut depth, t - DIVE + 36);
                dive::crossing(&mut out, &depth, t - DIVE + 36);
            }
        } else if t < SURFACE {
            dive::draw(&mut out, &self.creature, t - DIVE);
            dive::breach(&mut out, t - SURFACE);
        } else {
            let age = t - SURFACE;
            dusk::lake(&mut out, t, modeled);
            storm::squall(&mut out, age);
            surface::draw(&mut out, &self.creature, age);
            dive::breach(&mut out, age);
            if age >= 241 {
                // The incoming title spreads out from the star. Blend through
                // the exact opening pose and leave the prompt to the menu.
                for (x, y, p) in out.enumerate_pixels_mut() {
                    let delay = ((x as i32 - 34).abs() + (y as i32 - 72).abs()) / 9;
                    *p = mix(
                        *p,
                        *self.landing.get_pixel(x, y),
                        smooth(age - 241 - delay, 35),
                        256,
                    );
                }
            }
        }
        out
    }
}

/// A gold ripple opens around the reflected star. At tick 160 its edge
/// coincides with the sun in the next shot.
fn sunrise(out: &mut RgbaImage, chase: &RgbaImage, t: i32) {
    let r = if t < 0 { (12 + t) * 2 } else { 24 + 6 * t };
    for (x, y, p) in out.enumerate_pixels_mut() {
        let d2 = (x as i32 - 114).pow(2) + (y as i32 - 34).pow(2);
        let edge = (r * r - d2) / (2 * r.max(1));
        if edge >= -6 {
            let c = mix(*p, *chase.get_pixel(x, y), (edge + 4).clamp(0, 8), 8);
            *p = mix(c, starlight::GOLD, (6 - edge.abs()).max(0) * r.min(12), 85);
        }
    }
}

fn mix(mut a: Ink, b: Ink, n: i32, d: i32) -> Ink {
    debug_assert!((0..=d).contains(&n));
    for i in 0..3 {
        a[i] = ((i32::from(a[i]) * (d - n) + i32::from(b[i]) * n) / d) as u8;
    }
    a
}

/// Cubic easing, expressed in 1/256 units to keep scanline positions stable.
fn smooth(t: i32, duration: i32) -> i32 {
    let u = t.clamp(0, duration) * 256 / duration;
    u * u * (768 - 2 * u) / 65536
}
