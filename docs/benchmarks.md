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
