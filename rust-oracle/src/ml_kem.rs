//! Exact portable Rust models of `libcrux-ml-kem/src/vector/portable/arithmetic.rs`
//! and `libcrux-ml-kem/src/vector/traits.rs`
//! (`celabshq/libcrux` commit `ba253df469d83ff57f7bf2b94a17547fbb49f862`).

pub const FIELD_MODULUS: i16 = 3329;
pub const BARRETT_SHIFT: i32 = 26;
pub const BARRETT_R: i32 = 1 << BARRETT_SHIFT;
pub const BARRETT_MULTIPLIER: i32 = 20159;
pub const MONTGOMERY_SHIFT: u8 = 16;
pub const MONTGOMERY_R: i32 = 1 << MONTGOMERY_SHIFT;
pub const MONTGOMERY_R_INV_MOD_Q: i32 = 169;
pub const INVERSE_OF_MODULUS_MOD_MONTGOMERY_R: u32 = 62209;

/// Exact upstream `barrett_reduce_element` (`portable/arithmetic.rs:263-303`).
/// Panic-free in checked `i16` iff `|value| <= 31625` (upstream requires `|value| <= 28296`).
pub fn barrett_reduce_element_checked(value: i16) -> i16 {
    let t = (value as i32 * BARRETT_MULTIPLIER) + (BARRETT_R >> 1);
    let quotient = (t >> BARRETT_SHIFT) as i16;
    value - (quotient * FIELD_MODULUS)
}

/// Wrapping-`i16` two's-complement model matching Lean's `barrettReduceElementBV`
/// across all 65,536 `i16` values (including `|value| >= 31626` where `quotient = ±10`).
pub fn barrett_reduce_element_wrapping(value: i16) -> i16 {
    let t = (value as i32 * BARRETT_MULTIPLIER) + (BARRETT_R >> 1);
    let quotient = (t >> BARRETT_SHIFT) as i16;
    value.wrapping_sub(quotient.wrapping_mul(FIELD_MODULUS))
}

/// Exact upstream `montgomery_reduce_element` (`portable/arithmetic.rs:359-466`).
pub fn montgomery_reduce_element(value: i32) -> i16 {
    let k = (value as i16 as i32) * (INVERSE_OF_MODULUS_MOD_MONTGOMERY_R as i32);
    let k_times_modulus = (k as i16 as i32) * (FIELD_MODULUS as i32);
    let c = (k_times_modulus >> MONTGOMERY_SHIFT) as i16;
    let value_high = (value >> MONTGOMERY_SHIFT) as i16;
    value_high - c
}

/// Exact upstream `montgomery_multiply_fe_by_fer` (`portable/arithmetic.rs:481-490`).
pub fn montgomery_multiply_fe_by_fer(fe: i16, fer: i16) -> i16 {
    let product = (fe as i32) * (fer as i32);
    montgomery_reduce_element(product)
}

/// Exact upstream portable `cond_subtract_3329` (`portable/arithmetic.rs:234-236`).
pub fn cond_subtract_3329_portable(x: i16) -> i16 {
    if x >= FIELD_MODULUS {
        x - FIELD_MODULUS
    } else {
        x
    }
}

/// Exact upstream branchless mask `cond_subtract_3329` (`avx2/arithmetic.rs:140-179`).
pub fn cond_subtract_3329_branchless(x: i16) -> i16 {
    let d = x.wrapping_sub(FIELD_MODULUS);
    let sign_mask = d >> 15;
    d.wrapping_add(sign_mask & FIELD_MODULUS)
}

