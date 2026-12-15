//! Transparency and native ink corrections for portraits with shared white ink.

mod back_edges;
mod pokemon;
mod shading;
mod trainers;

use shading::Change;
pub use trainers::trainer_background;

// Fingerprint only the location of ink zero, before recoloring. The same
// silhouette is valid in every palette, but a redraw needs its own review.
fn fingerprint(width: usize, height: usize, paper: impl Fn(usize) -> bool) -> u32 {
    let mut crc = flate2::Crc::new();
    let mut row = vec![0; width];
    for y in 0..height {
        for (x, value) in row.iter_mut().enumerate() {
            *value = u8::from(paper(y * width + x));
        }
        crc.update(&row);
    }
    crc.sum()
}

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

// White ink cut off by the lower edge of the 48px back portrait. Each pair
// is the leftmost column on the cut and the exact connected area, in pixels.
// The same edge can also cut through empty space between a body and a tail.
fn cropped_ink(species: &str) -> &'static [(usize, usize)] {
    match species {
        "babehemoth" => &[(5, 320), (43, 1)],
        "birchit" => &[(8, 110), (19, 2)],
        "buttermuse" => &[(3, 9), (6, 1), (12, 5), (26, 11), (33, 5), (44, 10)],
        "cacheek" => &[(41, 42)],
        "castanake" => &[(43, 34)],
        "clinklaw" => &[(3, 3)],
        "crumcone" => &[(9, 117), (27, 238)],
        "cyprielle" => &[(10, 8), (24, 7), (42, 4)],
        "driftpeg" => &[(31, 9)],
        "flourgeist" => &[(21, 122), (43, 37)],
        "fortigard" => &[(43, 1)],
        "furrowbank" => &[(2, 24), (8, 9)],
        "goalossus" => &[(41, 1)],
        "greytag" => &[(43, 3)],
        "hareskift" => &[(2, 73), (4, 1), (6, 1), (21, 1), (23, 2)],
        "lutebrisk" => &[(2, 2), (4, 385), (8, 10)],
        "midgebit" => &[(2, 79), (26, 78), (31, 26)],
        "mothosaic" => &[(15, 3), (26, 21), (39, 5)],
        "pailbaron" => &[(10, 435)],
        "patchebee" => &[(11, 15)],
        "pathfang" => &[(34, 10)],
        "pikeling" => &[(32, 37)],
        "pikeman" => &[(20, 28)],
        "pipulse" => &[(42, 39)],
        "pitchwick" => &[(18, 5)],
        "plowzer" => &[(34, 296)],
        "polarisma" => &[(31, 12)],
        "pupump" => &[(32, 4)],
        "rekink" => &[(8, 1)],
        "reverloon" => &[(6, 9), (14, 5), (19, 1), (23, 7), (26, 1), (30, 1), (34, 1)],
        "revertail" => &[(5, 1), (9, 3), (11, 1), (16, 3), (23, 11)],
        "rillbow" => &[(18, 20), (27, 32), (34, 8), (45, 3)],
        "rimefoil" => &[
            (5, 26),
            (22, 7),
            (26, 2),
            (28, 4),
            (31, 1),
            (37, 21),
            (44, 5),
        ],
        "rimeguard" => &[(4, 1), (20, 50)],
        "rivetqueen" => &[(3, 10), (29, 5)],
        "shawlter" => &[(12, 387)],
        "shedstag" => &[(8, 117)],
        "sinknook" => &[(31, 24)],
        "siphlet" => &[(28, 3)],
        "skimnymph" => &[(3, 11), (36, 33)],
        "sludgeski" => &[(42, 177)],
        "squallfin" => &[(17, 43), (26, 44), (38, 55)],
        "stackajack" => &[(15, 1), (38, 1)],
        "thawbonnet" => &[(14, 34), (34, 1)],
        "torrout" => &[(14, 19), (30, 1), (33, 4), (36, 19), (40, 11)],
        "trailpup" => &[(34, 17)],
        "valorythm" => &[(6, 15), (16, 8), (22, 9), (40, 11)],
        "velvawn" => &[(2, 72)],
        "vernacape" => &[(2, 1), (9, 1), (16, 24), (20, 9), (25, 32)],
        "voyagear" => &[(12, 33), (34, 3)],
        "waywolf" => &[(17, 67), (37, 1)],
        "whitewhirl" => &[(20, 38), (29, 21), (36, 21)],
        "yodeloon" => &[(11, 10), (17, 15), (37, 3)],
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
    let Some(name) = species.filter(|_| (width, height) == (56, 56)) else {
        return mask(width, height, &[], &[], &[], matches_background);
    };
    let hash = fingerprint(width, height, &matches_background);
    let mut clear = mask(
        width,
        height,
        openings(name, width, height),
        &[],
        pokemon::front(name, hash),
        matches_background,
    );
    pokemon::restore_ink(name, width, hash, &mut clear);
    clear
}

