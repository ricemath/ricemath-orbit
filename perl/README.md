# Math::RiceMath::Orbit

Calculate two-body orbits, Kepler anomalies, transfers, and J2 rates from Perl.
The module calls the RiceMath C library with FFI::Platypus.
Use Perl 5.20 or later.

Get a native C archive from the [releases](https://github.com/ricemath/ricemath-orbit/releases).
Extract the archive for your platform.
Set `RICEMATH_ORBIT_LIB` to the full path of its `.so`, `.dylib`, or `.dll` file.
Install the Perl module after its CPAN release:

```sh
cpanm Math::RiceMath::Orbit
```

Run this example:

```perl
use strict;
use warnings;
use Math::RiceMath::Orbit qw(hohmann);
my $transfer = hohmann(7000, 8000, 398600);
printf "Transfer time: %.3f seconds\n", $transfer->{tof};
```

Use consistent units for each call.
The example uses kilometres and seconds.
Read the [Perl guide](https://github.com/ricemath/ricemath-orbit/blob/HEAD/docs/perl.md).

The license is MIT OR Apache-2.0.
See `LICENSE` for both license texts and the notice.
