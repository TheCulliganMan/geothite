//! Exact authored Bungalow roof parts used by the two Mankato bluff homes.
//! Keep clear roof pigment and geometry untouched; an accumulated white
//! roof settles on the exposed clay courses and ridges above the roof deck.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Part {
    Other,
    Deck,
    Course,
    Ridge,
}
pub(super) fn role(name: &str) -> Part {
    if name.starts_with("Main deck") || name.starts_with("Cross gable deck") {
        Part::Deck
    } else if name.starts_with("Main overlapping clay tiles")
        || name.starts_with("Cross gable overlapping clay tiles")
        || name.starts_with("Copper drip")
    {
        Part::Course
    } else if name.starts_with("Capped ridge") || name.starts_with("Glazed ridge tile") {
        Part::Ridge
    } else {
        Part::Other
    }
}
pub(super) fn cover(
    bungalow: bool,
    variant: u8,
    snowy: bool,
    roof_material: bool,
    part: Part,
    height: f32,
    ny: f32,
) -> Option<[f32; 3]> {
    if !bungalow
        || !matches!(variant, 3 | 4)
        || !snowy
        || !roof_material
        || height <= 2.5
        || !ny.is_finite()
    {
        return None;
    }
    let exposed = match part {
        Part::Deck => ny > 0.40,
        Part::Course | Part::Ridge => ny > -0.20,
        Part::Other => false,
    };
    if !exposed {
        return None;
    }
    // The tiny relief still has real normal and shadow variation. Do not
    // blend back in the summer slate/berry pigment on winter tile edges.
    let t = (ny * 0.5 + 0.5).clamp(0., 1.);
    Some([0.81 + 0.055 * t, 0.88 + 0.045 * t, 0.94 + 0.04 * t])
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_glb_roles_keep_white_courses_but_not_vertical_wall_or_underside() {
        assert_eq!(role("Cross gable overlapping clay tiles.005"), Part::Course);
        assert_eq!(role("Glazed ridge tile.001"), Part::Ridge);
        assert_eq!(role("Cross gable deck.003"), Part::Deck);
        assert_eq!(role("Timber roof of covered porch"), Part::Other);
        for v in [3, 4] {
            for p in [Part::Course, Part::Ridge] {
                for ny in [-0.19, 0., 0.35, 0.87, 1.] {
                    let c = cover(true, v, true, true, p, 4., ny).unwrap();
                    assert!(c[0] >= 0.81 && c[2] >= 0.94);
                }
                assert!(cover(true, v, true, true, p, 4., -0.8).is_none());
                assert!(cover(true, v, false, true, p, 4., 1.).is_none());
                assert!(cover(false, v, true, true, p, 4., 1.).is_none());
                assert!(cover(true, v, true, false, p, 4., 1.).is_none());
            }
            assert!(cover(true, v, true, true, Part::Deck, 4., 0.7).is_some());
            assert!(cover(true, v, true, true, Part::Deck, 4., 0.).is_none());
            assert!(cover(true, v, true, true, Part::Other, 4., 1.).is_none());
        }
        for v in [0, 1, 2, 5, 6] {
            assert!(cover(true, v, true, true, Part::Course, 4., 1.).is_none());
        }
    }
}