/// Applies authored drawings, shading and eye corrections to matching portraits.
///
/// Pass the lowercase species name, one untouched row-major frame and the four
/// inks in native order. A replacement updates the original background mask
/// in place, with `true` for clear pixels. Pass `None` for ink-only exports.
/// Apply alternate palettes afterwards. Returns whether a correction applied.
/// A mask of the wrong length leaves both the pixels and the mask unchanged.
/// [`back_portrait`] already performs this step for masked backs.
pub fn finish_portrait<T: Copy + Eq>(
    species: &str,
    pixels: &mut [T],
    inks: [T; 4],
    clear: Option<&mut [bool]>,
) -> bool {
    if clear.as_ref().is_some_and(|mask| mask.len() != pixels.len()) {
        return false;
    }
    let change = shading::apply(species, pixels, inks, clear);
    let eyes = change != Some(Change::Replacement) && finish_front_eyes(species, pixels, inks);
    change.is_some() || eyes
}

fn finish_front_eyes<T: Copy + Eq>(species: &str, pixels: &mut [T], inks: [T; 4]) -> bool {
    const SIDE: usize = 56;
    if pixels.len() != SIDE * SIDE {
        return false;
    }
    let (expected, x, y) = match species {
        "pucklet" => (0x090a_c62d, 18, 44),
        "driftpeg" => (0x5a94_508b, 17, 39),
        "fencicle" => (0x017d_7049, 11, 40),
        "rimeguard" => (0x6118_2b88, 6, 41),
        _ => return false,
    };
    if fingerprint(SIDE, SIDE, |i| pixels[i] == inks[0]) != expected {
        return false;
    }
    let [white, light, shade, black] = inks;
    let start = y * SIDE + x;
    if species == "pucklet" {
        // Follow the lower rim, keeping the two inner corners level.
        pixels[start + 2] = white;
        pixels[start + SIDE + 3] = white;
        let bottom = start + 2 * SIDE;
        pixels[bottom..bottom + 5].copy_from_slice(&[black, black, white, white, light]);
        pixels[bottom + 8] = light;
    } else {
        // Clear isolated lid pixels before placing the shared 4 × 4
        // eye under each snowcap. Leave a single catchlight in the iris.
        if species == "driftpeg" {
            pixels[start - SIDE + 1..start - SIDE + 4].fill(white);
        } else if species == "rimeguard" {
            pixels[start - SIDE..start - SIDE + 3].copy_from_slice(&[white, light, light]);
            pixels[start - 1] = white;
        }
        let eye = [
            [white, white, black, black],
            [black, black, white, black],
            [black, black, black, black],
            [white, shade, shade, white],
        ];
        for (row, colors) in eye.iter().enumerate() {
            let i = start + row * SIDE;
            pixels[i..i + colors.len()].copy_from_slice(colors);
        }
    }
    true
}

