//! Glacier Line destination blind and stop diagram. The retained native
//! animation and warp own the trip, including its direction and timing.

use anyhow::Result;
use crystal_render_api::glacier_line::station_distance;

use super::northstar_lcd::{CREAM, GOLD, LAKE, MINT, NIGHT, Screen};
use super::{BevyRuntimeShell, MagnetTrainBase, VisibleMagnetTrain, glacier_coach};

pub(super) const STOPS: [(&str, &str); 5] = [
    ("MnDetroitLakesStation", "DETROIT LAKES"),
    ("MnStaplesStation", "STAPLES"),
    ("MnStCloudStation", "ST. CLOUD"),
    ("MnStPaulUnionDepot", "ST. PAUL"),
    ("MnWinonaStation", "WINONA"),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Route {
    from: usize,
    to: usize,
}

impl Route {
    /// Resolve the actual continuation. A custom script, an unrelated train,
    /// or a missing cursor keeps the ordinary Magnet Train presentation.
    pub(super) fn pending(shell: &BevyRuntimeShell) -> Option<Self> {
        let cursor = shell.active_script_cursor.as_ref()?;
        let from = STOPS.iter().position(|s| s.0 == cursor.origin_map_name)?;
        let map = shell
            .shell
            .runtime()
            .data()
            .maps
            .get(&cursor.origin_map_name)?;
        let warp = map.script_map_commands.iter().find(|command| {
            command.source_script == cursor.source_script
                && command.command_index == cursor.next_command_index
                && command.command == "warpfacing"
        })?;
        let target = warp.target_map.as_deref()?;
        let to = STOPS.iter().position(|s| s.0 == target)?;
        (from != to).then_some(Self { from, to })
    }

    pub(super) fn draw(
        self,
        base: &MagnetTrainBase,
        train: &VisibleMagnetTrain,
        player: Option<(&[u8], bool)>,
    ) -> Result<Vec<u8>> {
        let progress = progress(train);
        let pixels = glacier_coach::draw(base, train, player, self.from, self.to, progress);
        let mut screen = Screen {
            pixels,
            labels: Vec::new(),
        };
        let left = self.from.min(self.to);
        let right = self.from.max(self.to);
        let eastbound = self.from < self.to;
        let (west, east) = (STOPS[left].1, STOPS[right].1);
        // Keep both labels in line order. The illuminated arrow, station
        // and moving lamp all reverse together on a return journey.
        screen.rect(0, 114, 160, 30, NIGHT);
        screen.rect(0, 114, 160, 1, GOLD);
        let west_end = 5 + 6 * west.len();
        let east_start = 156 - 6 * east.len();
        screen.text(5, 119, west, if eastbound { CREAM } else { GOLD })?;
        screen.text(east_start, 119, east, if eastbound { GOLD } else { CREAM })?;
        let mid = (west_end + east_start) / 2;
        screen.rect(mid - 5, 122, 11, 1, GOLD);
        for d in 1..=3 {
            let x = if eastbound { mid + 5 - d } else { mid - 5 + d };
            screen.rect(x, 122 - d, 1, 1, GOLD);
            screen.rect(x, 122 + d, 1, 1, GOLD);
        }

        let line_start = station_distance(0);
        let span = station_distance(STOPS.len() - 1) - line_start;
        let screen_x =
            |distance: f32| 10 + ((distance - line_start) * 140. / span).round() as usize;
        let stop_x = |i| screen_x(station_distance(i));
        let start = stop_x(self.from);
        let from = station_distance(self.from);
        let lamp = screen_x(from + (station_distance(self.to) - from) * progress);
        screen.rect(10, 134, 141, 2, LAKE);
        screen.rect(stop_x(left), 134, stop_x(right) - stop_x(left), 2, CREAM);
        screen.rect(start.min(lamp), 134, start.abs_diff(lamp), 2, MINT);
        for i in 0..STOPS.len() {
            let x = stop_x(i);
            let color = if i == self.to {
                GOLD
            } else if i == self.from {
                MINT
            } else if (left..right).contains(&i) {
                CREAM
            } else {
                LAKE
            };
            screen.rect(x - 2, 132, 5, 6, color);
            screen.rect(x - 3, 133, 7, 4, color);
            screen.rect(x - 1, 134, 3, 2, NIGHT);
        }
        screen.rect(lamp - 3, 129, 7, 1, GOLD);
        screen.rect(lamp - 2, 130, 5, 1, GOLD);
        screen.rect(lamp - 1, 131, 3, 1, GOLD);
        Ok(screen.pixels())
    }
}

// The retained presentation has two 128-tick holds and two camera moves.
// Convert them into one monotone distance, with a short stationary interval
// at either platform and constant speed across the middle of the trip.
fn progress(train: &VisibleMagnetTrain) -> f32 {
    let position = i32::from(train.position) * i32::from(train.direction);
    // The tick after each counter reaches its target advances only the
    // phase. Count it too, or the running train freezes at three joins.
    let elapsed = match train.phase {
        0 => 0,
        1 => 128 - i32::from(train.wait_counter),
        2 => 129 + 96 - position,
        3 => 162 + 128 - i32::from(train.wait_counter),
        4 => 291 + (64 - position) / 2,
        _ => 371,
    };
    const MOVING: f32 = 339.;
    const RAMP: f32 = 48.;
    let tick = (elapsed as f32 - 16.).clamp(0., MOVING);
    let distance = if tick < RAMP {
        tick * tick / (2. * RAMP)
    } else if tick > MOVING - RAMP {
        MOVING - RAMP - (MOVING - tick).powi(2) / (2. * RAMP)
    } else {
        tick - RAMP / 2.
    };
    distance / (MOVING - RAMP)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_route_lamp_reaches_the_scripted_platform_for_every_station_pair() {
        let base = MagnetTrainBase {
            rgba: [125, 186, 233, 255].repeat(160 * 144),
            palette_indices: vec![0; 160 * 144],
        };
        let mut train = VisibleMagnetTrain {
            direction: 1,
            hold_position: 64,
            final_position: -96,
            position: 96,
            offset: 96,
            player_x: 0,
            player_sprite_visible: false,
            player_sprite_frame: 0,
            player_sprite_duration: 0,
            wait_counter: 128,
            phase: 0,
            arrival_sfx_played: false,
        };
        for from in 0..STOPS.len() {
            for to in 0..STOPS.len() {
                if from == to {
                    continue;
                }
                let route = Route { from, to };
                train.direction = if from < to { 1 } else { -1 };
                for (phase, station) in [(0, from), (7, to)] {
                    train.phase = phase;
                    let frame = route.draw(&base, &train, None).expect("station labels fit");
                    let distance = station_distance(station) - station_distance(0);
                    let x = 10
                        + (140. * distance / (station_distance(4) - station_distance(0))).round()
                            as usize;
                    let i = (131 * 160 + x) * 4;
                    assert_eq!(frame[i..i + 3], GOLD);
                    assert_eq!(frame.len(), 160 * 144 * 4);
                }
            }
        }
    }

    #[test]
    fn continuous_distance_in_both_directions_including_the_camera_holds() {
        for direction in [-1, 1] {
            let mut train = VisibleMagnetTrain {
                direction,
                hold_position: 64 * direction,
                final_position: -96 * direction,
                position: 96 * direction,
                offset: 96 * direction,
                player_x: 0,
                player_sprite_visible: false,
                player_sprite_frame: 0,
                player_sprite_duration: 0,
                wait_counter: 128,
                phase: 0,
                arrival_sfx_played: false,
            };
            let mut last = 0.;
            for tick in 0..=371 {
                let (phase, position, wait) = match tick {
                    0..=128 => (1, 96, 128 - tick),
                    129..=161 => (2, 96 - (tick - 129), 0),
                    162..=290 => (3, 64, 290 - tick),
                    _ => (4, 64 - (tick - 291) * 2, 0),
                };
                train.phase = phase;
                train.position = direction * position;
                train.wait_counter = wait as _;
                let now = progress(&train);
                assert!(now >= last && now - last <= 0.00348, "jump at tick {tick}");
                if (17..=355).contains(&tick) {
                    assert!(now > last);
                }
                last = now;
            }
            assert_eq!(last, 1.);
        }
    }
}
