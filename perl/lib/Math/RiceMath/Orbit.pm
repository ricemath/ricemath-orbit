package Math::RiceMath::Orbit;
use 5.020;
use strict;
use warnings;
use Exporter qw(import);
our $VERSION = '0.1.0';
our @EXPORT_OK;
require Math::RiceMath::Orbit::FFI;
my %records = (hohmann => ['Hohmann', qw(dv1 dv2 tof)], phasing => ['Hohmann', qw(dv1 dv2 tof)],
    bielliptic => ['Bielliptic', qw(dv1 dv2 dv3 tof)], j2_rates => ['Rates', qw(raan_dot argp_dot mean_anomaly_dot)]);
my @functions = (
    [qw(true_from_eccentric rm_orbit_true_from_eccentric eccentric_anomaly e)],
    [qw(eccentric_from_true rm_orbit_eccentric_from_true true_anomaly e)],
    [qw(mean_from_eccentric rm_orbit_mean_from_eccentric eccentric_anomaly e)],
    [qw(true_from_hyperbolic rm_orbit_true_from_hyperbolic hyperbolic_anomaly e)],
    [qw(hyperbolic_from_true rm_orbit_hyperbolic_from_true true_anomaly e)],
    [qw(mean_from_hyperbolic rm_orbit_mean_from_hyperbolic hyperbolic_anomaly e)],
    [qw(j2_rates rm_orbit_j2_rates a e i mu j2 r_eq)],
    [qw(sun_synchronous_inclination rm_orbit_sun_synchronous_inclination a e raan_dot mu j2 r_eq)],
    [qw(nodal_period rm_orbit_nodal_period a e i mu j2 r_eq)],
    [qw(apsidal_period rm_orbit_apsidal_period a e i mu j2 r_eq)],
    [qw(sun_synchronous_semi_major_axis rm_orbit_sun_synchronous_semi_major_axis e i raan_dot mu j2 r_eq)],
    [qw(eccentric_from_mean rm_orbit_eccentric_from_mean mean_anomaly e)],
    [qw(hyperbolic_from_mean rm_orbit_hyperbolic_from_mean mean_anomaly e)],
    [qw(true_from_parabolic_mean rm_orbit_true_from_parabolic_mean mean_anomaly)],
    [qw(parabolic_mean_from_true rm_orbit_parabolic_mean_from_true true_anomaly)],
    [qw(true_from_mean rm_orbit_true_from_mean mean_anomaly e)],
    [qw(time_of_flight rm_orbit_time_of_flight p e nu1 nu2 mu)],
    [qw(true_at_time rm_orbit_true_at_time p e nu0 dt mu)],
    [qw(hohmann rm_orbit_hohmann r1 r2 mu)],
    [qw(bielliptic rm_orbit_bielliptic r1 rb r2 mu)],
    [qw(plane_change rm_orbit_plane_change v angle)],
    [qw(combined_plane_change rm_orbit_combined_plane_change v1 v2 angle)],
    [qw(departure_delta_v rm_orbit_departure_delta_v r v_inf mu)],
    [qw(phasing rm_orbit_phasing r phase revs mu)],
    [qw(rendezvous_phase_angle rm_orbit_rendezvous_phase_angle r1 r2 mu)],
    [qw(stumpff_c2 rm_orbit_stumpff_c2 psi)],
    [qw(stumpff_c3 rm_orbit_stumpff_c3 psi)],
 );
