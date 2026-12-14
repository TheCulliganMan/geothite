use std::collections::HashSet;

use super::{CAST, find};

#[test]
fn every_regional_walker_has_one_valid_design() {
    let mut sources = HashSet::new();
    for design in CAST {
        let id = design.source;
        assert!(
            id.starts_with("mn_") && sources.insert(id),
            "invalid or duplicate {id}"
        );
        assert_eq!(find(id).map(|look| look.source), Some(id));
        for scale in [design.height, design.width] {
            assert!(scale.is_finite() && scale > 0.0, "{id} scale {scale}");
        }
        for color in [
            design.skin,
            design.hair_color,
            design.top,
            design.bottom,
            design.trim,
            design.accent,
            design.boots,
        ] {
            assert!(color <= 0xffffff, "{id} invalid RGB swatch {color:#x}");
        }
    }
    assert!(sources.remove("mn_player_m") && sources.remove("mn_player_f"));
    assert_eq!(
        sources.len(),
        79,
        "regional NPCs, excluding the player bases"
    );
    assert!(
        find("officer").is_none(),
        "stock actors keep their own artwork"
    );
}

#[test]
fn six_distinct_frames_per_walker_keep_the_head_still_and_move_the_feet() {
    let mut frames = HashSet::new();
    for design in CAST {
        let sheet = design.walking_sheet(None);
        let id = design.source;
        for (facing, other) in design.alternate_strides(None).iter().enumerate() {
            let step = &sheet[facing + 3];
            assert_eq!(&step[..10 * 16 * 4], &other[..10 * 16 * 4], "{id} turned");
            assert_ne!(&step[14 * 16 * 4..], &other[14 * 16 * 4..], "{id} slid");
            assert_connected(other.as_chunks::<4>().0, id, 6 + facing);
        }
        for (pose, frame) in sheet.iter().enumerate() {
            assert!(
                frames.insert(*frame),
                "{id} pose {pose} repeats another frame"
            );
            let pixels = frame.as_chunks::<4>().0;
            assert!(
                pixels.iter().all(|pixel| matches!(pixel[3], 0 | 255)),
                "{id} pose {pose} has a partially transparent pixel"
            );
            assert!(
                pixels[15 * 16..].iter().any(|p| p[3] != 0),
                "{id} pose {pose} floats"
            );
            assert_connected(pixels, id, pose);
        }
        for facing in 0..3 {
            let idle = &sheet[facing];
            let step = &sheet[facing + 3];
            assert_eq!(
                &idle[..10 * 16 * 4],
                &step[..10 * 16 * 4],
                "{id} facing {facing} head moved"
            );
            assert_ne!(
                &idle[14 * 16 * 4..],
                &step[14 * 16 * 4..],
                "{id} facing {facing} feet stayed still"
            );
        }
    }
}

fn assert_connected(pixels: &[[u8; 4]], id: &str, pose: usize) {
    // Include diagonal neighbors so a one-pixel curve such as a wheel rim is continuous.
    let first = pixels
        .iter()
        .position(|p| p[3] != 0)
        .expect("walking sprite reaches the ground");
    let mut pending = vec![first];
    let mut visited = [false; 16 * 16];
    while let Some(index) = pending.pop() {
        if visited[index] || pixels[index][3] == 0 {
            continue;
        }
        visited[index] = true;
        let (x, y) = (index % 16, index / 16);
        for row in y.saturating_sub(1)..=(y + 1).min(15) {
            for col in x.saturating_sub(1)..=(x + 1).min(15) {
                pending.push(row * 16 + col);
            }
        }
    }
    for (i, pixel) in pixels.iter().enumerate() {
        assert!(
            pixel[3] == 0 || visited[i],
            "{id} pose {pose} detached pixel at {},{}",
            i % 16,
            i / 16
        );
    }
}
