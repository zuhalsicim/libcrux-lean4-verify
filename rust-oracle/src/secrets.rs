//! Exact portable Rust models of `crates/utils/secrets/src/int.rs`
//! (`celabshq/libcrux` commit `588e59bf8b186738e6bb51c0fa13341775fa6de9`, PR #1716).

use core::hint::black_box;

/// Exact model of `ct_mask32` (`crates/utils/secrets/src/int.rs:234-240`).
/// Returns `0xFFFF_FFFF` when `selector == 0`, and `0` otherwise.
#[inline(never)]
pub fn ct_mask32(selector: u8) -> u32 {
    let selector = black_box(selector);
    let is_non_zero = (!(selector as u32)).wrapping_add(1u32) >> 31;
    let is_non_zero = black_box(is_non_zero);
    is_non_zero.wrapping_sub(1)
}

/// Exact model of `ct_mask64` (`crates/utils/secrets/src/int.rs:243-249`).
/// Returns `0xFFFF_FFFF_FFFF_FFFF` when `selector == 0`, and `0` otherwise.
#[inline(never)]
pub fn ct_mask64(selector: u8) -> u64 {
    let selector = black_box(selector);
    let is_non_zero = (!(selector as u64)).wrapping_add(1u64) >> 63;
    let is_non_zero = black_box(is_non_zero);
    is_non_zero.wrapping_sub(1)
}

/// Branchless XOR-mask selection: returns `a` when `mask == 0`, `b` when `mask == !0`.
pub fn select_xor_u8(mask: u8, a: u8, b: u8) -> u8 {
    a ^ (mask & (a ^ b))
}

pub fn select_xor_u16(mask: u16, a: u16, b: u16) -> u16 {
    a ^ (mask & (a ^ b))
}

pub fn select_xor_u32(mask: u32, a: u32, b: u32) -> u32 {
    a ^ (mask & (a ^ b))
}

pub fn select_xor_u64(mask: u64, a: u64, b: u64) -> u64 {
    a ^ (mask & (a ^ b))
}

/// Upstream portable `Select::select` (`crates/utils/secrets/src/int.rs:253-283`).
pub fn select_u8(a: u8, b: u8, selector: u8) -> u8 {
    let mask = ct_mask32(selector) as u8;
    (mask & a) | (!mask & b)
}

pub fn select_u16(a: u16, b: u16, selector: u8) -> u16 {
    let mask = ct_mask32(selector) as u16;
    (mask & a) | (!mask & b)
}

pub fn select_u32(a: u32, b: u32, selector: u8) -> u32 {
    let mask = ct_mask32(selector);
    (mask & a) | (!mask & b)
}

pub fn select_u64(a: u64, b: u64, selector: u8) -> u64 {
    let mask = ct_mask64(selector);
    (mask & a) | (!mask & b)
}

/// Upstream portable `Swap::cswap` (`crates/utils/secrets/src/int.rs:287-325`).
pub fn cswap_u8(a: u8, b: u8, selector: u8) -> (u8, u8) {
    let mask = ct_mask32(selector) as u8;
    let dummy = !mask & (a ^ b);
    (dummy ^ a, dummy ^ b)
}

pub fn cswap_u16(a: u16, b: u16, selector: u8) -> (u16, u16) {
    let mask = ct_mask32(selector) as u16;
    let dummy = !mask & (a ^ b);
    (dummy ^ a, dummy ^ b)
}

pub fn cswap_u32(a: u32, b: u32, selector: u8) -> (u32, u32) {
    let mask = ct_mask32(selector);
    let dummy = !mask & (a ^ b);
    (dummy ^ a, dummy ^ b)
}

pub fn cswap_u64(a: u64, b: u64, selector: u8) -> (u64, u64) {
    let mask = ct_mask64(selector);
    let dummy = !mask & (a ^ b);
    (dummy ^ a, dummy ^ b)
}

/// Exact model of `ct_is_all_zero_u32` (`crates/utils/secrets/src/int.rs:170-175`).
#[inline(never)]
pub fn ct_is_all_zero_u32(acc: u32) -> u8 {
    let acc = black_box(acc);
    let is_non_zero = (acc | acc.wrapping_neg()) >> 31;
    let is_non_zero = black_box(is_non_zero);
    (1u32 ^ is_non_zero) as u8
}

