# vunicode-ident

Verified migration of `unicode-ident` 1.0.27. Both public predicates have exact
return-value contracts. Verus proves shift and index safety for every Rust
`char`, including both unchecked leaf reads, against the same array literals
used to initialize the upstream-layout statics (10,408 bytes in the size test).

- ASCII start accepts letters; continue additionally accepts digits and underscore.
  The trie alone returns false for **all** ASCII inputs: for example, only the
  mask accepts `'A'`. The fast path is necessary, not a redundant optimization.
- Each out-of-range chunk selects a verified all-zero window and returns false.
- XID_Start is a subset of XID_Continue for every scalar value. The proof checks
  bit inclusion across the actual leaf windows, reusing shared offset pairs.
- For every Rust `char`, `lemma_xid_ranges(ch)` proves that each predicate is
  true **if and only if** the code point belongs to one of the inclusive
  Unicode 18.0 ranges in `ucd::XID_START` or `ucd::XID_CONTINUE`, respectively.
  This covers the gaps between ranges as well as the first and last code points.

The native library does not include the reference arrays in `specs/ucd.rs`.
`reference_ranges_match_upstream` checks their order and compares every entry
with the `ucd-generate` output in `upstream/tests/tables/tables.rs`.
`predicates_match_upstream_ranges` independently checks both public functions
for every Rust `char` by binary search over those upstream ranges. Verus proves
agreement with the reference arrays, not the correctness of `ucd-generate` or
the Unicode Character Database itself.

The only crate-local trust-audit hits are the two original unsafe reads. Both
meet the existing vstd precondition; there are no local external specifications
or trusted function bodies.

With a Rust/Verus toolchain on `PATH` (or configured via `VERIKIT_VERUS_BIN` and
`VERIKIT_RUSTC_TOOLCHAIN`):

```sh
cargo vk check-all
```
