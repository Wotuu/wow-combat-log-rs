//! Finding a line's separators 64 bytes at a time.

const WINDOW: usize = 64;

/// The bits of the bytes in `window` that equal one of `needles`, the first byte lowest.
///
/// Every byte is compared with every needle, without a branch, so that the compiler does it for
/// 16 bytes in one instruction.
#[inline(always)]
fn window_mask<const N: usize>(window: &[u8; WINDOW], needles: [u8; N]) -> u64 {
    let hits = window.map(|byte| {
        needles
            .iter()
            .fold(0, |hit, &needle| hit | u8::from(byte == needle))
    });

    let mut mask = 0;
    for (index, eight_hits) in hits.as_chunks::<8>().0.iter().enumerate() {
        // The multiplication moves the lowest bit of each of the 8 bytes into the highest byte
        let bits = u64::from_le_bytes(*eight_hits).wrapping_mul(0x0102_0408_1020_4080) >> 56;
        mask |= bits << (index * 8);
    }

    mask
}

/// Calls `found` with the position of every byte that equals one of `needles`, in order. No needle
/// may be a NUL byte: the last window is filled up with those.
#[inline(always)]
pub(crate) fn for_each_position<const N: usize>(
    bytes: &[u8],
    needles: [u8; N],
    mut found: impl FnMut(usize),
) {
    let mut start = 0;
    while start < bytes.len() {
        let rest = &bytes[start..];
        let mut filled = [0; WINDOW];
        let window = match rest.first_chunk() {
            Some(window) => window,
            None => {
                filled[..rest.len()].copy_from_slice(rest);
                &filled
            }
        };

        // Calling `found` from two places inlines it twice, which costs 9% of a whole parse
        let mut mask = window_mask(window, needles);
        while mask != 0 {
            found(start + mask.trailing_zeros() as usize);
            mask &= mask - 1;
        }
        start += WINDOW;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NEEDLES: [u8; 6] = *b",\"[]()";

    fn positions(bytes: &[u8]) -> Vec<usize> {
        let mut positions = Vec::new();
        for_each_position(bytes, NEEDLES, |position| positions.push(position));

        positions
    }

    #[test]
    fn for_each_position_given_one_needle_at_every_offset_and_length_returns_it() {
        for length in 0..=3 * WINDOW {
            assert_eq!(positions(&vec![b'.'; length]), [], "{length}");
            for index in 0..length {
                let mut bytes = vec![b'.'; length];
                bytes[index] = NEEDLES[index % NEEDLES.len()];

                assert_eq!(positions(&bytes), [index], "{length}");
            }
        }
    }

    #[test]
    fn for_each_position_given_every_byte_value_returns_the_needles_in_order() {
        for step in (1..256).step_by(2) {
            let bytes: Vec<u8> = (0..300).map(|index| (index * step) as u8).collect();
            let expected: Vec<usize> = (0..bytes.len())
                .filter(|&index| NEEDLES.contains(&bytes[index]))
                .collect();

            assert!(expected.len() >= NEEDLES.len());
            assert_eq!(positions(&bytes), expected, "{step}");
        }
    }
}