/// Exact model of `ct_is_all_zero_u64` (`crates/utils/secrets/src/int.rs:180-185`).
#[inline(never)]
pub fn ct_is_all_zero_u64(acc: u64) -> u8 {
    let acc = black_box(acc);
    let is_non_zero = (acc | acc.wrapping_neg()) >> 63;
    let is_non_zero = black_box(is_non_zero);
    (1u64 ^ is_non_zero) as u8
}

/// Exact slice fold for `u8` (`crates/utils/secrets/src/int.rs:189-216`).
pub fn is_all_zero_slice_u8(xs: &[u8]) -> u8 {
    let mut acc = 0u8;
    for &x in xs {
        acc = black_box(acc | x);
    }
    ct_is_all_zero_u32(acc as u32)
}

/// Exact slice fold for `u16` (`crates/utils/secrets/src/int.rs:189-217`).
pub fn is_all_zero_slice_u16(xs: &[u16]) -> u8 {
    let mut acc = 0u16;
    for &x in xs {
        acc = black_box(acc | x);
    }
    ct_is_all_zero_u32(acc as u32)
}

/// Exact slice fold for `u32` (`crates/utils/secrets/src/int.rs:189-218`).
pub fn is_all_zero_slice_u32(xs: &[u32]) -> u8 {
    let mut acc = 0u32;
    for &x in xs {
        acc = black_box(acc | x);
    }
    ct_is_all_zero_u32(acc)
}