/// Exact upstream `to_unsigned_representative` (`portable/arithmetic.rs:528-552`).
pub fn to_unsigned_representative(a: i16) -> i16 {
    let t = a >> 15;
    let fm = t & FIELD_MODULUS;
    a + fm
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exhaustive_barrett_reduce_all_65536_i16() {
        let mut min_out = i16::MAX;
        let mut max_out = i16::MIN;
        let mut checked_count = 0usize;
        let mut i16_overflow_count = 0usize;

        for x in i16::MIN..=i16::MAX {
            // Check intermediate i32 panic-freedom strictly inside i32
            let t = (x as i32)
                .checked_mul(BARRETT_MULTIPLIER)
                .and_then(|p| p.checked_add(BARRETT_R >> 1))
                .expect("barrettT must never overflow i32");
            assert!((-627_016_704..=694_105_385).contains(&t));

            let q = (t >> BARRETT_SHIFT) as i16;
            assert!((-10..=10).contains(&q));

            let safe_i16 = q.checked_mul(FIELD_MODULUS).is_some();
            assert_eq!(
                safe_i16,
                (-31625..=31625).contains(&x),
                "exact i16 overflow boundary mismatch at x={x}"
            );

            let res = barrett_reduce_element_wrapping(x);
            if safe_i16 {
                checked_count += 1;
                assert_eq!(barrett_reduce_element_checked(x), res);
            } else {
                i16_overflow_count += 1;
            }

            if (-28296..=28296).contains(&x) {
                assert!((-8..=8).contains(&q));
            }

            // Sharp output bound [-1664, 1664] and exact congruence mod 3329
            assert!(
                (-1664..=1664).contains(&res),
                "barrett output out of [-1664, 1664] at x={x}: {res}"
            );
            assert_eq!(
                (res as i32).rem_euclid(3329),
                (x as i32).rem_euclid(3329),
                "barrett congruence failed at x={x}"
            );

            // End-to-end composition with to_unsigned_representative
            let canonical = to_unsigned_representative(res);
            assert!((0..=3328).contains(&canonical));
            assert_eq!(canonical as i32, (x as i32).rem_euclid(3329));

            min_out = min_out.min(res);
            max_out = max_out.max(res);
        }

        assert_eq!(checked_count + i16_overflow_count, 65_536);
        assert_eq!(checked_count, 63_251); // [-31625, 31625]
        assert_eq!(i16_overflow_count, 2_285); // [-32768, -31626] U [31626, 32767]
        assert_eq!(min_out, -1664);
        assert_eq!(max_out, 1664);
    }

    #[test]
    fn exhaustive_cond_subtract_3329_all_65536_i16() {
        for x in i16::MIN..=i16::MAX {
            let branchless = cond_subtract_3329_branchless(x);
            if x >= -29439 {
                let portable = cond_subtract_3329_portable(x);
                assert_eq!(
                    branchless, portable,
                    "cond_subtract_3329 branchless != portable at x={x}"
                );
            }
            if (0..=6657).contains(&x) {
                assert!(
                    (0..=3328).contains(&branchless),
                    "cond_subtract_3329 out of [0, 3328] at x={x}: {branchless}"
                );
                assert_eq!(
                    (branchless as i32).rem_euclid(3329),
                    (x as i32).rem_euclid(3329)
                );
            }
        }
    }

    #[test]
    fn exhaustive_to_unsigned_representative_all_65536_i16() {
        for a in i16::MIN..=i16::MAX {
            let res = to_unsigned_representative(a);
            let spec = if a < 0 { a + FIELD_MODULUS } else { a };
            assert_eq!(res, spec, "to_unsigned_representative mismatch at a={a}");

            if (-3328..=3328).contains(&a) {
                assert!((0..=3328).contains(&res));
                assert_eq!(res as i32, (a as i32).rem_euclid(3329));
            }
        }
    }

    #[test]
    fn montgomery_reduce_bounds_sharpness_and_grid() {
        // Exact sharpness witnesses proved in Lean
        assert_eq!(montgomery_reduce_element(-3328 * 65536 + 29439), -4992);
        assert_eq!(montgomery_reduce_element(3327 * 65536 + 32768), 4992);

        // Exhaustive check over all 65,536 low-16-bit residues at extreme high words
        let high_words: [i32; 9] = [-3328, -3327, -1664, -832, -1, 0, 831, 1663, 3327];
        let mut min_general = i16::MAX;
        let mut max_general = i16::MIN;

        for &hi in &high_words {
            for lo in 0u32..65536u32 {
                let t = hi * 65536 + (lo as i32);
                let r = montgomery_reduce_element(t);
                assert!((-4992..=4992).contains(&r), "general bound failed at t={t}");
                assert_eq!(
                    ((r as i64) * (MONTGOMERY_R as i64)).rem_euclid(3329),
                    (t as i64).rem_euclid(3329)
                );
                assert_eq!(
                    (r as i64).rem_euclid(3329),
                    ((t as i64) * (MONTGOMERY_R_INV_MOD_Q as i64)).rem_euclid(3329)
                );
                if (-3328 * 32768..=3328 * 32768).contains(&t) {
                    assert!((-3328..=3328).contains(&r), "half bound failed at t={t}");
                }
                min_general = min_general.min(r);
                max_general = max_general.max(r);
            }
        }

        // Exact top boundary points
        for &t in &[3328 * 65536, 1664 * 65536, -1664 * 65536, -3328 * 65536] {
            let r = montgomery_reduce_element(t);
            assert!((-4992..=4992).contains(&r));
            assert_eq!(
                ((r as i64) * (MONTGOMERY_R as i64)).rem_euclid(3329),
                (t as i64).rem_euclid(3329)
            );
        }

        assert_eq!(min_general, -4992);
        assert_eq!(max_general, 4992);
    }

    #[test]
    fn montgomery_multiply_fe_by_fer_exhaustive_slices_and_grid() {
        // 1. Exhaustive over ALL 65,536 `fe` values for critical `fer` boundaries
        let critical_fers: [i16; 11] =
            [-1664, -1663, -1000, -1, 0, 1, 169, 1353, 1663, 1664, -1353];
        for &fer in &critical_fers {
            for fe in i16::MIN..=i16::MAX {
                let res = montgomery_multiply_fe_by_fer(fe, fer);
                assert!(
                    (-2496..=2496).contains(&res),
                    "montgomery_multiply_fe_by_fer bound failed at fe={fe}, fer={fer}: {res}"
                );
                assert_eq!(
                    ((res as i64) * (MONTGOMERY_R as i64)).rem_euclid(3329),
                    ((fe as i64) * (fer as i64)).rem_euclid(3329)
                );
                let canonical = to_unsigned_representative(res);
                assert!((0..=3328).contains(&canonical));
                assert_eq!(
                    canonical as i64,
                    ((fe as i64) * (fer as i64) * (MONTGOMERY_R_INV_MOD_Q as i64)).rem_euclid(3329)
                );
            }
        }

        // 2. Exhaustive over ALL 3,329 `fer ∈ [-1664, 1664]` on a dense 512-point `fe` grid
        let mut fe_val: i32 = i16::MIN as i32;
        while fe_val <= i16::MAX as i32 {
            let fe = fe_val as i16;
            for fer in -1664i16..=1664i16 {
                let res = montgomery_multiply_fe_by_fer(fe, fer);
                assert!((-2496..=2496).contains(&res));
                assert_eq!(
                    (res as i64).rem_euclid(3329),
                    ((fe as i64) * (fer as i64) * (MONTGOMERY_R_INV_MOD_Q as i64)).rem_euclid(3329)
                );
            }
            fe_val += 128;
        }
    }
}
