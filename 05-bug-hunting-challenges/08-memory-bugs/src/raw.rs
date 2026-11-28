use std::{ops::Range, ptr};

pub(crate) fn move_bytes(buffer: &mut [u8], source: Range<usize>, destination: usize) {
    assert!(source.start <= source.end && source.end <= buffer.len());
    let len = source.end - source.start;
    assert!(destination <= buffer.len() && len <= buffer.len() - destination);
    if len == 0 {
        return;
    }
    let base = buffer.as_mut_ptr();

    // SAFETY: Both checked ranges stay within the same exclusively borrowed
    // allocation. The slice guarantees initialized u8 values, and u8 has
    // alignment 1. ptr::copy allows overlap and no references are constructed.
    unsafe {
        ptr::copy(base.add(source.start), base.add(destination), len);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copy_matches_slice_model() {
        let original = *b"abcdefgh";
        for from in 0..=original.len() {
            for end in from..=original.len() {
                for destination in 0..=original.len() - (end - from) {
                    let mut actual = original;
                    let mut expected = original;
                    move_bytes(&mut actual, from..end, destination);
                    expected.copy_within(from..end, destination);
                    assert_eq!(actual, expected);
                }
            }
        }
    }

    #[test]
    fn empty_moves_are_noops() {
        move_bytes(&mut [], 0..0, 0);
        let mut input = *b"abcd";
        move_bytes(&mut input, 4..4, 4);
        assert_eq!(&input, b"abcd");
    }
}