/// Returns the background mask and finishes shading and cropped side contours.
/// White tails and markings that reach the bottom stay visible. Pass one
/// opaque, row-major back frame before recoloring, the lowercase species token
/// and the four inks in native order.
///
/// # Panics
/// Panics if the frame length differs from `width * height`.
pub fn back_portrait<T: Copy + Eq>(
    width: usize,
    height: usize,
    species: &str,
    pixels: &mut [T],
    inks: [T; 4],
) -> Vec<bool> {
    assert_eq!(pixels.len(), width * height);
    let [paper, _, _, outline] = inks;
    let matches_background = |i: usize| pixels[i] == paper;
    if (width, height) != (48, 48) {
        return mask(width, height, &[], &[], &[], matches_background);
    }
    let hash = fingerprint(width, height, matches_background);
    let mut clear = mask(
        width,
        height,
        openings(species, width, height),
        cropped_ink(species),
        pokemon::back(species, hash),
        matches_background,
    );
    pokemon::restore_ink(species, width, hash, &mut clear);
    let change = shading::apply(species, pixels, inks, Some(&mut clear));
    if change != Some(Change::Replacement) {
        back_edges::finish(species, hash, &mut clear, |i| pixels[i] = outline);
    }
    clear
}

fn mask(
    width: usize,
    height: usize,
    gaps: &[(usize, usize, usize)],
    ink: &[(usize, usize)],
    seeds: &[(u8, u8)],
    matches_background: impl Fn(usize) -> bool,
) -> Vec<bool> {
    if width == 0 || height == 0 {
        return Vec::new();
    }
    let len = width * height;
    let mut clear = vec![false; len];
    let mut preserved = Vec::new();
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
        } else if start >= len - width && ink.contains(&(start % width, region.len())) {
            // Leave this component visited until the entire edge is scanned.
            preserved.extend_from_slice(&region);
        }
    };
    for x in 0..width {
        fill(x, None);
    }
    for y in 1..height {
        fill(y * width, None);
        fill(y * width + width - 1, None);
    }
    // Only regions disconnected from the sky and sides can be cropped ink.
    for x in 0..width {
        fill(len - width + x, None);
    }
    for &(x, y, area) in gaps {
        fill(y * width + x, Some(area));
    }
    for &(x, y) in seeds {
        fill(usize::from(y) * width + usize::from(x), None);
    }
    for i in preserved {
        clear[i] = false;
    }
    clear
}

#[cfg(test)]
mod tests {
    use super::{back_portrait, background};

    #[test]
    fn new_front_drawings_keep_their_own_eyes() {
        let original = [1_u8; 56 * 56];
        for species in ["pucklet", "driftpeg", "fencicle", "rimeguard"] {
            let mut frame = original;
            assert!(!super::finish_portrait(species, &mut frame, [0, 1, 2, 3], None));
            assert_eq!(frame, original, "{species}");
        }
    }

    #[test]
    fn a_redrawn_portrait_can_put_white_ink_in_a_former_gap() {
        for (name, x, y) in [("dewdant", 16, 28), ("mosquitan", 22, 43)] {
            let mark = y * 56 + x;
            let mask = background(56, 56, Some(name), |i| i < 56 || i == mark);
            assert!(mask[0]);
            assert!(!mask[mark], "{name} lost a custom marking");
        }
    }

    #[test]
    fn cropped_tail_does_not_close_background_gaps() {
        // Birchit's large tail region reaches the bottom at column eight.
        // A separate bottom gap and the outside must still reveal the arena.
        let white = |i: usize| {
            let (x, y) = (i % 48, i / 48);
            x == 0 || ((8..18).contains(&x) && y >= 37) || x == 25 && y >= 43
        };
        let mut pixels: Vec<_> = (0..48 * 48).map(white).collect();
        let inks = [true, true, false, false];
        let mask = back_portrait(48, 48, "birchit", &mut pixels, inks);
        assert!(!mask[37 * 48 + 8]);
        assert!(!mask[47 * 48 + 17]);
        assert!(mask[47 * 48 + 25]);
        assert!(mask[47 * 48]);
        // A front view, an unrelated drawing, or a changed area must not match.
        assert!(background(48, 48, Some("birchit"), white)[47 * 48 + 8]);
        assert!(back_portrait(48, 48, "other", &mut pixels, inks)[47 * 48 + 8]);
        pixels[37 * 48 + 8] = false;
        let changed = back_portrait(48, 48, "birchit", &mut pixels, inks);
        assert!(changed[47 * 48 + 8]);
    }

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
