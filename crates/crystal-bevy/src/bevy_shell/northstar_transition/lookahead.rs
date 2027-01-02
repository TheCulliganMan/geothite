//! Predict only pixels. The controller still selects the exact cel to display.

use bevy::tasks::{AsyncComputeTaskPool, Task, futures_lite::future};

use super::{Cel, REVEAL_FRAMES, Style};

// One frame for normal pacing and one for a double tick. The longest
// dimension is capped at 512 and the shortest at 144, or 576 KiB total.
#[derive(Default)]
pub(in crate::bevy_shell) struct Frames(Vec<(Cel, Task<Vec<u8>>)>);

fn following(mut cel: Cel) -> Option<Cel> {
    if cel.still || cel.card.is_some() || matches!(cel.style, Style::Duel(_)) {
        return None;
    }
    // The length of a hold is unknown. Retain the next normal frame while
    // the live painter animates the glint, then resume the ordinary iris.
    cel.hold_ticks = 0;
    if cel.frame < cel.duration {
        cel.frame += 1;
    } else if cel.reveal + 1 < REVEAL_FRAMES {
        cel.reveal += 1;
    } else {
        return None;
    }
    Some(cel)
}

impl Frames {
    pub(super) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub(super) fn clear(&mut self) {
        self.0.clear();
    }

    pub(super) fn advance(&mut self, current: Cel, landing: bool) -> Option<Vec<u8>> {
        let first = following(current).map(|next| if landing { current } else { next });
        let upcoming = [first, first.and_then(following)];
        let mut pixels = None;
        // The full key includes encounter generation, artwork, projection
        // size and motion settings. A late task never delays presentation.
        self.0.retain_mut(|(cel, task)| {
            if !landing && *cel == current {
                pixels = future::block_on(future::poll_once(task));
                return false;
            }
            upcoming.contains(&Some(*cel))
        });
        if let Some(pool) = AsyncComputeTaskPool::try_get()
            && pool.thread_num() >= 4
        {
            for cel in upcoming.into_iter().flatten() {
                if self.0.iter().any(|(queued, _)| *queued == cel) {
                    continue;
                }
                let task = pool.spawn(async move {
                    let _trace = crystal_voxel_view::loading_trace::span(
                        "battle.paint_overlay",
                        || serde_json::json!({"frame": cel.frame, "reveal": cel.reveal}),
                    );
                    cel.paint(None)
                });
                self.0.push((cel, task));
            }
        }
        pixels
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::UVec2;

    use super::{Cel, REVEAL_FRAMES, Style, following};

    #[test]
    fn held_intro_predicts_the_release_without_advancing_the_controller() {
        let held = Cel {
            generation: 7,
            style: Style::Aurora,
            card: None,
            size: UVec2::new(230, 144),
            frame: 54,
            duration: 55,
            hold_ticks: 17,
            reveal: 0,
            still: false,
        };
        let closed = following(held).expect("last opaque frame");
        assert_eq!((closed.frame, closed.hold_ticks, closed.reveal), (55, 0, 0));
        assert_eq!(following(closed).expect("iris").reveal, 1);
        assert!(following(Cel { reveal: REVEAL_FRAMES - 1, ..closed }).is_none());
        assert!(following(Cel { still: true, ..held }).is_none());
    }
}
