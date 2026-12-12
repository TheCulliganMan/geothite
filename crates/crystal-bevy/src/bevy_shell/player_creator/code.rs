// Twelve-symbol share codes contain appearance choices only, in save-file order.

use super::PlayerAppearance;

pub(super) const SYMBOLS: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";
const MASK: u64 = 0x002d_71b4_0c96_e835;
const PAYLOAD: usize = 11;

// Every odd weight is invertible modulo 32, so changing any one symbol
// always changes the required check digit.
fn checksum(digits: &[usize; PAYLOAD]) -> usize {
    digits
        .iter()
        .enumerate()
        .map(|(i, digit)| (2 * i + 1) * digit)
        .sum::<usize>()
        % SYMBOLS.len()
}

/// Encodes a valid design as twelve uppercase characters, without separators.
pub(super) fn encode(appearance: PlayerAppearance) -> String {
    debug_assert!(appearance.is_valid());
    let mut packed = 0_u64;
    for row in 0..PlayerAppearance::CHOICES.len() {
        packed = (packed << 3) | u64::from(appearance.value(row));
    }
    packed ^= MASK;
    let mut digits = [0; PAYLOAD];
    for digit in digits.iter_mut().rev() {
        *digit = (packed & 31) as usize;
        packed >>= 5;
    }
    let mut code = String::with_capacity(PAYLOAD + 1);
    for digit in digits {
        code.push(char::from(SYMBOLS[digit]));
    }
    code.push(char::from(SYMBOLS[checksum(&digits)]));
    code
}

/// Accepts plain or 4-4-4 grouped codes, ignoring ASCII letter case.
/// Invalid codes leave the caller's draft untouched.
pub(super) fn decode(code: &str) -> Option<PlayerAppearance> {
    let grouped = match code.len() {
        12 => false,
        14 => true,
        _ => return None,
    };
    let mut input = code.bytes();
    let mut digits = [0; PAYLOAD];
    for (i, digit) in digits.iter_mut().enumerate() {
        if grouped && matches!(i, 4 | 8) && input.next()? != b'-' {
            return None;
        }
        let symbol = input.next()?.to_ascii_uppercase();
        *digit = SYMBOLS.iter().position(|&candidate| candidate == symbol)?;
    }
    // Eleven base32 symbols carry 55 bits. The first bit must be zero.
    if digits[0] >= 16 || input.next()?.to_ascii_uppercase() != SYMBOLS[checksum(&digits)] {
        return None;
    }
    let mut packed = digits
        .iter()
        .fold(0_u64, |n, &digit| (n << 5) | digit as u64)
        ^ MASK;
    let mut appearance = PlayerAppearance::default();
    for (row, choices) in PlayerAppearance::CHOICES.iter().enumerate().rev() {
        let value = (packed & 7) as u8;
        if usize::from(value) >= choices.len() {
            return None;
        }
        // Cycling wraps, so range-check the original three bits first.
        appearance.cycle(row, value as i8 - appearance.value(row) as i8);
        packed >>= 3;
    }
    Some(appearance)
}

#[cfg(test)]
mod tests {
    use super::{PlayerAppearance, SYMBOLS, decode, encode};

    #[test]
    fn player_creator_codes_are_stable_across_clients() {
        let mut design = PlayerAppearance::default();
        assert_eq!(encode(design), "BBHPG69DT1NB");
        assert_eq!(decode("bbhp-g69d-t1nb"), Some(design));
        let choices = [5, 4, 7, 2, 6, 3, 1, 4, 2, 1, 3, 2, 4, 1, 7, 5, 3, 1];
        for (row, value) in choices.into_iter().enumerate() {
            design.cycle(row, value);
        }
        assert_eq!(encode(design), "0CTGWEZSXVC0");
        assert_eq!(decode("0CTGWEZSXVC0"), Some(design));
    }

    #[test]
    fn player_creator_codes_roundtrip_every_choice() {
        assert_eq!(PlayerAppearance::CHOICES.len(), 18);
        let mut design = PlayerAppearance::default();
        for (row, choices) in PlayerAppearance::CHOICES.iter().enumerate() {
            assert!(choices.len() <= 8);
            for _ in *choices {
                design.cycle(row, 1);
                assert_eq!(decode(&encode(design)), Some(design));
            }
        }
    }

    #[test]
    fn player_creator_codes_reject_every_single_symbol_typo() {
        let original = *b"0CTGWEZSXVC0";
        for (i, &expected) in original.iter().enumerate() {
            for &symbol in SYMBOLS {
                if symbol != expected {
                    let mut altered = original;
                    altered[i] = symbol;
                    let code = std::str::from_utf8(&altered).expect("ASCII symbols");
                    assert_eq!(decode(code), None, "{code}");
                }
            }
        }
    }

    #[test]
    fn player_creator_codes_reject_noncanonical_data() {
        for code in [
            "VBHPG69DT1NV", // Valid checksum, unused high bit set.
            "5BHPG69DT1N5", // Valid checksum, nonexistent skin option.
            "BBHPG69DT1N",
            "BBHPG69DT1NBB",
            "BBHPG-69D-T1NB",
            "BBHPG69DT1NO",
            "BBHPG69DT1é",
        ] {
            assert_eq!(decode(code), None, "{code}");
        }
    }
}