for my $row (@functions) {
    my ($name, $cname, @args) = @{$row};
    my ($record, @fields) = @{$records{$name} // []};
    for my $single (0, 1) {
        my $suffix = $single ? '_f32' : q{};
        my $public = $name . $suffix;
        push @EXPORT_OK, $public;
        ## no critic (References::ProhibitNoStrict) -- Install only the fixed public function table.
        no strict 'refs';
        *{$public} = Math::RiceMath::Orbit::FFI->wrapper($cname . $suffix, \@args, $single, $record, \@fields);
    }
}
1;
__END__

=head1 NAME

Math::RiceMath::Orbit - Perl bindings for RiceMath orbital mechanics

=head1 SYNOPSIS

    use Math::RiceMath::Orbit qw(hohmann);
    my $transfer = hohmann(7000, 8000, 398600);

=head1 DESCRIPTION

Functions take positional arguments in the order shown. Lengths and times use
consistent units; mu has units L^3/t^2 and angles are radians. Each _f32 twin
rounds inputs and outputs to float32. Scalar functions return a number; hohmann
and phasing return {dv1, dv2, tof}, bielliptic {dv1, dv2, dv3, tof}, and j2_rates
{raan_dot, argp_dot, mean_anomaly_dot}. All functions are optional exports.

=head1 FUNCTIONS

=over 4

=item true_from_eccentric(eccentric_anomaly, e)

=item true_from_eccentric_f32(eccentric_anomaly, e)

=item eccentric_from_true(true_anomaly, e)

=item eccentric_from_true_f32(true_anomaly, e)

=item mean_from_eccentric(eccentric_anomaly, e)

=item mean_from_eccentric_f32(eccentric_anomaly, e)

=item true_from_hyperbolic(hyperbolic_anomaly, e)

=item true_from_hyperbolic_f32(hyperbolic_anomaly, e)

=item hyperbolic_from_true(true_anomaly, e)

=item hyperbolic_from_true_f32(true_anomaly, e)

=item mean_from_hyperbolic(hyperbolic_anomaly, e)

=item mean_from_hyperbolic_f32(hyperbolic_anomaly, e)

=item j2_rates(a, e, i, mu, j2, r_eq)

=item j2_rates_f32(a, e, i, mu, j2, r_eq)

=item sun_synchronous_inclination(a, e, raan_dot, mu, j2, r_eq)

=item sun_synchronous_inclination_f32(a, e, raan_dot, mu, j2, r_eq)

=item nodal_period(a, e, i, mu, j2, r_eq)

=item nodal_period_f32(a, e, i, mu, j2, r_eq)

=item apsidal_period(a, e, i, mu, j2, r_eq)

=item apsidal_period_f32(a, e, i, mu, j2, r_eq)

=item sun_synchronous_semi_major_axis(e, i, raan_dot, mu, j2, r_eq)

=item sun_synchronous_semi_major_axis_f32(e, i, raan_dot, mu, j2, r_eq)

=item eccentric_from_mean(mean_anomaly, e)

=item eccentric_from_mean_f32(mean_anomaly, e)

=item hyperbolic_from_mean(mean_anomaly, e)

=item hyperbolic_from_mean_f32(mean_anomaly, e)

=item true_from_parabolic_mean(mean_anomaly)

=item true_from_parabolic_mean_f32(mean_anomaly)

=item parabolic_mean_from_true(true_anomaly)

=item parabolic_mean_from_true_f32(true_anomaly)

=item true_from_mean(mean_anomaly, e)

=item true_from_mean_f32(mean_anomaly, e)

=item time_of_flight(p, e, nu1, nu2, mu)

=item time_of_flight_f32(p, e, nu1, nu2, mu)

=item true_at_time(p, e, nu0, dt, mu)

=item true_at_time_f32(p, e, nu0, dt, mu)

=item hohmann(r1, r2, mu)

=item hohmann_f32(r1, r2, mu)

=item bielliptic(r1, rb, r2, mu)

=item bielliptic_f32(r1, rb, r2, mu)

=item plane_change(v, angle)

=item plane_change_f32(v, angle)

=item combined_plane_change(v1, v2, angle)

=item combined_plane_change_f32(v1, v2, angle)

=item departure_delta_v(r, v_inf, mu)

=item departure_delta_v_f32(r, v_inf, mu)

=item phasing(r, phase, revs, mu)

=item phasing_f32(r, phase, revs, mu)

=item rendezvous_phase_angle(r1, r2, mu)

=item rendezvous_phase_angle_f32(r1, r2, mu)

=item stumpff_c2(psi)

=item stumpff_c2_f32(psi)

=item stumpff_c3(psi)

=item stumpff_c3_f32(psi)

=back

These functions follow the core domains: elliptic eccentricity is in [0,1),
hyperbolic eccentricity exceeds 1, and lengths and mu must be positive. revs is
a uint32 count. See the Rust API for each mathematical method and domain.

=head1 ERRORS

A nonzero C status throws a Math::RiceMath::Orbit::Error subclass:
InvalidInput, NoValue, NoConvergence, NullPointer, Panic or UnknownError.
Accessors expose status, kind, kind_name, field, reason, position and the numeric
fields marked valid by the C detail mask. Missing libraries throw LibraryNotFound;
its message names RICEMATH_ORBIT_LIB and the repository default path.

=head1 LICENSE

MIT OR Apache-2.0

=cut
