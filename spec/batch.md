# Scalar-defined f64 batches

Status: implemented. Methods: [batch](../docs/methods/batch.md).

| Function | Columns | Scalar definition and numerical spec |
|---|---|---|
| `eccentric_from_mean_batch` | `mean_anomaly`, `e` | `eccentric_from_mean`, `kepler.yaml` |
| `true_from_mean_batch` | `mean_anomaly`, `e` | `true_from_mean`, `kepler.yaml` |
| `stumpff_c2_batch` | `psi` | `stumpff_c2`, `stumpff.yaml` |
| `cr3bp_angular_rate_batch` | `mu_total`, `a` | `cr3bp_angular_rate`, `three_body.yaml` |

Every signature takes the listed `&[f64]` columns, then `out: &mut [f64]`, and
returns `Result<(), BatchError>`. Empty tables succeed. Validate lengths before
writing, in column order. Write every row; successful results have exactly the
scalar bits. Write NaN for each scalar failure, and return the first zero-based
index and its unchanged scalar error. No allocation or fused/reordered arithmetic.

Route O and X: inherited unchanged from the scalar specs and their existing
fixture tests. Route P: `tests/batch.rs::scalar_bits_all_lengths`,
`failures_are_local_and_first_error_is_returned`, and
`each_length_error_leaves_output_untouched`. C boundary coverage:
`capi/tests/batch.rs`; Python buffer coverage: `python/tests/test_batch.py`.