/// Exact slice fold for `u64` (`crates/utils/secrets/src/int.rs:189-219`).
pub fn is_all_zero_slice_u64(xs: &[u64]) -> u8 {
    let mut acc = 0u64;
    for &x in xs {
        acc = black_box(acc | x);
    }
    ct_is_all_zero_u64(acc)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exhaustive_ct_masks_all_256_selectors() {
        for s in 0u8..=u8::MAX {
            let expected32 = if s == 0 { u32::MAX } else { 0 };
            let expected64 = if s == 0 { u64::MAX } else { 0 };
            assert_eq!(ct_mask32(s), expected32, "ct_mask32 failed at selector={s}");
            assert_eq!(ct_mask64(s), expected64, "ct_mask64 failed at selector={s}");
        }
    }

    #[test]
    fn select_and_xor_equivalence_all_widths() {
        let samples_u8 = [0u8, 1, 0x7f, 0x80, 0x81, 0xaa, 0xff];
        for &a in &samples_u8 {
            for &b in &samples_u8 {
                for s in 0u8..=u8::MAX {
                    let expected = if s == 0 { a } else { b };
                    assert_eq!(select_u8(a, b, s), expected);
                    let xor_mask = !(ct_mask32(s) as u8);
                    assert_eq!(select_xor_u8(xor_mask, a, b), expected);
                }
            }
        }

        let samples_u16 = [0u16, 1, 0x7fff, 0x8000, 0x8001, 0x55aa, u16::MAX];
        for &a in &samples_u16 {
            for &b in &samples_u16 {
                for s in [0u8, 1, 2, 127, 128, 255] {
                    let expected = if s == 0 { a } else { b };
                    assert_eq!(select_u16(a, b, s), expected);
                    let xor_mask = !(ct_mask32(s) as u16);
                    assert_eq!(select_xor_u16(xor_mask, a, b), expected);
                }
            }
        }

        let samples_u32 = [0u32, 1, 0x7fff_ffff, 0x8000_0000, 0x8000_0001, u32::MAX];
        for &a in &samples_u32 {
            for &b in &samples_u32 {
                for s in [0u8, 1, 2, 127, 128, 255] {
                    let expected = if s == 0 { a } else { b };
                    assert_eq!(select_u32(a, b, s), expected);
                    assert_eq!(select_xor_u32(!ct_mask32(s), a, b), expected);
                }
            }
        }

        let samples_u64 = [
            0u64,
            1,
            0x7fff_ffff_ffff_ffff,
            0x8000_0000_0000_0000,
            0x8000_0000_0000_0001,
            u64::MAX,
        ];
        for &a in &samples_u64 {
            for &b in &samples_u64 {
                for s in [0u8, 1, 2, 127, 128, 255] {
                    let expected = if s == 0 { a } else { b };
                    assert_eq!(select_u64(a, b, s), expected);
                    assert_eq!(select_xor_u64(!ct_mask64(s), a, b), expected);
                }
            }
        }
    }

    #[test]
    fn cswap_correctness_involution_and_xor_preservation() {
        for s in 0u8..=u8::MAX {
            let (a8, b8) = (0x81u8, 0x3cu8);
            let (x8, y8) = cswap_u8(a8, b8, s);
            assert_eq!((x8, y8), if s == 0 { (a8, b8) } else { (b8, a8) });
            assert_eq!(x8 ^ y8, a8 ^ b8);
            assert_eq!(cswap_u8(x8, y8, s), (a8, b8));

            let (a16, b16) = (0x8001u16, 0x1234u16);
            let (x16, y16) = cswap_u16(a16, b16, s);
            assert_eq!((x16, y16), if s == 0 { (a16, b16) } else { (b16, a16) });
            assert_eq!(x16 ^ y16, a16 ^ b16);
            assert_eq!(cswap_u16(x16, y16, s), (a16, b16));

            let (a32, b32) = (0x8000_0001u32, 0xdead_beefu32);
            let (x32, y32) = cswap_u32(a32, b32, s);
            assert_eq!((x32, y32), if s == 0 { (a32, b32) } else { (b32, a32) });
            assert_eq!(x32 ^ y32, a32 ^ b32);
            assert_eq!(cswap_u32(x32, y32, s), (a32, b32));

            let (a64, b64) = (0x8000_0000_0000_0001u64, 0x0123_4567_89ab_cdefu64);
            let (x64, y64) = cswap_u64(a64, b64, s);
            assert_eq!((x64, y64), if s == 0 { (a64, b64) } else { (b64, a64) });
            assert_eq!(x64 ^ y64, a64 ^ b64);
            assert_eq!(cswap_u64(x64, y64, s), (a64, b64));
        }
    }

    #[test]
    fn exhaustive_is_all_zero_u8_u16_and_msb_edge_cases() {
        assert_eq!(is_all_zero_slice_u8(&[]), 1);
        assert_eq!(is_all_zero_slice_u16(&[]), 1);
        assert_eq!(is_all_zero_slice_u32(&[]), 1);
        assert_eq!(is_all_zero_slice_u64(&[]), 1);

        // Exhaustive over all 256 u8 single-element slices
        for x in 0u8..=u8::MAX {
            assert_eq!(is_all_zero_slice_u8(&[x]), u8::from(x == 0));
        }

        // Exhaustive over all 65,536 u16 single-element slices
        for x in 0u16..=u16::MAX {
            assert_eq!(is_all_zero_slice_u16(&[x]), u8::from(x == 0));
        }

        // Single-bit and MSB+LSB edge cases for u32 and u64
        for bit in 0..32u32 {
            assert_eq!(is_all_zero_slice_u32(&[0, 1u32 << bit, 0]), 0);
        }
        assert_eq!(is_all_zero_slice_u32(&[0, 0x8000_0001, 0]), 0);
        assert_eq!(is_all_zero_slice_u32(&[0, 0x8000_0000, 0]), 0);
        assert_eq!(is_all_zero_slice_u32(&[0, u32::MAX, 0]), 0);
        assert_eq!(is_all_zero_slice_u32(&[0, 0, 0]), 1);

        for bit in 0..64u32 {
            assert_eq!(is_all_zero_slice_u64(&[0, 1u64 << bit, 0]), 0);
        }
        assert_eq!(is_all_zero_slice_u64(&[0, 0x8000_0000_0000_0001, 0]), 0);
        assert_eq!(is_all_zero_slice_u64(&[0, 0x8000_0000_0000_0000, 0]), 0);
        assert_eq!(is_all_zero_slice_u64(&[0, u64::MAX, 0]), 0);
        assert_eq!(is_all_zero_slice_u64(&[0, 0, 0]), 1);
    }
}
