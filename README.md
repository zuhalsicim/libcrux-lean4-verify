# libcrux-lean4-verify

Constructive Lean 4.36.0 proofs and a zero-unsafe Rust differential oracle for constant-time integer primitives in `libcrux-secrets` and portable field arithmetic in `libcrux-ml-kem`.

## Quickstart

```bash
cd lean && lake build
lake env lean LibcruxVerify/AxiomCheck.lean
cd ../rust-oracle && cargo test
```

## Context and Upstream Sources

`celabshq/libcrux` is replacing its F* proofs with Lean proofs (`celabshq/libcrux#1700`) and closing lax verification obligations on Barrett reduction (`celabshq/libcrux#1695`), alongside Rust-to-Lean 4 extraction work in `pereq-dev/hax` (`pereq-dev/hax#2425`).

Every constant and formula in this repository is transcribed directly from the upstream Rust implementation:

- `celabshq/libcrux` `main` commit `ba253df469d83ff57f7bf2b94a17547fbb49f862`:
  - `libcrux-ml-kem/src/vector/traits.rs` (lines 1-6): `FIELD_MODULUS = 3329`, `BARRETT_SHIFT = 26`, `BARRETT_R = 1 << 26`, `INVERSE_OF_MODULUS_MOD_MONTGOMERY_R = 62209`
  - `libcrux-ml-kem/src/vector/portable/arithmetic.rs` (lines 19-25, 219-303, 359-490, 528-552): `BARRETT_MULTIPLIER = 20159`, `MONTGOMERY_SHIFT = 16`, `barrett_reduce_element`, `montgomery_reduce_element`, `montgomery_multiply_fe_by_fer`, `cond_subtract_3329`, and `to_unsigned_representative`
  - `libcrux-ml-kem/src/vector/avx2/arithmetic.rs` (lines 140-179): branchless sign-mask form of `cond_subtract_3329`
  - `crates/utils/secrets/src/int.rs` (lines 234-325): `ct_mask32`, `ct_mask64`, `Select::select`, and `Swap::cswap`
- `celabshq/libcrux#1716` commit `588e59bf8b186738e6bb51c0fa13341775fa6de9`:
  - `crates/utils/secrets/src/int.rs` (lines 167-219): `ct_is_all_zero_u32`, `ct_is_all_zero_u64`, and `IsAllZero::is_all_zero` for `[u8]`, `[u16]`, `[u32]`, and `[u64]` slices

## What Is Proved in Lean 4.36.0

The Lean library (`lean/LibcruxVerify/`) contains **75 public theorems** (`46` in `LibcruxVerify/Secrets.lean` and `29` in `LibcruxVerify/MlKemArithmetic.lean`). All 75 theorems are checked in `lean/LibcruxVerify/AxiomCheck.lean` and depend only on Lean's constructive core (`propext` and `Quot.sound`, or no axioms at all). None depend on `sorryAx`, `Classical.choice`, `Lean.ofReduceBool`, or `Lean.trustCompiler`.

### `LibcruxVerify.Secrets` (46 theorems)

- **Mask generation (`ctMask32_spec`, `ctMask64_spec`)**: Exact specification of `ct_mask32` and `ct_mask64` across all 256 `u8` selectors.
- **Conditional selection (`selectXor_*`, `selectOr_*`, `select8/16/32/64_spec`)**: Bit-exact correctness of both the XOR-mask form `a ^ (mask & (a ^ b))` and the upstream portable form `(mask & a) | (!mask & b)`, their equivalence `selectOr mask a b = selectXor (~mask) a b`, and full end-to-end specifications for 8-, 16-, 32-, and 64-bit elements.
- **Conditional swap (`cswapMask_*`, `cswap8/16/32/64_spec`, `cswap64_involutive`)**: Exact conditional swap semantics, involution, XOR-sum preservation for arbitrary masks, and value preservation.
- **All-zero predicate (`isNonZeroBit_*`, `isAllZeroBit_*`, `ctIsAllZeroU32/64_spec`, `isAllZeroSlice*`)**: Generic proof for all widths `w >= 1` that `1 ^ ((acc | -acc) >>> (w - 1))` equals `1` if and only if `acc = 0`, explicit verification of MSB edge cases (`0x80...01` and `0x80...00`) at widths 8, 16, 32, and 64, and list-fold equivalence `isAllZeroSlice s = 1 <-> forall x in s, x = 0` for arbitrary-length slices.

### `LibcruxVerify.MlKemArithmetic` (29 theorems)

