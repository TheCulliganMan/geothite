//! Original Winona clinic's red roof remains low and does not grow taller
//! when it snows. Values in exact 8px source units.
pub(super) const HIP: (f32, f32, f32) = (1.12, 2.67, 1.95);
pub(super) const RED: [f32; 3] = [0.55, 0.069, 0.045];
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn original_low_roof_supports_full_raised_heart() {
        let (inset, run, rise) = HIP;
        let length = run.hypot(rise);
        // Existing raised heart extends -1.07..+0.88 × 1.08 on the sloped
        // south face, not beyond the eave or past the shared ridge.
        assert!(length * 0.46 - 1.07 * 1.08 > 0.2);
        assert!(length * 0.46 + 0.88 * 1.08 < length - 0.2);
        assert!(inset < 1.5 && run < 4. && rise < 2.1 && rise > 1.5);
        assert!(RED[0] > 6. * RED[1] && RED[0] > 10. * RED[2]);
    }
}
