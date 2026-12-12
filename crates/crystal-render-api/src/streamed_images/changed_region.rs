pub(super) type Rect = [usize; 4];

// Only the edges of a changed run need individual byte comparisons. Long
// equal runs (usually land either side of a lake) can use slice equality.
fn changed_span(old: &[u8], new: &[u8]) -> Option<(usize, usize)> {
    const STEP: usize = 64;
    let first = old
        .chunks(STEP)
        .zip(new.chunks(STEP))
        .position(|(a, b)| a != b)?;
    let last = old
        .chunks(STEP)
        .zip(new.chunks(STEP))
        .rposition(|(a, b)| a != b)?;
    let edge = |block: usize| {
        let start = block * STEP;
        let end = (start + STEP).min(old.len());
        old[start..end].iter().zip(&new[start..end])
    };
    let left = first * STEP + edge(first).position(|(a, b)| a != b)?;
    let right = last * STEP + edge(last).rposition(|(a, b)| a != b)?;
    Some((left / 4, right / 4 + 1))
}

/// Bound distant updates independently. A pair of ripples on opposite
/// shores should not cause a full atlas transfer. Cap calls on dense updates.
pub(super) fn changes(before: &[u8], after: &[u8], width: usize) -> Vec<Rect> {
    assert!(width > 0);
    assert_eq!(before.len(), after.len());
    assert_eq!(after.len() % (width * 4), 0);
    let height = after.len() / (width * 4);
    let mut result = Vec::new();
    // At most 8x8 upload regions, even for larger connected views.
    let side = width.max(height).div_ceil(8).max(256);
    for y in (0..height).step_by(side) {
        for x in (0..width).step_by(side) {
            let mut left = width;
            let mut right = 0;
            let mut top = height;
            let mut bottom = 0;
            for row in y..(y + side).min(height) {
                let start = (row * width + x) * 4;
                let end = start + (width - x).min(side) * 4;
                let old = &before[start..end];
                let new = &after[start..end];
                if old != new
                    && let Some((a, b)) = changed_span(old, new)
                {
                    left = left.min(x + a);
                    right = right.max(x + b);
                    top = top.min(row);
                    bottom = row + 1;
                }
            }
            if bottom > top {
                result.push([left, top, right - left, bottom - top]);
            }
        }
    }
    if result.len() > 1 {
        let area: usize = result.iter().map(|[_, _, w, h]| w * h).sum();
        if area * 4 >= width * height * 3 {
            return vec![[0, 0, width, height]];
        }
    }
    result
}

pub(super) fn update(before: &mut [u8], after: &[u8], width: usize) -> Vec<Rect> {
    let dirty = changes(before, after, width);
    for &[x, y, w, h] in &dirty {
        for row in y..y + h {
            let start = (row * width + x) * 4;
            let end = start + w * 4;
            before[start..end].copy_from_slice(&after[start..end]);
        }
    }
    dirty
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identical_surface_needs_no_gpu_upload() {
        let pixels = vec![127; 928 * 912 * 4];
        assert!(changes(&pixels, &pixels, 928).is_empty());
    }

    #[test]
    fn subrectangle_upload_reconstructs_every_pixel_including_alpha() {
        let before = vec![100; 17 * 13 * 4];
        for offsets in [
            vec![0],
            vec![before.len() - 1],
            vec![71, 290, 417],
            (0..before.len()).collect(),
        ] {
            let mut after = before.clone();
            for offset in offsets {
                after[offset] ^= 127;
            }
            let [x, y, w, h] = changes(&before, &after, 17)[0];
            let mut reconstructed = before.clone();
            for row in y..y + h {
                let start = (row * 17 + x) * 4;
                reconstructed[start..start + w * 4].copy_from_slice(&after[start..start + w * 4]);
            }
            assert_eq!(reconstructed, after);
        }
    }

    #[test]
    fn animation_patch_does_not_upload_the_entire_fullscreen_halo() {
        let before = vec![0; 928 * 912 * 4];
        let mut after = before.clone();
        for y in 400..408 {
            for x in 320..328 {
                after[(y * 928 + x) * 4 + 3] = 255;
            }
        }
        assert_eq!(changes(&before, &after, 928), [[320, 400, 8, 8]]);
    }

    #[test]
    fn distant_phase_changes_do_not_transfer_the_intervening_land() {
        let mut mirror = vec![0; 1728 * 1728 * 4];
        let mut pixels = mirror.clone();
        pixels[3] = 200;
        *pixels.last_mut().expect("last alpha") = 33;
        assert_eq!(
            update(&mut mirror, &pixels, 1728),
            [[0, 0, 1, 1], [1727, 1727, 1, 1]]
        );
        assert_eq!(mirror, pixels);
        assert!(update(&mut mirror, &pixels, 1728).is_empty());
    }

    #[test]
    fn updates_cross_block_and_byte_boundaries_without_stale_channels() {
        for (width, height) in [(17, 1), (513, 511), (928, 912), (2057, 41)] {
            let mut mirror = vec![0; width * height * 4];
            let mut pixels = mirror.clone();
            for step in [1023, 257, 64, 13, 1] {
                for i in (0..pixels.len()).step_by(step) {
                    pixels[i] ^= 83;
                }
                let rects = update(&mut mirror, &pixels, width);
                assert!((1..=64).contains(&rects.len()));
                assert_eq!(mirror, pixels);
                if step == 1 {
                    assert_eq!(rects, [[0, 0, width, height]]);
                }
            }
        }
    }
}
