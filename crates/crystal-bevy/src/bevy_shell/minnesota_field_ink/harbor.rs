//! Duluth's shipping lane, in 16-pixel walking squares. Traffic is scenery on
//! the water surface, under the player, fishing line and other field sprites.

use std::f32::consts::{FRAC_PI_2, PI};

use super::super::{CLASSIC_SCROLL_HALO_TILES, CLASSIC_SCROLL_TILES_X, CLASSIC_SCROLL_TILES_Y};
use super::{dockyard, pier};
use super::ship::{Ship, Vessel};
use crate::RuntimeMapCatalogSnapshot;

const WIDTH: i32 = CLASSIC_SCROLL_TILES_X as i32 * 8;
const HEIGHT: i32 = CLASSIC_SCROLL_TILES_Y as i32 * 8;
const CHANNEL: f32 = 65.25;
const MOUTH: f32 = 96.0;
const PIER: f32 = 68.0;
const PIER_X: f32 = 48.0;

#[derive(Clone, Copy)]
pub(in crate::bevy_shell) struct HarborView {
    left: i32,
    top: i32,
    night: bool,
    snow: bool,
    floating: bool,
    freighter: bool,
}

impl HarborView {
    pub(in crate::bevy_shell) fn new(
        map: &RuntimeMapCatalogSnapshot,
        start_x: i16,
        start_y: i16,
        time: &str,
        snow: bool,
    ) -> Option<Self> {
        if map.map_name != "MnDuluth"
            || map.attributes.tileset_name != "mn_duluth_expanded"
            || (map.attributes.width, map.attributes.height) != (64, 46)
            || map.blocks.len() != 64 * 46
        {
            return None;
        }
        // Require the actual lift span, the T pier and both fishing platforms.
        // Reject a rerouted channel rather than sailing across replacement land.
        let at = |x: usize, y: usize| map.blocks[y * 64 + x];
        // Lake Country has water-backed pontoons. The original raised
        // decks still exist in earlier packs, with a wider fenced pier.
        let floating = at(23, 30) == 0x91;
        let freighter = at(16, 42) == 0x1a
            && (11..=16).all(|x| at(x, 43) == 0x9a)
            && map.events.warps.iter().any(|w| w.target_map == "MN_DULUTH_ORE_DECK");
        let deck = |x, y| {
            let footprint = if floating {
                [[0x9d, 0x98, 0x99], [0x92, 0x9a, 0x95], [0x93, 0x9c, 0x96]]
            } else {
                [[0x40, 0x41, 0x42], [1, 1, 0x46], [0x48, 0x49, 0x4a]]
            };
            footprint
                .into_iter()
                .enumerate()
                .all(|(dy, row)| {
                    row.into_iter()
                        .enumerate()
                        .all(|(dx, block)| at(x + dx, y + dy) == block)
                })
        };
        let pier = if floating {
            [[0x91, 0x94], [0x92, 0x95], [0x93, 0x96]]
        } else {
            [[0x44, 0x46], [0x44, 0x46], [0x0a, 0x0a]]
        };
        if !(32..36).all(|x| {
            at(x, 24) == 0x35 && at(x, 25) == 0x41 && at(x, 26) == 0x49
        }) || !pier.into_iter().enumerate().all(|(i, row)| {
            [at(23, 30 + i), at(24, 30 + i)] == row
        })
            || !deck(26, 36)
            || !deck(34, 39)
            || !(27..45).all(|y| at(32, y) == 0x35 && at(33, y) == 0x35)
            || !(33..36).all(|y| (20..32).all(|x| at(x, y) == 0x35))
            || (!freighter && !(36..45).all(|y| at(20, y) == 0x35 && at(21, y) == 0x35))
        {
            return None;
        }
        let offset = |tile| (i32::from(tile) - i32::from(CLASSIC_SCROLL_HALO_TILES)) * 8;
        Some(Self {
            left: offset(start_x),
            top: offset(start_y),
            night: matches!(time, "nite" | "night"),
            snow,
            floating,
            freighter,
        })
    }
}

struct Passage {
    x: f32,
    y: f32,
    ship: Ship,
}

