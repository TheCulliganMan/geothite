//! Transparency for portraits whose background and white details share an ink.

// Native (x, y, area) for each opening. Check the area as well as the seed
// so a different drawing in a replacement pack keeps its white markings.
fn openings(species: &str, width: usize, height: usize) -> &'static [(usize, usize, usize)] {
    match (species, width, height) {
        // Between the paws and under the belly.
        ("verdigrim", 56, 56) => &[(15, 44, 30), (26, 44, 7)],
        // The hollow torso, and the space between the fingers on the front.
        ("kettlurk", 56, 56) => &[(30, 32, 42), (46, 45, 6)],
        ("kettlurk", 48, 48) => &[(21, 39, 73)],
        // The root ring and two small gaps between feet.
        ("beetynamo", 56, 56) => &[(25, 36, 127), (20, 47, 1), (36, 49, 2)],
        // Between the boughs and flame-bearing branches. The white cores
        // of the flames and the eyes are separate regions.
        ("pyropine", 56, 56) => &[
            (29, 6, 5),
            (35, 20, 18),
            (14, 28, 31),
            (41, 38, 1),
            (42, 39, 1),
            (37, 41, 1),
            (38, 42, 1),
        ],
        ("pyropine", 48, 48) => &[(32, 23, 6), (11, 33, 4)],
        _ => &[],
    }
}

/// Returns a row-major mask of background pixels connected along shared edges.
///
/// Pass a lowercase species token for a native Pokémon portrait, or `None`
/// to clear just the border-connected background. The predicate identifies
/// the background ink before any palette substitutions.
pub fn background(
    width: usize,
    height: usize,
    species: Option<&str>,
    matches_background: impl Fn(usize) -> bool,
) -> Vec<bool> {
    if width == 0 || height == 0 {
        return Vec::new();
    }
    let len = width * height;
    let mut clear = vec![false; len];
    let mut region = Vec::new();
    let mut fill = |start: usize, expected: Option<usize>| {
        region.clear();
        let mut visit = |i: usize, region: &mut Vec<usize>| {
            if !clear[i] && matches_background(i) {
                clear[i] = true;
                region.push(i);
            }
        };
        visit(start, &mut region);
        let mut cursor = 0;
        while cursor < region.len() {
            let i = region[cursor];
            cursor += 1;
            if i >= width {
                visit(i - width, &mut region);
            }
            if i + width < len {
                visit(i + width, &mut region);
            }
            if !i.is_multiple_of(width) {
                visit(i - 1, &mut region);
            }
            if i % width + 1 < width {
                visit(i + 1, &mut region);
            }
        }
        if expected.is_some_and(|area| area != region.len()) {
            for &i in &region {
                clear[i] = false;
            }
        }
    };
    for x in 0..width {
        fill(x, None);
        fill(len - width + x, None);
    }
    for y in 1..height - 1 {
        fill(y * width, None);
        fill(y * width + width - 1, None);
    }
    if let Some(name) = species {
        for &(x, y, area) in openings(name, width, height) {
            fill(y * width + x, Some(area));
        }
    }
    clear
}

#[cfg(test)]
mod tests {
    use super::background;

    #[test]
    fn only_the_matching_portrait_loses_its_enclosed_background() {
        // A seven-pixel gap, a diagonally adjacent highlight and an eye.
        let white = |i: usize| {
            let (x, y) = (i % 56, i / 56);
            x == 0
                || (25..=26).contains(&x) && (43..=45).contains(&y)
                || matches!((x, y), (27, 44) | (28, 43) | (9, 16))
        };
        let mask = background(56, 56, Some("verdigrim"), white);
        assert!(mask[0]);
        assert!(mask[44 * 56 + 27]);
        assert!(!mask[43 * 56 + 28]);
        assert!(!mask[16 * 56 + 9]);
        assert_eq!(mask.iter().filter(|&&v| v).count(), 56 + 7);
        for species in [None, Some("kettlurk"), Some("beetynamo")] {
            assert!(!background(56, 56, species, white)[44 * 56 + 26]);
        }
        let changed = background(56, 56, Some("verdigrim"), |i| white(i) && i != 44 * 56 + 27);
        assert!(
            !changed[44 * 56 + 26],
            "different art retains its white ink"
        );
    }
}
