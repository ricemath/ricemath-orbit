# Perl module

The directory `perl/` holds the dist `Math::RiceMath::Orbit`. It calls the C library `capi/` (see
[c-api.md](c-api.md)) through `FFI::Platypus`.

## Status

The module is not published. It is not on CPAN and there is no upload. You build the C library and
load the module from a checkout of this repository.

## Why this route

The C library already returns the bits of the Rust result and has a stable ABI. `FFI::Platypus` loads
it with no C compiler and no second implementation of the maths. The Perl layer only converts
arguments, makes the output and detail structs, and throws errors.

## Setup

1. Build the C library: `cargo build --release -p ricemath-orbit-capi`. This makes
   `target/release/libricemath_orbit_capi.so` (`.dylib` on macOS, `.dll` on Windows).
2. Install `FFI::Platypus` (version 2.00 or later) and, for the tests, `Test2::V0`.
3. Put the module on the path: `perl -Iperl/lib`.
4. To use another library file, set `RICEMATH_ORBIT_LIB` to its path. Without it, the module loads the
   release build of this repository. If no library loads, the call throws
   `Math::RiceMath::Orbit::Error::LibraryNotFound`.

Run the example with `perl perl/examples/example.pl`.

## API

Every C function `rm_orbit_<name>` is an optional export `<name>` for `f64`, and `<name>_f32` for `f32`.
Arguments are positional. Angles are in radians; units follow `c-api.md`. A vector is an array
reference of three numbers. A state is `{r => [x,y,z], v => [vx,vy,vz]}`. Classical hashes have
`p e i raan argp nu`; equinoctial hashes have `p f g h k l`; Delaunay hashes have
`big_l big_g big_h l g h`. `direction` is `0` (prograde) or `1` (retrograde). `right_branch` is `0` or
`1`. `revs` is an unsigned count. Inputs are copied.

