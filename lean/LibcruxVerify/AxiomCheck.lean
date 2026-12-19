import LibcruxVerify.Secrets
import LibcruxVerify.MlKemArithmetic

/-!
# Constructive Axiom Audit

Prints the exact axiom dependencies of all 75 public theorems across
`LibcruxVerify.Secrets` (46 theorems) and `LibcruxVerify.MlKemArithmetic` (29 theorems).
CI verifies that none depend on `sorryAx`, `Classical.choice`, `Lean.ofReduceBool`,
or `Lean.trustCompiler`.
-/

open LibcruxVerify.Secrets
open LibcruxVerify.MlKemArithmetic

-- LibcruxVerify.Secrets (46 theorems)
#print axioms getElem_allOnes_c
#print axioms getElem_not_c
#print axioms ctMask32_spec
#print axioms ctMask64_spec
#print axioms selectXor_zero
#print axioms selectXor_allOnes
#print axioms selectXor_spec
#print axioms selectOr_allOnes
#print axioms selectOr_zero
#print axioms selectOr_eq_selectXor
#print axioms select8_spec
#print axioms select16_spec
#print axioms select32_spec
#print axioms select64_spec
#print axioms cswapMask_allOnes
#print axioms cswapMask_zero
#print axioms cswapMask_involutive
#print axioms cswapMask_preserves_xor
#print axioms cswapMask_preserves_values
#print axioms cswap8_spec
#print axioms cswap16_spec
#print axioms cswap32_spec
#print axioms cswap64_spec
#print axioms cswap64_involutive
#print axioms isNonZeroBit_zero
#print axioms isNonZeroBit_ne_zero
#print axioms isAllZeroBit_spec
#print axioms isAllZeroBit_eq_one_iff
#print axioms isAllZeroBit_eq_zero_iff
#print axioms isAllZeroBit_edge_msb_lsb_8
#print axioms isAllZeroBit_edge_msb_lsb_16
#print axioms isAllZeroBit_edge_msb_lsb_32
#print axioms isAllZeroBit_edge_msb_lsb_64
#print axioms isAllZeroBit_edge_msb_only_8
#print axioms isAllZeroBit_edge_msb_only_16
#print axioms isAllZeroBit_edge_msb_only_32
#print axioms isAllZeroBit_edge_msb_only_64
#print axioms ctIsAllZeroU32_spec
#print axioms ctIsAllZeroU64_spec
#print axioms orFold_eq_zero_iff
#print axioms isAllZeroSlice_eq_one_iff
#print axioms isAllZeroSlice_empty
#print axioms isAllZeroSliceU8_eq_one_iff
#print axioms isAllZeroSliceU16_eq_one_iff
#print axioms isAllZeroSliceU32_eq_one_iff
#print axioms isAllZeroSliceU64_eq_one_iff

-- LibcruxVerify.MlKemArithmetic (29 theorems)
#print axioms montgomery_inv_identities
#print axioms signedMod16_isI16
#print axioms signedMod16_mod_eq
#print axioms signedMod16_eq_self
#print axioms barrettT_panic_free
#print axioms barrettQuotient_bounds_all_i16
#print axioms barrettQuotient_mul_Q_panic_free_iff
#print axioms barrett_upstream_precond_panic_free
#print axioms barrettReduceElement_congruent
#print axioms barrettReduceElement_tight_bounds
#print axioms barrettReduceElement_bounds_sharp
#print axioms barrettReduceElementBV_toInt_eq
#print axioms montK_panic_free
#print axioms montKTimesQ_panic_free
#print axioms montC_bounds
#print axioms montgomeryReduceElement_exact_identity
#print axioms montgomeryReduceElement_congruent
#print axioms montgomeryReduceElement_congruent_inv
#print axioms montgomeryReduceElement_tight_bounds_general
#print axioms montgomeryReduceElement_bounds_general_sharp
#print axioms montgomeryReduceElement_tight_bounds_half
#print axioms montgomeryMultiplyFeByFer_spec
#print axioms condSubtract3329_branchless_eq
#print axioms condSubtract3329_canonical
#print axioms toUnsignedRep_branchless_eq
#print axioms toUnsignedRep_panic_free
#print axioms toUnsignedRep_canonical
#print axioms barrett_then_toUnsignedRep_canonical
#print axioms montgomeryMul_then_toUnsignedRep_canonical
