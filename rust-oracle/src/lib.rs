#![forbid(unsafe_code)]

//! Zero-unsafe differential oracle mirroring the exact portable Rust implementations
//! in `celabshq/libcrux` (`crates/utils/secrets/src/int.rs` and
//! `libcrux-ml-kem/src/vector/portable/arithmetic.rs`) and cross-checking every bound
//! and invariant proved in `lean/LibcruxVerify/`.

pub mod ml_kem;
pub mod secrets;