fn voyage(vessel: Vessel, lift: bool, t: usize) -> Option<Passage> {
    let pose = |x, y, bearing, throttle| {
        Some(Passage {
            x,
            y,
            ship: Ship {
                vessel,
                bearing,
                throttle,
            },
        })
    };
    if lift {
        // Bring the bow beneath the lifting span, then back down the
        // same narrow channel before the next inbound call.
        let backwards = t > 192;
        let phase = if backwards {
            304_usize.checked_sub(t)?
        } else {
            t.min(112)
        };
        let d = (112 - phase) as f32;
        let remaining = if d < 24.0 { d * d / 48.0 } else { d - 12.0 };
        // The head of the channel ends at the stone quay. Bring the bow
        // through the opening into its two-square pocket, then back out.
        let berth = if vessel == Vessel::Tug { 50.75 } else { 51.75 };
        let y = berth + remaining * (MOUTH - berth) / 100.0;
        let s = ((70.0 - y) / 10.0).clamp(0.0, 1.0);
        let x = CHANNEL + 2.0 * s * s * (3.0 - 2.0 * s);
        let throttle = (d / 6.0).ceil().min(4.0) as i32;
        return pose(
            x,
            y,
            -FRAC_PI_2 + (1.2 * s * (1.0 - s)).atan(),
            if backwards { -throttle } else { throttle },
        );
    }
    // In on the east side of the basin, broadside to the public pier,
    // then out west of both floating platforms. Tangents meet on each arc.
    let t = t as f32;
    if t < 60.0 {
        pose(CHANNEL, MOUTH - (MOUTH - 74.0) * t / 60.0, -FRAC_PI_2, 4)
    } else if t < 86.0 {
        let angle = FRAC_PI_2 * (t - 60.0) / 26.0;
        pose(
            CHANNEL - 6.0 + 6.0 * angle.cos(),
            74.0 - 6.0 * angle.sin(),
            -FRAC_PI_2 - angle,
            4,
        )
    } else if t < 144.0 {
        let s = (144.0 - t) / 58.0;
        pose(
            PIER_X + (CHANNEL - 6.0 - PIER_X) * s * s,
            PIER,
            -PI,
            (s * 4.0).ceil() as i32,
        )
    } else if t < 224.0 {
        pose(PIER_X, PIER, -PI, 0)
    } else if t < 262.0 {
        let s = (t - 224.0) / 38.0;
        let turn = FRAC_PI_2 * s * s * (2.0 - s);
        pose(
            PIER_X - 6.0 * turn.sin(),
            PIER + 6.0 - 6.0 * turn.cos(),
            -PI - turn,
            (s * 4.0).ceil() as i32,
        )
    } else if t < 322.0 {
        pose(
            42.0,
            74.0 + (MOUTH - 74.0) * (t - 262.0) / 60.0,
            FRAC_PI_2,
            4,
        )
    } else {
        None
    }
}

#[derive(Default)]
pub(super) struct Traffic {
    view: Option<HarborView>,
    visit: Option<(usize, usize)>,
    underlay: Vec<(usize, [u8; 3])>,
    pixels: Vec<u32>,
}

impl Traffic {
    pub(super) fn bind(&mut self, view: Option<HarborView>, data: &mut [u8]) {
        // The incoming image has already been repainted at its new origin.
        self.underlay.clear();
        self.view = view;
        if let Some(view) = view {
            pier::draw(view.left, view.top, view.night, view.snow, view.floating, data);
            if view.freighter {
                pier::gangway(view.left, view.top, view.night, view.snow, data);
            }
        } else {
            self.visit = None;
        }
    }

    pub(super) fn active(&self) -> bool {
        self.view.is_some()
    }

    pub(super) fn restore(&mut self, data: &mut [u8]) {
        // A foam stroke, reflection and hull can all touch one pixel.
        for (at, color) in self.underlay.drain(..).rev() {
            data[at..at + 3].copy_from_slice(&color);
        }
    }