| Perl function (f64, f32) | Arguments | Result |
|---|---|---|
| `true_from_eccentric`, `true_from_eccentric_f32` | eccentric_anomaly, e | number |
| `eccentric_from_true`, `eccentric_from_true_f32` | true_anomaly, e | number |
| `mean_from_eccentric`, `mean_from_eccentric_f32` | eccentric_anomaly, e | number |
| `true_from_hyperbolic`, `true_from_hyperbolic_f32` | hyperbolic_anomaly, e | number |
| `hyperbolic_from_true`, `hyperbolic_from_true_f32` | true_anomaly, e | number |
| `mean_from_hyperbolic`, `mean_from_hyperbolic_f32` | hyperbolic_anomaly, e | number |
| `eccentric_from_mean`, `eccentric_from_mean_f32` | mean_anomaly, e | number |
| `hyperbolic_from_mean`, `hyperbolic_from_mean_f32` | mean_anomaly, e | number |
| `true_from_parabolic_mean`, `true_from_parabolic_mean_f32` | mean_anomaly | number |
| `parabolic_mean_from_true`, `parabolic_mean_from_true_f32` | true_anomaly | number |
| `true_from_mean`, `true_from_mean_f32` | mean_anomaly, e | number |
| `stumpff_c2`, `stumpff_c2_f32` | psi | number |
| `stumpff_c3`, `stumpff_c3_f32` | psi | number |
| `j2_rates`, `j2_rates_f32` | a, e, i, mu, j2, r_eq | hash raan_dot, argp_dot, mean_anomaly_dot |
| `hohmann`, `hohmann_f32` | r1, r2, mu | hash dv1, dv2, tof |
| `bielliptic`, `bielliptic_f32` | r1, rb, r2, mu | hash dv1, dv2, dv3, tof |
| `phasing`, `phasing_f32` | r, phase, revs, mu | hash dv1, dv2, tof |
| `plane_change`, `plane_change_f32` | v, angle | number |
| `combined_plane_change`, `combined_plane_change_f32` | v1, v2, angle | number |
| `departure_delta_v`, `departure_delta_v_f32` | r, v_inf, mu | number |
| `rendezvous_phase_angle`, `rendezvous_phase_angle_f32` | r1, r2, mu | number |
| `sun_synchronous_inclination`, `sun_synchronous_inclination_f32` | a, e, raan_dot, mu, j2, r_eq | number |
| `sun_synchronous_semi_major_axis`, `sun_synchronous_semi_major_axis_f32` | e, i, raan_dot, mu, j2, r_eq | number |
| `nodal_period`, `nodal_period_f32` | a, e, i, mu, j2, r_eq | number |
| `apsidal_period`, `apsidal_period_f32` | a, e, i, mu, j2, r_eq | number |
| `time_of_flight`, `time_of_flight_f32` | p, e, nu1, nu2, mu | number |
| `true_at_time`, `true_at_time_f32` | p, e, nu0, dt, mu | number |
| `flight_path_angle`, `flight_path_angle_f32` | e, nu | number |
| `radius_at_true`, `radius_at_true_f32` | p, e, nu | number |
| `speed_at_true`, `speed_at_true_f32` | p, e, nu, mu | number |
| `true_at_radius`, `true_at_radius_f32` | p, e, r | number |
| `classical_to_state`, `classical_to_state_f32` | elements, mu | state hash |
| `state_to_classical`, `state_to_classical_f32` | state, mu | classical hash |
| `classical_to_delaunay`, `classical_to_delaunay_f32` | elements, mu | Delaunay hash |
| `delaunay_to_classical`, `delaunay_to_classical_f32` | d, mu | classical hash |
| `equinoctial_to_state`, `equinoctial_to_state_f32` | elements, mu | state hash |
| `state_to_equinoctial`, `state_to_equinoctial_f32` | state, mu | equinoctial hash |
| `classical_to_equinoctial`, `classical_to_equinoctial_f32` | elements | equinoctial hash |
| `equinoctial_to_classical`, `equinoctial_to_classical_f32` | elements | classical hash |
| `mean_longitude_from_true`, `mean_longitude_from_true_f32` | f, g, true_longitude | number |
| `eccentric_longitude_from_mean`, `eccentric_longitude_from_mean_f32` | f, g, mean_longitude | number |
| `true_longitude_from_mean`, `true_longitude_from_mean_f32` | f, g, mean_longitude | number |
| `lambert`, `lambert_f32` | r1, r2, tof, mu, direction | hash v1, v2 (vectors) |
| `lambert_multi`, `lambert_multi_f32` | r1, r2, tof, mu, direction, revs, right_branch | hash v1, v2 (vectors) |
| `lambert_min_energy`, `lambert_min_energy_f32` | r1, r2, mu, direction | hash axis, time |
| `lambert_parabolic_time`, `lambert_parabolic_time_f32` | r1, r2, mu, direction | number |
| `universal_anomaly`, `universal_anomaly_f32` | r0, rv0, alpha, dt, mu | number |
| `propagate`, `propagate_f32` | state, dt, mu | state hash |
| `propagate_j2_secular`, `propagate_j2_secular_f32` | elements, dt, mu, j2, r_eq | classical hash |
| `add`, `add_f32` | a, b | vector |
| `sub`, `sub_f32` | a, b | vector |
| `scale`, `scale_f32` | s, a | vector |
| `dot`, `dot_f32` | a, b | number |
| `cross`, `cross_f32` | a, b | vector |
| `norm`, `norm_f32` | a | number |

## Errors

A nonzero C status throws an object of a subclass of `Math::RiceMath::Orbit::Error`: `InvalidInput`,
`NoValue`, `NoConvergence`, `NullPointer`, `Panic` or `UnknownError`; the library failure is
`LibraryNotFound`. Catch it with `eval` and test it with `->isa`. The accessors are `status`, `kind`,
`kind_name`, `field`, `reason`, `position` (the zero-based argument, or undef) and, when the C detail
sets them, `expected`, `found`, `index`, `expected_value`, `found_value`. The object prints as
`kind_name: field: reason`.