- **Signed Barrett reduction (`barrett_reduce_element`)**:
  - Panic-freedom of the 32-bit intermediate `t = x * 20159 + 2^25` across all 65,536 `i16` inputs (`t in [-627016704, 694105385]`, strictly inside signed 32-bit bounds).
  - Exact checked-`i16` overflow boundary for `quotient * 3329`: overflow-free if and only if `x in [-31625, 31625]` (`|quotient| <= 9`), strictly wider than upstream's precondition `|x| <= 28296` (`|quotient| <= 8`).
  - Exact congruence `barrett_reduce x = x (mod 3329)` for all integers.
  - Sharp half-modulus output bound `[-1664, 1664]` for all 65,536 `i16` inputs (attained at `-1664` and `1664`, strictly tighter than upstream's `[-3328, 3328]` postcondition).
  - Machine-word `BitVec 16` / `BitVec 32` correspondence (`barrettReduceElementBV_toInt_eq`) across all 65,536 inputs.
- **Signed Montgomery reduction and multiplication (`montgomery_reduce_element`, `montgomery_multiply_fe_by_fer`)**:
  - Unconditional 32-bit panic-freedom of `k = (t as i16 as i32) * 62209` and `k_times_modulus = (k as i16 as i32) * 3329`, plus tight bounds `c in [-1665, 1664]`.
  - Exact algebraic identity `mont_reduce t * 2^16 = t - (k as i16) * 3329`, yielding both `mont_reduce t * 2^16 = t (mod 3329)` and `mont_reduce t = t * 169 (mod 3329)`.
  - Sharp output bound `[-4992, 4992]` on upstream's general domain `|t| <= 3328 * 2^16` (tighter than upstream's `4993`, with explicit witnesses `-3328 * 65536 + 29439` and `3327 * 65536 + 32768`), `[-3328, 3328]` on `|t| <= 3328 * 2^15`, and `[-2496, 2496]` for `montgomery_multiply_fe_by_fer` with `fe in i16` and `|fer| <= 1664`.
- **Branchless canonicalization (`cond_subtract_3329`, `to_unsigned_representative`)**:
  - Exact `BitVec 16` equivalence between branchless sign-mask reduction and conditional subtraction/addition, unconditional `i16` panic-freedom for `to_unsigned_representative`, canonical output in `[0, 3328]`, and end-to-end composition theorems after Barrett and Montgomery reduction.

## Zero-Unsafe Rust Differential Oracle

The `rust-oracle/` crate compiles with `#![forbid(unsafe_code)]`, zero external dependencies, and 9 test suites mirroring the exact upstream portable functions:

- All `65,536` `i16` values for `barrett_reduce_element` (confirming `63,251` checked-`i16` safe inputs in `[-31625, 31625]`, `2,285` inputs overflowing checked `i16` at `|x| >= 31626`, exact output range `[-1664, 1664]`, congruence mod `3329`, and composition with `to_unsigned_representative`)
- All `65,536` `i16` values for `cond_subtract_3329` (branchless mask vs. portable branch and canonical range `[0, 3328]`)
- All `65,536` `i16` values for `to_unsigned_representative`
- `589,828` `i32` inputs for `montgomery_reduce_element` across extreme high-word slices plus the `-4992` and `+4992` sharpness witnesses
- `2,425,344` `(fe, fer)` pairs for `montgomery_multiply_fe_by_fer` (all `65,536` `fe` across 11 critical `fer` boundaries plus all `3,329` `fer in [-1664, 1664]` on a 512-point `fe` grid)
- All `256` `u8` selectors for `ct_mask32`, `ct_mask64`, `select`, and `cswap`
- All `256` `u8` and `65,536` `u16` single-element slices plus single-bit and MSB/LSB (`0x80...01`, `0x80...00`) edge cases for `is_all_zero` across `u8`, `u16`, `u32`, and `u64`

## Reproducing Locally

```bash
# 1. Build Lean 4.36.0 proofs and run the constructive axiom audit
cd lean
lake build
lake env lean LibcruxVerify/AxiomCheck.lean

# 2. Run the zero-unsafe Rust differential oracle
cd ../rust-oracle
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

## Repository Layout

```text
.
├── .github/workflows/ci.yml        # Lean 4.36.0 build + axiom audit + Rust checks
├── lean/
│   ├── lean-toolchain              # leanprover/lean4:v4.36.0
│   ├── lakefile.toml
│   ├── LibcruxVerify.lean
│   └── LibcruxVerify/
│       ├── Secrets.lean            # 46 constructive theorems (libcrux-secrets)
│       ├── MlKemArithmetic.lean    # 29 constructive theorems (libcrux-ml-kem)
│       └── AxiomCheck.lean         # #print axioms audit for all 75 theorems
└── rust-oracle/
    ├── Cargo.toml                  # unsafe_code = "forbid", zero external crates
    └── src/
        ├── lib.rs
        ├── secrets.rs              # ct_mask, select, cswap, is_all_zero oracle
        └── ml_kem.rs               # Barrett, Montgomery, canonicalization oracle
```

## Scope and Limits

- Verifies functional bit-exactness and arithmetic range bounds for transcribed portable scalar primitives from `libcrux-secrets` and `libcrux-ml-kem` in Lean 4.36.0, paired with an exhaustive and dense-grid safe Rust differential oracle.
- Proofs operate on a manual Lean transcription rather than direct `hax` AST extraction from the upstream workspace, and verify branch-free bit-level expressions rather than microarchitectural cycle timing on physical CPUs.

## License

MIT. See [LICENSE](LICENSE).