    pub(super) fn paint(&mut self, data: &mut [u8], tick: usize, still: bool) {
        let Some(view) = self.view else { return };
        let center_x = view.left + WIDTH / 2;
        let center_y = view.top + HEIGHT / 2;
        if self.visit.is_none() && (26 * 16..90 * 16).contains(&center_x) && center_y >= 47 * 16 {
            // A visitor coming down from the hill gets a nearby first arrival.
            // Keep that same sailing when a step rebinds the terrain texture.
            self.visit = Some((tick, if center_x >= 57 * 16 { 504 } else { 0 }));
        }
        let Some((start, offset)) = self.visit else {
            return;
        };
        let elapsed = (tick.saturating_sub(start) + offset) % 1920;
        let (vessel, lift, t) = match elapsed {
            0..448 => (Vessel::Laker, false, elapsed),
            448..952 => (Vessel::Tug, true, elapsed - 448),
            952..1424 => (Vessel::Unloader, false, elapsed - 952),
            _ => (Vessel::Laker, true, elapsed - 1424),
        };
        let t = if still { 156 } else { t };
        let mut put = |x: i32, y: i32, ink: u32, alpha: u8| {
            // The boundary buoys remain in front of incoming and departing
            // vessels. The camera can show space beyond this map.
            if y >= 90 * 16
                || !(0..WIDTH).contains(&(x - view.left))
                || !(0..HEIGHT).contains(&(y - view.top))
            {
                return;
            }
            let at = (((y - view.top) * WIDTH + x - view.left) * 4) as usize;
            let saved = [data[at], data[at + 1], data[at + 2]];
            self.underlay.push((at, saved));
            let [_, r, g, b] = ink.to_be_bytes();
            let color = if view.night && !matches!(ink, 0xffe388 | 0xff6451 | 0x63ffba) {
                [r / 2, g / 2 + g / 8, b / 2 + b / 4 + 23]
            } else {
                [r, g, b]
            };
            for (ch, new) in data[at..at + 3].iter_mut().zip(color) {
                *ch = ((u16::from(*ch) * u16::from(255 - alpha)
                    + u16::from(new) * u16::from(alpha))
                    / 255) as u8;
            }
        };
        let pier_visible = view.left < 50 * 16 && view.left + WIDTH > 46 * 16 - 3
            && view.top < 67 * 16 && view.top + HEIGHT > 62 * 16;
        let span_visible = view.left < 72 * 16 && view.left + WIDTH > 64 * 16
            && view.top < 54 * 16 && view.top + HEIGHT > 48 * 16;
        // The west outbound lane now ends at the moored ship. Back out
        // along the inbound curve, keeping the bow and pier ropes aligned.
        let astern = view.freighter && !lift && t >= 224;
        let phase = if astern { 368_usize.checked_sub(t) } else { Some(t) };
        let Some(mut passage) = phase.and_then(|phase| voyage(vessel, lift, phase)) else {
            if span_visible {
                dockyard::bridge(0, tick, &mut put);
            }
            if pier_visible {
                dockyard::pier(None, tick, view.floating, put);
            }
            return;
        };
        if astern {
            passage.ship.throttle = -passage.ship.throttle;
        }
        let x = (passage.x * 16.0).round() as i32;
        let y =
            (passage.y * 16.0).round() as i32 + [0, 0, 1, 1, 1, 0, 0, -1, -1, -1][tick / 2 % 10];
        // Use the projected bow, not an independent animation cycle. The
        // longer ore carrier needs clearance earlier than the short tug.
        let bow = passage.y * 16.0 - passage.ship.bow_reach();
        let range = bow - 54.0 * 16.0;
        let travel = if lift { ((154.0 - range) / 112.0).clamp(0.0, 1.0) } else { 0.0 };
        let rise = (23.0 * travel * travel * (3.0 - 2.0 * travel)).round() as i32;
        if span_visible && rise > 0 {
            dockyard::channel(rise, tick, &mut put);
        }
        if (view.left - 96..view.left + WIDTH + 96).contains(&x)
            && (view.top - 96..view.top + HEIGHT + 96).contains(&y)
        {
            if !lift && passage.ship.throttle == 0 {
                // Breast lines sag between the quay bollards and the rail.
                for side in [-1, 1] {
                    for step in 0..=21 {
                        let width = if view.floating { 12 } else { 24 };
                        let u = x + side * (width + step / 3);
                        let v = 65 * 16 - 2
                            + (y - 17 - (65 * 16 - 2)) * step / 21
                            + step * (21 - step) / 38;
                        put(u + side, v, 0x28253b, 255);
                        put(u, v, 0xffd48d, 255);
                    }
                }
            }
            passage.ship.paint(
                &mut self.pixels,
                view.night,
                tick,
                |dx, dy, color, alpha| {
                    let v = y + dy;
                    // The fixed pedestrian gallery stays in front. Only
                    // show the bow again on the far side of its deck.
                    let opening = rise == 23 && (65 * 16 + 2..71 * 16 - 2).contains(&(x + dx))
                        && ((48 * 16..51 * 16).contains(&v) || v >= 53 * 16);
                    if !lift || v >= 54 * 16 || opening {
                        put(x + dx, y + dy, color, alpha);
                    }
                },
            );
        }
        if pier_visible {
            dockyard::pier((!lift).then_some(t), tick, view.floating, &mut put);
        }
        if !span_visible {
            return;
        }
        dockyard::bridge(rise, tick, &mut put);
        // Paired amber signals on the south truss announce channel traffic.
        if lift && range < 194.0 {
            for u in [64 * 16 + 9, 72 * 16 - 9] {
                let v = 53 * 16 + 3;
                for dy in -4_i32..=4 {
                    for dx in -4_i32..=4 {
                        let r = dx * dx + dy * dy;
                        if r < 18 {
                            let alpha = if r < 3 { 255 } else { (18 - r) * 7 };
                            let lit = still || matches!(t%24, 0..=3|7..=10);
                            put(
                                u + dx,
                                v + dy,
                                if rise == 23 { 0x63ffba } else if lit { 0xffe388 } else { 0xb44529 },
                                alpha as u8,
                            );
                        }
                    }
                }
            }
        }
    }
}
