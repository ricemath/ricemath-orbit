# Plain-call timings

Measured library head: `ce9facb8839a59147a8d615266073cdf87963fc7`. Library source is unchanged by this row.
The timed benchmark is `benches/plain_calls.rs`, using Rust 1.100.1, release
optimization and the locked libm dependency. No benchmark dependency is added.

| Scalar function (f64) | Median ns/call |
|---|---:|
| `eccentric_from_mean` | 520.82 |
| `true_from_mean` | 454.13 |
| `stumpff_c2` | 33.34 |

Run from the repository root:

```sh
nice -n 10 cargo bench --offline --locked -j 2 --bench plain_calls
```

Each function warms up for 20,000 calls, then runs seven timed samples of 200,000
calls. The table gives the median sample duration divided by its call count.
Inputs cycle through 1,024 points from 0.25 through 0.74951171875; eccentricity
is 0.4 for the two Kepler calls. `black_box` consumes the inputs and results.
Timing includes input construction, the result check and loop overhead.

These calls represent anomaly solving and the coefficients used in universal
propagation. No usage telemetry exists to rank the most used public functions.
Times vary with scheduling and compiler settings; this is a reproducible baseline,
not a performance threshold. Both scalar precisions have result pins in
[the compatibility test](../tests/plain_api_unchanged.rs). The benchmark measures
f64 only; it does not claim to measure uncertainty overhead.

## Batch calls for tables and SIMD decisions

Four f64 calls are selected for tables. The first three already have a scalar
timing baseline above and cover solving anomalies and universal-variable
coefficients. The fourth covers repeated conversion of gravitational parameters
and separations to CR3BP angular rates and supplies an arithmetic-only candidate.
This is a bounded selection, not a usage ranking; other scalar functions retain
individual calls.

| Scalar function / batch call | Why batch it | SIMD candidate? Reason |
|---|---|---|
| `eccentric_from_mean` / `eccentric_from_mean_batch` | Solve an anomaly column for orbit records. | No: iterative solver with trigonometric evaluation and data-dependent convergence. |
| `true_from_mean` / `true_from_mean_batch` | Convert a table of mean anomalies across conics. | No: conic branches, iterative solving, trigonometric and hyperbolic evaluation. |
| `stumpff_c2` / `stumpff_c2_batch` | Evaluate a column of universal-variable coefficients. | No: branches include sin, exp and log, beyond fixed arithmetic and square root. |
| `cr3bp_angular_rate` / `cr3bp_angular_rate_batch` | Convert columns of total gravitational parameter and separation to rates. | Yes: after input checks, a fixed sequence of multiplication, division and square root. |

These decisions classify the numerical work, not measured vector speed. No SIMD
kernel is added, and no batch or SIMD speedup has been measured here. Every batch
calls its scalar definition without fusing or reordering arithmetic; successful
rows have exactly its bits.

Rust calls live in `ricemath_orbit::batch`. Each accepts one slice per input and a
mutable result slice. All lengths must match; a length error leaves output
untouched. Scalar failures write NaN for those rows, continue through the table,
and return `BatchError::Element { index, error }` for the first failure.

C exposes the same four names prefixed `rm_orbit_`; each input pointer is followed
by its `uint64_t` length, then `out`, `out_len`, and caller-owned `detail`. Empty
buffers may be NULL. Nonempty buffers must be valid and aligned; output and detail
must be disjoint from inputs and each other. A scalar failure returns its status
with the physical C argument position, and sets `detail.index` and its validity
bit. A length mismatch sets `detail.expected` and `detail.found`; output is
untouched. Batch calls are the exception to the scalar C rule of leaving all
output untouched on error: row failures always finish the table.

Python exposes the same four unprefixed batch names, taking one buffer per column
and `out` last (also accepted by keyword). One-dimensional native-double buffers
include `array('d')`, double `memoryview` objects, and compatible NumPy buffers.
Read-only and strided inputs are accepted; output must be writable and can be
strided. Inputs are copied before the native call to support read-only storage and
aliases safely. Contiguous output is written directly; strided output is copied
back. Row errors raise the usual `OrbitError` with `.index` after writing the
complete table; length errors leave output untouched.

```python
from array import array
from pyrmathorbit import eccentric_from_mean_batch

mean = array('d', [0.25, 0.5])
e = array('d', [0.4, 0.4])
result = array('d', [0.0, 0.0])
eccentric_from_mean_batch(mean, e, result)
```

Tests: `tests/batch.rs` and `capi/tests/batch.rs` compare scalar bits for lengths
0, 1, 63, 64, 65, and 200, isolated invalid rows, and mismatched column lengths.
`python/tests/test_batch.py` checks buffers, scalar bits, and error details.