## Lint and tests

The gate runs these Perl steps on `perl/`: `perl -c` and `podchecker` on every file; `perlcritic`
at severity 3 with `perl/.perlcriticrc`; `perltidy -st` with `perl/.perltidyrc`, which must show no
change; and `prove -I perl/lib -r perl/t` against the release library and the native fixture results.
A step that needs a missing tool or module is skipped with a message.

To allow one policy break, write the comment on the line before it, with a reason:

```perl
## no critic (Policy::Name) -- reason
```

`perl/t/20-docs.t` checks this document against the example; `perl/t/21-dist.t` runs
`perl Makefile.PL`, `make distcheck` and `make dist` in a copy of `perl/` outside the tree.

## Example

The program is [perl/examples/example.pl](../perl/examples/example.pl). It makes the same calls as the
Python example and prints the same lines. `perl/t/20-docs.t` runs it and compares its output with the
block after the marker, and compares the `perl` block with the script.

```perl
package main;

use 5.020;
use strict;
use warnings;
use FindBin qw($Bin);
use lib "$Bin/../lib";

# Load at runtime so perl -c works before optional dependencies are installed.
require Math::RiceMath::Orbit;
Math::RiceMath::Orbit->import(
    qw(true_from_mean true_from_mean_f32 classical_to_state propagate hohmann lambert eccentric_from_true)
);

my $mu = 398600.4418;

sub show {
    my ( $label, @values ) = @_;
    return print "$label: ", join( q{ }, map { sprintf '%.15g', $_ } @values ), "\n";
}

printf "true_from_mean: %.15g\n",    true_from_mean( 1.0, 0.3 );
printf "true_from_mean_f32: %.6g\n", true_from_mean_f32( 1.0, 0.3 );
my $state
    = classical_to_state( { p => 7000.0, e => 0.1, i => 0.5, raan => 1.0, argp => 2.0, nu => 0.3 },
    $mu );
show( 'classical_to_state r', @{ $state->{r} } );
show( 'classical_to_state v', @{ $state->{v} } );
my $next = propagate( $state, 600.0, $mu );
show( 'propagate r', @{ $next->{r} } );
show( 'propagate v', @{ $next->{v} } );
my $transfer = hohmann( 7000.0, 42164.0, $mu );
show( 'hohmann', @{$transfer}{qw(dv1 dv2 tof)} );
my $velocities = lambert( [ 1.0, 0.0, 0.0 ], [ 0.0, 1.0, 0.0 ], 1.0, 1.0, 0 );
show( 'lambert v1', @{ $velocities->{v1} } );
show( 'lambert v2', @{ $velocities->{v2} } );
my $done  = eval { eccentric_from_true( 1.0, 1.0 ); 1 };
my $error = $@;

if ( !$done && ref $error && $error->isa('Math::RiceMath::Orbit::Error') ) {
    printf "eccentric_from_true error: code=%d kind=%d name=%s position=%d field=%s\n",
        $error->status, $error->kind, $error->kind_name, $error->position, $error->field;
}
else {
    print "eccentric_from_true: no error\n";
}

1;
```

<!-- expected output of perl/examples/example.pl -->
```text
true_from_mean: 1.5937661331096
true_from_mean_f32: 1.59377
classical_to_state r: -5818.76144880401 -1323.08041215003 2284.33956674775
classical_to_state v: 0.533606787263951 -7.84531023708158 -2.56098622488421
propagate r: -4042.75364585115 -5293.92412003692 295.844913975469
propagate v: 5.03236900534016 -4.87663001958897 -3.75279597115437
hohmann: 2.3367957823862 1.43393145091793 19178.154205709
lambert v1: -0.509776860526508 1.2868613523315 0
lambert v2: -1.2868613523315 0.509776860526508 0
eccentric_from_true error: code=513 kind=1 name=invalid_input position=1 field=e
```
