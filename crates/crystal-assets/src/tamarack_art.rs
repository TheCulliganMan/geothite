//! Keep the professor's two presentation slots in sync across Minnesota editions.
//! Only decoded pixels change. The verified archive and its save identity stay intact.

use sha2::{Digest, Sha256};

use crate::cast_pixels;

const ID: &str = "mn_prof_tamarack";

/// The two sheets used by the professor in Minnesota.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Sheet {
    /// Six 16×16 poses, with right-facing profiles mirrored at draw time.
    Field,
    /// The 56×56 trainer image used in the welcome and conversations.
    Portrait,
}

impl Sheet {
    /// Return the current RGBA grid from the same source used to publish the Cast pack.
    ///
    /// # Panics
    /// Panics if the bundled grid violates its identity, palette or pose contract.
    pub fn pixels(self) -> Vec<u8> {
        let grid = match self {
            Self::Field => cast_pixels::field(
                ID,
                include_bytes!(
                    "../../../planning/minnesota/npcs/northstar-v02/field/mn_prof_tamarack.json"
                ),
            ),
            Self::Portrait => cast_pixels::portrait(
                ID,
                include_bytes!(
                    "../../../planning/minnesota/npcs/northstar-v02/portraits/mn_prof_tamarack.json"
                ),
            ),
        };
        grid.expect("validated Professor Tamarack artwork")
            .into_flattened()
    }

    /// Replace a retired drawing in a decoded RGBA buffer and report whether it changed.
    /// Supply the expanded RGB palette for a four-ink bank and `None` for a color PNG.
    /// Unknown drawings and custom palette edits keep their own pixels.
    ///
    /// # Panics
    /// Panics if the replacement grid fails validation in [Self::pixels].
    pub fn refresh(self, rgba: &mut [u8], palette: Option<&[[u8; 3]; 4]>) -> bool {
        if !self.is_predecessor(rgba, palette) {
            return false;
        }
        rgba.copy_from_slice(&self.pixels());
        true
    }

    fn is_predecessor(self, rgba: &[u8], palette: Option<&[[u8; 3]; 4]>) -> bool {
        let mut digest = Sha256::new();
        if let Some(colors) = palette {
            digest.update(colors.as_flattened());
        }
        digest.update(rgba);
        let hash = format!("{:x}", digest.finalize());
        match (self, palette) {
            // Original station art, shipped Trainers sheet, then the revised native bank.
            (Self::Field, Some(_)) => matches!(
                hash.as_str(),
                "a6b191d0d8b7a21c18871fa0996357d0ab3bc28e6f51d355dbbb066a8f23336e"
                    | "1c8be4c16471f2870df1fc8826d65162cf562f950a48aea713e622c1221e2068"
                    | "3d3467e22d29c95500aa92f223ec2b6b24a33f8fc63b15420e0b1318451d4e54"
            ),
            // Opening, portrait revisions (including the waist-up editions),
            // Portrait Cast, and Northstar Trainers.
            (Self::Portrait, Some(_)) => matches!(
                hash.as_str(),
                "7ebc292ad8bea39e0523fd808c9ad6052bc781d76ac7560bb7ccf9e6ca8d4d40"
                    | "55a4434024be5acd25b17919b993c14cdf7924a58cd8708c5b02abf45d01833d"
                    | "f70d983ccaecf8ec8bbc9e8dbd74eba2fe94f6bf9c9c118dda341f8a2ba8d455"
                    | "c9f7ade0c3b9abed95da63e9a559782dcca97d15bc913513a6ea57b09c74bbd1"
                    | "8f9061d7baea3c8dfa9780d9fb9254c0d41daf853a6f8d9692915e04ec767649"
                    | "26c31382ba31bc028613b1702d0d68ebeb57206b9190d3a691ac297231c92820"
                    | "408e36735cc16d09a9115018bba11a7b295652c908d7ed331610b094ebfc3edb"
            ),
            // Both the released Cast sheet and its later field-only redraw.
            (Self::Field, None) => matches!(
                hash.as_str(),
                "f6529c37d77a9321aad9cbad30b2eb37388c698316a788cf23888558c124a20f"
                    | "c499bfabc657a452cb7d9039224beb29d261a512b272332be0723cd68030ca14"
            ),
            (Self::Portrait, None) => matches!(
                hash.as_str(),
                "d366ede8aaaeeed1664e15223a6191a481e6f5f9e589f204c334582528fc7b44"
                    | "4003eea330b3bfd2170c4a65bf7c5080416103323a7487c7540d34fc2cb15765"
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use anyhow::{Context, Result};

    use super::Sheet;
    use crate::minnesota_native_npc;
    use crate::minnesota_sprite_sheet::MinnesotaSheet;

    #[test]
    fn tamarack_revises_only_known_pixels_and_palette() -> Result<()> {
        let palette = [[255; 3], [214, 198, 198], [90, 123, 66], [0; 3]];
        for source in [
            include_str!(
                "../../../planning/minnesota/npcs/tamarack-ice/01-tamarack/native-pixels-v4.json"
            ),
            include_str!(
                "../../../planning/minnesota/npcs/portrait-faces-v03/tamarack/native-pixels-v1.json"
            ),
            include_str!(
                "../../../planning/minnesota/npcs/northstar-v01/cast/mn_prof_tamarack.json"
            ),
        ] {
            let files = minnesota_native_npc::compile(source, None)?;
            for (folder, slot) in [("sprites", Sheet::Field), ("trainers", Sheet::Portrait)] {
                let path = format!("gfx/{folder}/mn_prof_tamarack.png");
                let sheet = MinnesotaSheet::from_png(&files[&path])?;
                let mut rgba = Vec::new();
                for y in 0..sheet.height {
                    for x in 0..sheet.width {
                        rgba.extend(sheet.pixel(x, y).context("native pixel")?);
                        rgba.push(sheet.alpha(x, y).context("native alpha")?);
                    }
                }
                let mut recolored = palette;
                recolored[1][0] += 1;
                assert!(!slot.refresh(&mut rgba, Some(&recolored)));
                rgba[3] ^= 255;
                assert!(!slot.refresh(&mut rgba, Some(&palette)));
                rgba[3] ^= 255;
                assert!(slot.refresh(&mut rgba, Some(&palette)), "{path}");
                assert_eq!(rgba, slot.pixels());
                assert!(!slot.refresh(&mut rgba, None), "current art must be stable");
                assert!(rgba.as_chunks::<4>().0.contains(&[0x39, 0x79, 0x5f, 255]));
            }
        }
        Ok(())
    }
}
