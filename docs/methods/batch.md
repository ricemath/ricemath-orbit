# Batch calls

The four f64 batch functions use the scalar functions as their definitions. Each
input is one column; `out` is caller-owned. All column lengths must equal the
output length, including for empty tables. A length error names the first
mismatched input and gives expected and found lengths, with no output writes.

For every row, call the scalar function once with the unchanged inputs and write
its result. If it fails, write `f64::NAN` and retain the first row index and scalar
error. Continue through the final row before returning that error. This introduces
no new numerical formula, arithmetic reordering, fused operation, or tolerance.
The implementation uses iterators and no allocation and works without `std`.

`eccentric_from_mean_batch`, `true_from_mean_batch`, `stumpff_c2_batch`, and
`cr3bp_angular_rate_batch` inherit the units, input ranges, and numerical errors
of their scalar counterparts. The scalar reference fixtures remain the independent
numerical validation; `tests/batch.rs` verifies exact scalar bit equivalence,
length checks, and isolation of row failures.
