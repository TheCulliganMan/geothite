//! White details and openings in four-ink trainer portraits.

/// Returns the row-major background mask for an opaque trainer or player PNG.
///
/// Pass the filename stem and identify palette zero before recoloring. Only
/// the reviewed ink layouts receive corrections. Other portraits use the
/// edge-connected background, and callers should retain explicit PNG alpha.
pub fn trainer_background(
    width: usize,
    height: usize,
    stem: &str,
    matches_background: impl Fn(usize) -> bool,
) -> Vec<bool> {
    let fingerprint = || super::fingerprint(width, height, &matches_background);
    let mut cropped: &[(usize, usize)] = &[];
    let mut seal = None;
    let openings: &[(usize, usize, usize)] = match (width, height, stem) {
        // Air below the arm and through the bars of the cage.
        (56, 56, "bird_keeper") if fingerprint() == 0x1b89_aaba => &[
            (33, 35, 1),
            (34, 36, 16),
            (41, 36, 2),
            (39, 38, 10),
            (44, 38, 12),
            (41, 39, 6),
            (43, 39, 6),
        ],
        (56, 56, "bruno") if fingerprint() == 0xbdb5_5651 => &[(17, 32, 42), (37, 32, 38)],
        (56, 56, "scientist") if fingerprint() == 0xa228_0158 => &[(38, 22, 32), (27, 39, 11)],
        (56, 56, "skier") if fingerprint() == 0x99bd_4054 => &[(33, 29, 39)],
        (56, 56, "swimmer_m") if fingerprint() == 0xbbc5_06c6 => &[(37, 11, 56)],
        (56, 56, "twins") if fingerprint() == 0x4973_11ee => &[(27, 23, 3), (27, 35, 28)],
        (56, 56, "whitney") if fingerprint() == 0x7b3d_419f => &[(35, 25, 6)],
        // One white pixel connects the background to the trousers or the
        // flashlight. Stop the fill there while keeping the original ink.
        (56, 56, "hiker") if fingerprint() == 0x8e3a_ae73 => {
            seal = Some(46 * width + 30);
            &[]
        }
        (56, 56, "officer") if fingerprint() == 0x5f06_cd8b => {
            seal = Some(33 * width + 20);
            &[]
        }
        // Shoulder, sleeve highlights and fingers cut by the bottom edge.
        (48, 48, "kris_back") if fingerprint() == 0x91ec_171b => {
            cropped = &[
                (4, 1),
                (6, 1),
                (8, 1),
                (10, 145),
                (17, 1),
                (19, 5),
                (37, 12),
            ];
            &[]
        }
        _ => &[],
    };
    super::mask(width, height, openings, cropped, &[], |i| {
        seal != Some(i) && matches_background(i)
    })
}

#[cfg(test)]
mod tests {
    use anyhow::{Context, Result};

    #[test]
    fn replacement_portraits_keep_their_own_outlines() {
        // Use an enclosed marking with the exact position and area of
        // Whitney's elbow gap, and a background running through both seals.
        let paper = |i: usize| {
            let (x, y) = (i % 56, i / 56);
            x == 20 || x == 30 || (35..38).contains(&x) && (25..27).contains(&y)
        };
        for name in ["whitney", "hiker", "officer"] {
            let mask = super::trainer_background(56, 56, name, paper);
            assert!(!mask[25 * 56 + 35], "{name} lost an enclosed marking");
            assert!(
                mask[33 * 56 + 20] && mask[46 * 56 + 30],
                "{name} retained paper"
            );
        }
        let mask = super::trainer_background(48, 48, "kris_back", |i| i == 47 * 48 + 4);
        assert!(mask[47 * 48 + 4], "replacement has a gap at the crop");
    }

    #[test]
    #[ignore = "requires CRYSTAL_RENDER_TEST_PACK with the original trainer PNGs"]
    fn stock_trainer_masks_preserve_ink_and_clear_openings() -> Result<()> {
        let path = std::env::var_os("CRYSTAL_RENDER_TEST_PACK").context("trainer test pack")?;
        let pack = crate::read_verified_compiled_game_pack(path)?;
        for (stem, expected_paper) in [
            ("bird_keeper", 2108),
            ("bruno", 1473),
            ("scientist", 1974),
            ("skier", 1946),
            ("swimmer_m", 2131),
            ("twins", 1882),
            ("whitney", 2342),
            ("hiker", 1437),
            ("officer", 2209),
            ("kris_back", 939),
        ] {
            let folder = if stem == "kris_back" {
                "player"
            } else {
                "trainers"
            };
            let path = format!("gfx/{folder}/{stem}.png");
            let bytes = pack.runtime_files().get(&path).context(path)?;
            let png = image::load_from_memory(bytes)?.into_rgba8();
            let pixels = png.as_raw().as_chunks::<4>().0;
            let mask =
                super::trainer_background(png.width() as usize, png.height() as usize, stem, |i| {
                    pixels[i] == [255; 4]
                });
            assert_eq!(
                mask.iter().filter(|&&v| v).count(),
                expected_paper,
                "{stem}"
            );
            for (pixel, clear) in pixels.iter().zip(mask) {
                assert!(!clear || *pixel == [255; 4], "{stem} lost colored ink");
            }
        }
        Ok(())
    }
}
