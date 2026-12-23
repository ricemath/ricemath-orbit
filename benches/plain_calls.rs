//! Dependency-free timings of three central scalar entry points.
//! Run `nice -n 10 cargo bench --offline --locked -j 2 --bench plain_calls`.

use core::hint::black_box;
use core::time::Duration;
use ricemath_orbit::{eccentric_from_mean, stumpff_c2, true_from_mean};
use std::io::{self, Write};
use std::time::Instant;

fn measure(name: &str, call: impl Fn(f64) -> f64) -> io::Result<()> {
    const CALLS: u32 = 200_000;
    for index in 0..20_000 {
        black_box(call(black_box(0.25 + f64::from(index % 1024) / 2048.0)));
    }
    let mut elapsed = Vec::new();
    for _ in 0..7 {
        let start = Instant::now();
        for index in 0..CALLS {
            let input = 0.25 + f64::from(index % 1024) / 2048.0;
            black_box(call(black_box(input)));
        }
        elapsed.push(start.elapsed());
    }
    elapsed.sort_unstable();
    let median = elapsed.get(3).copied().unwrap_or(Duration::ZERO);
    writeln!(
        io::stdout().lock(),
        "{name}: {:.2} ns/call (median of 7 x {CALLS})",
        median.as_secs_f64() * 1e9 / f64::from(CALLS)
    )
}

fn main() -> io::Result<()> {
    // These core scalar calls serve anomaly solving and universal propagation.
    // No usage telemetry exists; this is a representative workload selection.
    measure("eccentric_from_mean", |x| {
        eccentric_from_mean(x, 0.4).unwrap_or(f64::NAN)
    })?;
    measure("true_from_mean", |x| {
        true_from_mean(x, 0.4).unwrap_or(f64::NAN)
    })?;
    measure("stumpff_c2", |x| stumpff_c2(x).unwrap_or(f64::NAN))
}
