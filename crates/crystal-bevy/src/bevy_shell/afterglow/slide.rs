//! One fence trace drives movement, the barn's dotted trails and text hints.

use crystal_core::input::GameButton::{self, Down, Left, Right, Up};

const DIRECTIONS: [(GameButton, &str); 4] =
    [(Up, "UP"), (Down, "DOWN"), (Left, "LEFT"), (Right, "RIGHT")];

pub(in crate::bevy_shell) struct Path {
    pub(in crate::bevy_shell) stop: u8,
    // Includes the landing tile, excludes Oatlet's starting tile.
    pub(in crate::bevy_shell) tiles: u64,
}

pub(in crate::bevy_shell) fn trace(at: u8, gold: bool, key: GameButton) -> Option<Path> {
    let (dx, dy) = match key {
        Left => (-1, 0),
        Right => (1, 0),
        Up => (0, -1),
        Down => (0, 1),
        _ => return None,
    };
    let fences = super::fences(gold);
    let mut stop = at;
    let mut tiles = 0;
    loop {
        let x = i16::from(stop % 8) + dx;
        let y = i16::from(stop / 8) + dy;
        if !(0..8).contains(&x) || !(0..5).contains(&y) {
            break;
        }
        let next = (x + 8 * y) as u8;
        if fences.contains(&next) {
            break;
        }
        stop = next;
        tiles |= 1u64 << stop;
    }
    (stop != at).then_some(Path { stop, tiles })
}

pub(in crate::bevy_shell) fn paths(
    at: u8,
    gold: bool,
) -> impl Iterator<Item = (&'static str, Path)> {
    DIRECTIONS
        .into_iter()
        .filter_map(move |(key, name)| trace(at, gold, key).map(|path| (name, path)))
}

pub(super) fn hint(at: u8, feed: u64, gold: bool) -> String {
    use std::fmt::Write as _;

    let mut text = format!("{} HAY LEFT.", feed.count_ones());
    for (name, path) in paths(at, gold) {
        let bales = (feed & path.tiles).count_ones();
        write!(text, " {name} {}", path.tiles.count_ones()).expect("writing to String");
        if bales > 0 {
            write!(text, " (+{bales} HAY)").expect("writing to String");
        }
    }
    text
}

#[cfg(test)]
mod tests {
    use crystal_core::input::GameButton::{A, Down, Left, Right, Up};

    use super::{hint, trace};

    #[test]
    fn paths_stop_before_fences_and_never_wrap_around_edges() {
        assert!(trace(0, false, Up).is_none());
        assert!(trace(7, true, Right).is_none());
        assert!(trace(8, false, Left).is_none());
        assert!(trace(3, false, Right).is_none());
        assert!(trace(0, false, A).is_none());
        assert_eq!(trace(0, false, Right).expect("open lane").stop, 3);
        assert_eq!(trace(0, true, Right).expect("gold lane").stop, 2);
    }

    #[test]
    fn a_slide_collects_hay_in_transit_and_at_the_stop() {
        let path = trace(7, false, Down).expect("right edge is clear");
        assert_eq!(path.stop, 39);
        let feed = (1 << 15) | (1 << 39) | (1 << 5);
        assert_eq!(feed & !path.tiles, 1 << 5);
        let text = hint(7, feed, false);
        assert!(text.contains("DOWN 4 (+2 HAY)"));
        assert!(text.contains("LEFT 2 (+1 HAY)"));
    }
}
