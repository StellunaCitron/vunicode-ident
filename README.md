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

The only crate-local trust-audit hits are the two original unsafe reads. Both
meet the existing vstd precondition; there are no local external specifications
or trusted function bodies. The specification describes the bundled tables,
not an independent derivation from the Unicode Character Database.

With a Rust/Verus toolchain on `PATH` (or configured via `VERIKIT_VERUS_BIN` and
`VERIKIT_RUSTC_TOOLCHAIN`):

```sh
cargo vk check-all
```
