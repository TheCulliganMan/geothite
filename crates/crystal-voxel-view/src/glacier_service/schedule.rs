//! The passing train is local scenery. Only the ride script starts a trip.

use crystal_render_api::glacier_line::{STATIONS, station_distance};

const LAST: usize = STATIONS.len() - 1;
const DWELL: f32 = 5.0;
const RAMP: f32 = 2.5;
const SPEED: f32 = 1.85;

pub(super) struct Service {
    from: usize,
    to: usize,
    seconds: f32,
}

impl Service {
    // On the first view of this railway, put a train on the way into
    // the nearest depot. In the open country let it pass the observer.
    pub(super) fn arriving(near: f32) -> Self {
        let ahead = (1..=LAST)
            .find(|&i| station_distance(i) >= near)
            .unwrap_or(LAST);
        let (from, to) = if near - station_distance(ahead - 1) < 9. {
            (ahead, ahead - 1)
        } else {
            (ahead - 1, ahead)
        };
        let total = (station_distance(to) - station_distance(from)).abs();
        let remaining = (station_distance(to) - near).abs().clamp(6.5, total - 3.);
        Self {
            from,
            to,
            seconds: (total - remaining) / SPEED + RAMP * 0.5,
        }
    }

    fn duration(&self) -> f32 {
        (station_distance(self.to) - station_distance(self.from)).abs() / SPEED + RAMP
    }

    pub(super) fn advance(&mut self, delta: f32) -> f32 {
        self.seconds += delta;
        let change = self.duration() + DWELL;
        if self.seconds >= change {
            let east = self.to == 0 || (self.to != LAST && self.to > self.from);
            self.from = self.to;
            self.to = if east { self.from + 1 } else { self.from - 1 };
            self.seconds -= change;
        }
        let a = station_distance(self.from);
        let b = station_distance(self.to);
        let time = self.seconds;
        let left = self.duration() - time;
        let direction = (b - a).signum();
        let ramp = |t: f32| direction * SPEED * t * t / (2. * RAMP);
        if left <= 0. {
            b
        } else if left < RAMP {
            b - ramp(left)
        } else if time < RAMP {
            a + ramp(time)
        } else {
            a + direction * SPEED * (time - RAMP * 0.5)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{DWELL, LAST, SPEED, Service, station_distance};

    #[test]
    fn service_brakes_waits_and_reverses_only_at_the_two_termini() {
        let mut service = Service::arriving(station_distance(LAST));
        let mut previous = service.advance(0.);
        for destination in [4, 3, 2, 1, 0, 1, 2, 3, 4] {
            assert_eq!(service.to, destination);
            while service.seconds < service.duration() {
                let next = service.advance(0.05);
                assert!((next - previous).abs() <= SPEED * 0.05 + 0.0001);
                previous = next;
            }
            let stop = station_distance(destination);
            assert_eq!(previous, stop);
            assert_eq!(service.advance(DWELL - 0.1), stop);
            previous = service.advance(0.11);
            assert!((previous - stop).abs() < 0.002);
        }
    }
}
