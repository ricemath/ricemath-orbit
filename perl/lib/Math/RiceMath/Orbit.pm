package Math::RiceMath::Orbit;
use 5.020;
use strict;
use warnings;
use Exporter qw(import);
our $VERSION = 'v0.1.2';
our @EXPORT_OK;
require Math::RiceMath::Orbit::FFI;
use Carp           qw(croak);
use File::Basename qw(dirname);
use File::Spec;

sub library_names {
    my ($platform) = @_;
    return qw(ricemath_orbit_capi.dll libricemath_orbit_capi.dll) if $platform eq 'MSWin32';
    return ('libricemath_orbit_capi.dylib')                       if $platform eq 'darwin';
    return ('libricemath_orbit_capi.so');
}

sub scan_library {
    my ( $names, @dirs ) = @_;
    for my $dir (@dirs) {
        next if !defined $dir || ref $dir || !length $dir;
        for my $name ( @{$names} ) {
            my $path = File::Spec->catfile( $dir, $name );
            return $path if -f $path;
        }
    }
    return;
}

sub find_library {
    my @names    = library_names($^O);
    my $root     = File::Spec->rel2abs( File::Spec->catdir( dirname(__FILE__), ('..') x 4 ) );
    my $default  = File::Spec->catdir( $root, 'target', 'release' );
    my $override = $ENV{RICEMATH_ORBIT_LIB};
    if ( !defined $override || !length $override ) {
        my @alien = eval { require Alien::RiceMath; Alien::RiceMath->dynamic_libs() };
        @alien = @{ $alien[0] } if @alien == 1 && ref $alien[0] eq 'ARRAY';
        for my $path (@alien) {
            return $path if defined $path && -f $path;
        }
        my $path = scan_library( \@names,
            map { File::Spec->catdir( $_, 'auto', 'share', 'dist', 'Math-RiceMath-Orbit' ) }
            grep { !ref } @INC );
        return $path if defined $path;
        $path = eval {
            require FFI::CheckLib;
            FFI::CheckLib::find_lib( lib => 'ricemath_orbit_capi' );
        };
        return $path if defined $path && -f $path;
        my @variables = $^O eq 'MSWin32' ? ('PATH') : qw(LD_LIBRARY_PATH DYLD_LIBRARY_PATH);
        my $separator = $^O eq 'MSWin32' ? qr/;/xms : qr/:/xms;
        my @dirs      = map { split $separator, $ENV{$_} // q{} } @variables;
        $path = scan_library( \@names, @dirs, '/usr/local/lib', '/usr/lib',
            '/opt/homebrew/lib', $default );
        return $path if defined $path;
    }
    else {
        return $override if -f $override;
    }
    croak Math::RiceMath::Orbit::Error::LibraryNotFound->new(
              message => 'Cannot find RiceMath library: RICEMATH_ORBIT_LIB ('
            . ( $override // q{} )
            . '); expected '
            . join( ', ', @names )
            . "; repository default ($default); download https://github.com/ricemath/ricemath-orbit/releases"
    );
}

my %layouts = (
    propagate_j2_secular            => [qw(Classical)],
    propagate                       => [qw(State)],
    lambert_min_energy              => [qw(Pair)],
    lambert_multi                   => [qw(Lambert)],
    lambert                         => [qw(Lambert)],
    lambert_izzo                    => [qw(Lambert)],
    lambert_izzo_multi              => [qw(Lambert)],
    equinoctial_to_classical        => [qw(Classical)],
    classical_to_equinoctial        => [qw(Equinoctial)],
    state_to_equinoctial            => [qw(Equinoctial)],
    equinoctial_to_state            => [qw(State)],
    delaunay_to_classical           => [qw(Classical)],
    classical_to_delaunay           => [qw(Delaunay)],
    state_to_classical              => [qw(Classical)],
    classical_to_state              => [qw(State)],
    cross                           => [qw(Vector)],
    scale                           => [qw(Vector)],
    sub                             => [qw(Vector)],
    add                             => [qw(Vector)],
    hohmann                         => [ 'Hohmann',    qw(dv1 dv2 tof) ],
    phasing                         => [ 'Hohmann',    qw(dv1 dv2 tof) ],
    bielliptic                      => [ 'Bielliptic', qw(dv1 dv2 dv3 tof) ],
    j2_rates                        => [ 'Rates',      qw(raan_dot argp_dot mean_anomaly_dot) ],
    cr3bp_acceleration              => [qw(Vector)],
    cr3bp_to_si                     => [qw(State)],
    cr3bp_from_si                   => [qw(State)],
    lagrange_points                 => [qw(Lagrange)],
    state_transition_matrix         => [qw(Matrix6)],
    propagate_covariance            => [qw(Matrix6)],
    propagate_covariance_with_noise => [qw(Matrix6)],
    propagate_j2_secular     => [qw(Classical)],
    propagate                => [qw(State)],
    lambert_min_energy       => [qw(Pair)],
    lambert_multi            => [qw(Lambert)],
    lambert                  => [qw(Lambert)],
    lambert_izzo             => [qw(Lambert)],
    lambert_izzo_multi       => [qw(Lambert)],
    equinoctial_to_classical => [qw(Classical)],
    classical_to_equinoctial => [qw(Equinoctial)],
    state_to_equinoctial     => [qw(Equinoctial)],
    equinoctial_to_state     => [qw(State)],
    delaunay_to_classical    => [qw(Classical)],
    classical_to_delaunay    => [qw(Delaunay)],
    state_to_classical       => [qw(Classical)],
    classical_to_state       => [qw(State)],
    cross                    => [qw(Vector)],
    scale                    => [qw(Vector)],
    sub                      => [qw(Vector)],
    add                      => [qw(Vector)],
    hohmann                  => [ 'Hohmann',    qw(dv1 dv2 tof) ],
    phasing                  => [ 'Hohmann',    qw(dv1 dv2 tof) ],
    bielliptic               => [ 'Bielliptic', qw(dv1 dv2 dv3 tof) ],
    j2_rates                 => [ 'Rates',      qw(raan_dot argp_dot mean_anomaly_dot) ],
    cw_state_transition      => [qw(Matrix6)],
    cw_propagate             => [qw(State)],
    cw_two_impulse           => [qw(Lambert)]
);
my @functions = (
    [qw(add rm_orbit_add a:Vector b:Vector)],
    [qw(sub rm_orbit_sub a:Vector b:Vector)],
    [qw(scale rm_orbit_scale s a:Vector)],
    [qw(dot rm_orbit_dot a:Vector b:Vector)],
    [qw(cross rm_orbit_cross a:Vector b:Vector)],
    [qw(norm rm_orbit_norm a:Vector)],
    [qw(classical_to_state rm_orbit_classical_to_state elements:Classical mu)],
    [qw(state_to_classical rm_orbit_state_to_classical state:State mu)],
    [qw(classical_to_delaunay rm_orbit_classical_to_delaunay elements:Classical mu)],
    [qw(delaunay_to_classical rm_orbit_delaunay_to_classical d:Delaunay mu)],
    [qw(flight_path_angle rm_orbit_flight_path_angle e nu)],
    [qw(radius_at_true rm_orbit_radius_at_true p e nu)],
    [qw(speed_at_true rm_orbit_speed_at_true p e nu mu)],
    [qw(true_at_radius rm_orbit_true_at_radius p e r)],
    [qw(equinoctial_to_state rm_orbit_equinoctial_to_state elements:Equinoctial mu)],
    [qw(state_to_equinoctial rm_orbit_state_to_equinoctial state:State mu)],
    [qw(classical_to_equinoctial rm_orbit_classical_to_equinoctial elements:Classical)],
    [qw(equinoctial_to_classical rm_orbit_equinoctial_to_classical elements:Equinoctial)],
    [qw(mean_longitude_from_true rm_orbit_mean_longitude_from_true f g true_longitude)],
    [qw(eccentric_longitude_from_mean rm_orbit_eccentric_longitude_from_mean f g mean_longitude)],
    [qw(true_longitude_from_mean rm_orbit_true_longitude_from_mean f g mean_longitude)],
    [qw(lambert rm_orbit_lambert r1:Vector r2:Vector tof mu direction)],
    [   qw(lambert_multi rm_orbit_lambert_multi r1:Vector r2:Vector tof mu direction revs right_branch)
    ],
    [qw(lambert_min_energy rm_orbit_lambert_min_energy r1:Vector r2:Vector mu direction)],
    [qw(lambert_parabolic_time rm_orbit_lambert_parabolic_time r1:Vector r2:Vector mu direction)],
    [qw(universal_anomaly rm_orbit_universal_anomaly r0 rv0 alpha dt mu)],
    [qw(propagate rm_orbit_propagate state:State dt mu)],
    [qw(propagate_j2_secular rm_orbit_propagate_j2_secular elements:Classical dt mu j2 r_eq)],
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
    [   qw(sun_synchronous_semi_major_axis rm_orbit_sun_synchronous_semi_major_axis e i raan_dot mu j2 r_eq)
    ],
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
    [qw(lambert_izzo rm_orbit_lambert_izzo r1:Vector r2:Vector tof mu direction)],
    [   qw(lambert_izzo_multi rm_orbit_lambert_izzo_multi r1:Vector r2:Vector tof mu direction revs right_branch)
    ],
    [qw(cr3bp_mass_ratio rm_orbit_cr3bp_mass_ratio m1 m2)],
    [qw(cr3bp_angular_rate rm_orbit_cr3bp_angular_rate a mu)],
    [qw(cr3bp_time_to_si rm_orbit_cr3bp_time_to_si t n)],
    [qw(cr3bp_time_from_si rm_orbit_cr3bp_time_from_si t n)],
    [qw(cr3bp_to_si rm_orbit_cr3bp_to_si state:State a n)],
    [qw(cr3bp_from_si rm_orbit_cr3bp_from_si state:State a n)],
    [qw(cr3bp_acceleration rm_orbit_cr3bp_acceleration r:Vector v:Vector m)],
    [qw(jacobi_constant rm_orbit_jacobi_constant r:Vector v:Vector m)],
    [qw(lagrange_points rm_orbit_lagrange_points m)],
    [qw(state_transition_matrix rm_orbit_state_transition_matrix state:State dt mu)],
    [qw(propagate_covariance rm_orbit_propagate_covariance state:State cov:Matrix6 dt mu)],
    [   qw(propagate_covariance_with_noise rm_orbit_propagate_covariance_with_noise state:State cov:Matrix6 noise:Matrix6 dt mu)
    [qw(hill_drift_per_orbit rm_orbit_hill_drift_per_orbit da)],
    [qw(hill_drift_rate rm_orbit_hill_drift_rate n da)],
    [qw(edelbaum_delta_v rm_orbit_edelbaum_delta_v v0 vf di)],
    [qw(edelbaum_start_yaw rm_orbit_edelbaum_start_yaw v0 vf di)],
    [qw(constant_acceleration_time rm_orbit_constant_acceleration_time dv a)],
    [qw(oberth_excess_speed rm_orbit_oberth_excess_speed v_inf dv rp mu)],
    [qw(ground_track_shift rm_orbit_ground_track_shift period omega)],
    [qw(cw_state_transition rm_orbit_cw_state_transition n t)],
    [qw(cw_propagate rm_orbit_cw_propagate state:State n t)],
    [qw(cw_two_impulse rm_orbit_cw_two_impulse state:State n tof)],
    [   qw(repeat_ground_track_semi_major_axis rm_orbit_repeat_ground_track_semi_major_axis revs days omega mu)
    ],
);

# Text and record functions are written by hand in the FFI loader.
for my $name (qw(tle_checksum parse_tle sgp4_init)) {
    push @EXPORT_OK, $name;
    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Install only the fixed public function table.
    no strict 'refs';
    *{$name} = \&{ 'Math::RiceMath::Orbit::FFI::' . $name };
}

for my $row (@functions) {
    my ( $name, $cname, @args ) = @{$row};
    my ( $layout, @fields ) = @{ $layouts{$name} // [] };
    for my $single ( 0, 1 ) {
        my $suffix = $single ? '_f32' : q{};
        my $public = $name . $suffix;
        push @EXPORT_OK, $public;
        ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Install only the fixed public function table.
        no strict 'refs';
        *{$public} = Math::RiceMath::Orbit::FFI->wrapper( $cname . $suffix,
            \@args, $single, $layout, \@fields );
    }
}
1;
__END__

=head1 NAME

Math::RiceMath::Orbit - Orbital mechanics functions from a verified Rust core

=head1 VERSION

This document describes version v0.1.2.

=head1 SYNOPSIS

    use strict;
    use warnings;
    use Math::RiceMath::Orbit qw(true_from_eccentric hohmann);

    printf "true anomaly: %.15g\n", true_from_eccentric( 1.0, 0.3 );
    my $transfer = hohmann( 7000.0, 42164.0, 398600.4418 );
    printf "dv1=%.15g dv2=%.15g tof=%.15g\n", @{$transfer}{qw(dv1 dv2 tof)};

This prints:

    true anomaly: 1.27992405470625
    dv1=2.3367957823862 dv2=1.43393145091793 tof=19178.154205709

=head1 DESCRIPTION

This module calculates orbital mechanics values. It covers anomaly
conversions, orbit transfers, J2 effects, element conversions, Lambert
solutions, and propagation. It also has small vector functions.

The module calls the verified Rust core. It uses the C<<< ricemath-orbit-capi >>>
C shared library through L<FFI::Platypus>. Get prebuilt binaries at
L<https://github.com/ricemath/ricemath-orbit/releases>. You can also set the
C<<< RICEMATH_ORBIT_LIB >>> environment variable to the path of the library.

Arguments are positional. Angles are in radians. Units must be consistent in
one call. The module does no unit conversion.

Shared types:

=over 4

=item Vector

An array reference of three numbers, for example C<<< [7000.0, 0.0, 0.0] >>>.

=item State hash

C<<< { r => [x, y, z], v => [vx, vy, vz] } >>>. All parts are finite. C<<< r >>> is not the zero vector.

=item Classical hash

Keys C<<< p e i raan argp nu >>>. C<<< p >>> is finite and greater than zero. C<<< e >>> is finite and not negative. C<<< i >>> is between 0 and pi.

=item Equinoctial hash

Keys C<<< p f g h k l >>>. C<<< p >>> is finite and greater than zero.

=item Delaunay hash

Keys C<<< big_l big_g big_h l g h >>>.

=item Direction

The integer 0 for prograde travel or 1 for retrograde travel.

=back

=head1 INSTALLATION

Install the prebuilt C<<< ricemath-orbit-capi >>> shared library from
L<https://github.com/ricemath/ricemath-orbit/releases>. You can also set
C<<< RICEMATH_ORBIT_LIB >>> to the path of the library. Then run:

    cpanm Math::RiceMath::Orbit

The module needs Perl 5.20 or newer and L<FFI::Platypus> 2.00 or newer.

=head1 EXPORTS

The module exports nothing by default. Every function is in C<<< @EXPORT_OK >>>.
Ask for the names that you need:

    use Math::RiceMath::Orbit qw(hohmann hohmann_f32);


=head1 FUNCTIONS

Every function exists as C<<< name >>> for double precision and as C<<< name_f32 >>> for single precision. Use one length unit and one time unit in each call. Angles are in radians. Arguments are positional. The module copies the input and does not change it.

=head2 true_from_eccentric

Tells you where a body is on an oval path from its helper-circle angle. Use it to turn that angle into a direction from the central body.

Call form: C<<< true_from_eccentric($eccentric_anomaly, $e) >>>.

For single precision, call C<<< true_from_eccentric_f32 >>> with the same arguments.

Inputs:

C<<< eccentric_anomaly >>>: number; unit none; eccentric anomaly in rad; limits: any finite value.

C<<< e >>>: number; unit dimensionless; dimensionless eccentricity; limits: finite in C<<< [0, 1) >>>.

Returns: A number. True anomaly in rad, with full turns retained.

Errors:

C<<< Math::RiceMath::Orbit::Error::InvalidInput >>>: an input breaks a limit in the Inputs table. Correct the input and call again.

C<<< Math::RiceMath::Orbit::Error::NoValue >>>: a calculated value is not finite. Use smaller or less extreme inputs.

Example:

    true_from_eccentric( 1.0, 0.3 )

Printed result:

    1.27992405470625

Method: Uses a half-angle correction that stays accurate near a parabola.


=head2 true_from_eccentric_f32

Single-precision twin of L</true_from_eccentric>. It takes the same arguments and gives the same kind of result.

Call form: C<<< true_from_eccentric_f32(...) >>> with the arguments of L</true_from_eccentric>.

The arguments pass as 32-bit floats. The result has about 7 digits. Print it with C<<< %.6g >>>.

Errors: the same classes as L</true_from_eccentric>.


=head2 eccentric_from_true

Finds the helper-circle angle for a known direction on an oval path. Use it before you calculate elapsed time.

Call form: C<<< eccentric_from_true($true_anomaly, $e) >>>.

For single precision, call C<<< eccentric_from_true_f32 >>> with the same arguments.

Inputs:

C<<< true_anomaly >>>: number; unit none; true anomaly in rad; limits: any finite value.

C<<< e >>>: number; unit dimensionless; dimensionless eccentricity; limits: finite in C<<< [0, 1) >>>.

Returns: A number. Eccentric anomaly in rad, with full turns retained.

Errors:

C<<< Math::RiceMath::Orbit::Error::InvalidInput >>>: an input breaks a limit in the Inputs table. Correct the input and call again.

C<<< Math::RiceMath::Orbit::Error::NoValue >>>: a calculated value is not finite. Use smaller or less extreme inputs.

Example:

    eccentric_from_true( 1.0, 0.3 )

Printed result:

    0.76252338611601

Method: Uses the inverse half-angle correction.


=head2 eccentric_from_true_f32

Single-precision twin of L</eccentric_from_true>. It takes the same arguments and gives the same kind of result.

Call form: C<<< eccentric_from_true_f32(...) >>> with the arguments of L</eccentric_from_true>.

The arguments pass as 32-bit floats. The result has about 7 digits. Print it with C<<< %.6g >>>.

Errors: the same classes as L</eccentric_from_true>.


=head2 mean_from_eccentric

Turns an oval path location into a time coordinate. Use it to connect that location to time.

Call form: C<<< mean_from_eccentric($eccentric_anomaly, $e) >>>.

For single precision, call C<<< mean_from_eccentric_f32 >>> with the same arguments.

Inputs:

C<<< eccentric_anomaly >>>: number; unit none; eccentric anomaly in rad; limits: any finite value.

C<<< e >>>: number; unit dimensionless; dimensionless eccentricity; limits: finite in C<<< [0, 1) >>>.

Returns: A number. Elliptic mean anomaly in rad, with full turns retained.

Errors:

C<<< Math::RiceMath::Orbit::Error::InvalidInput >>>: an input breaks a limit in the Inputs table. Correct the input and call again.

C<<< Math::RiceMath::Orbit::Error::NoValue >>>: a calculated value is not finite. Use smaller or less extreme inputs.

Example:

    mean_from_eccentric( 1.0, 0.3 )

Printed result:

    0.747558704557631

Method: Evaluates Kepler's equation with a series near zero.


=head2 mean_from_eccentric_f32

Single-precision twin of L</mean_from_eccentric>. It takes the same arguments and gives the same kind of result.

Call form: C<<< mean_from_eccentric_f32(...) >>> with the arguments of L</mean_from_eccentric>.

The arguments pass as 32-bit floats. The result has about 7 digits. Print it with C<<< %.6g >>>.

Errors: the same classes as L</mean_from_eccentric>.


=head2 true_from_hyperbolic

Tells you the direction to a body on an open escape path. Use it when its location is given by the hyperbolic helper coordinate.

Call form: C<<< true_from_hyperbolic($hyperbolic_anomaly, $e) >>>.

For single precision, call C<<< true_from_hyperbolic_f32 >>> with the same arguments.

Inputs:

C<<< hyperbolic_anomaly >>>: number; unit dimensionless; dimensionless hyperbolic anomaly; limits: any finite value.

C<<< e >>>: number; unit dimensionless; dimensionless eccentricity; limits: finite and greater than one.

Returns: A number. True anomaly in rad.

Errors:

C<<< Math::RiceMath::Orbit::Error::InvalidInput >>>: an input breaks a limit in the Inputs table. Correct the input and call again.

C<<< Math::RiceMath::Orbit::Error::NoValue >>>: a calculated value is not finite. Use smaller or less extreme inputs.

Example:

    true_from_hyperbolic( 1.0, 1.5 )

Printed result:

    1.60357258003599

Method: Uses hyperbolic half-angle functions.


=head2 true_from_hyperbolic_f32

Single-precision twin of L</true_from_hyperbolic>. It takes the same arguments and gives the same kind of result.

Call form: C<<< true_from_hyperbolic_f32(...) >>> with the arguments of L</true_from_hyperbolic>.

The arguments pass as 32-bit floats. The result has about 7 digits. Print it with C<<< %.6g >>>.

Errors: the same classes as L</true_from_hyperbolic>.


=head2 hyperbolic_from_true

Finds the helper coordinate for a known direction on an open escape path. Use it before you calculate the time at that location.

Call form: C<<< hyperbolic_from_true($true_anomaly, $e) >>>.

For single precision, call C<<< hyperbolic_from_true_f32 >>> with the same arguments.

Inputs:

C<<< true_anomaly >>>: number; unit none; true anomaly; limits: it must lie strictly between the hyperbola's asymptotes in rad; any finite value.

C<<< e >>>: number; unit dimensionless; dimensionless eccentricity; limits: finite and greater than one.

Returns: A number. Dimensionless hyperbolic anomaly.

Errors:

C<<< Math::RiceMath::Orbit::Error::InvalidInput >>>: an input breaks a limit in the Inputs table; the direction is at; beyond an asymptote. Correct the input and call again.

C<<< Math::RiceMath::Orbit::Error::NoValue >>>: the answer is not finite; full turns are not accepted. Use smaller or less extreme inputs.

Example:

    hyperbolic_from_true( 1.0, 1.5 )

Printed result:

    0.498713495861416

Method: Uses the inverse hyperbolic half-angle relation.


=head2 hyperbolic_from_true_f32

Single-precision twin of L</hyperbolic_from_true>. It takes the same arguments and gives the same kind of result.

Call form: C<<< hyperbolic_from_true_f32(...) >>> with the arguments of L</hyperbolic_from_true>.

The arguments pass as 32-bit floats. The result has about 7 digits. Print it with C<<< %.6g >>>.

Errors: the same classes as L</hyperbolic_from_true>.


=head2 mean_from_hyperbolic

Turns a location on an open escape path into a time coordinate. Use it to connect that location to time.

Call form: C<<< mean_from_hyperbolic($hyperbolic_anomaly, $e) >>>.

For single precision, call C<<< mean_from_hyperbolic_f32 >>> with the same arguments.

Inputs:

C<<< hyperbolic_anomaly >>>: number; unit dimensionless; dimensionless hyperbolic anomaly; limits: any finite value.

C<<< e >>>: number; unit dimensionless; dimensionless eccentricity; limits: finite and greater than one.

Returns: A number. Dimensionless hyperbolic mean anomaly.

Errors:

C<<< Math::RiceMath::Orbit::Error::InvalidInput >>>: an input breaks a limit in the Inputs table. Correct the input and call again.

C<<< Math::RiceMath::Orbit::Error::NoValue >>>: a calculated value is not finite. Use smaller or less extreme inputs.

Example:

    mean_from_hyperbolic( 1.0, 1.5 )

Printed result:

    0.762801790465702

Method: Evaluates the hyperbolic Kepler relation with a series near zero.


=head2 mean_from_hyperbolic_f32

Single-precision twin of L</mean_from_hyperbolic>. It takes the same arguments and gives the same kind of result.

Call form: C<<< mean_from_hyperbolic_f32(...) >>> with the arguments of L</mean_from_hyperbolic>.

The arguments pass as 32-bit floats. The result has about 7 digits. Print it with C<<< %.6g >>>.

Errors: the same classes as L</mean_from_hyperbolic>.


=head2 eccentric_from_mean

Finds the helper-circle angle after a known amount of progress around an oval path. Use it to solve for position from a time coordinate.

Call form: C<<< eccentric_from_mean($mean_anomaly, $e) >>>.

For single precision, call C<<< eccentric_from_mean_f32 >>> with the same arguments.

Inputs:

C<<< mean_anomaly >>>: number; unit none; elliptic mean anomaly in rad; limits: any finite value.

C<<< e >>>: number; unit dimensionless; dimensionless eccentricity; limits: finite in C<<< [0, 1) >>>.

Returns: A number. Eccentric anomaly in rad, with full turns retained.

Errors:

C<<< Math::RiceMath::Orbit::Error::InvalidInput >>>: an input breaks a limit in the Inputs table. Correct the input and call again.

C<<< Math::RiceMath::Orbit::Error::NoValue >>>: a calculated value is not finite. Use smaller or less extreme inputs.

C<<< Math::RiceMath::Orbit::Error::NoConvergence >>>: the equation search cannot finish within its limits. Check that the inputs describe a real orbit, then try nearer values.

Example:

    eccentric_from_mean( 1.0, 0.3 )

Printed result:

    1.28809131321184

Method: Solves Kepler's equation with bounded Newton steps.


=head2 eccentric_from_mean_f32

Single-precision twin of L</eccentric_from_mean>. It takes the same arguments and gives the same kind of result.

Call form: C<<< eccentric_from_mean_f32(...) >>> with the arguments of L</eccentric_from_mean>.

The arguments pass as 32-bit floats. The result has about 7 digits. Print it with C<<< %.6g >>>.

Errors: the same classes as L</eccentric_from_mean>.


=head2 hyperbolic_from_mean

Finds the helper coordinate after a known amount of progress along an open escape path. Use it to solve for position from time.

Call form: C<<< hyperbolic_from_mean($mean_anomaly, $e) >>>.

For single precision, call C<<< hyperbolic_from_mean_f32 >>> with the same arguments.

Inputs:

C<<< mean_anomaly >>>: number; unit dimensionless; dimensionless hyperbolic mean anomaly; limits: any finite value.

C<<< e >>>: number; unit dimensionless; dimensionless eccentricity; limits: finite and greater than one.

Returns: A number. Dimensionless hyperbolic anomaly.

Errors:

C<<< Math::RiceMath::Orbit::Error::InvalidInput >>>: an input breaks a limit in the Inputs table. Correct the input and call again.

C<<< Math::RiceMath::Orbit::Error::NoValue >>>: a calculated value is not finite. Use smaller or less extreme inputs.

C<<< Math::RiceMath::Orbit::Error::NoConvergence >>>: the equation search cannot finish within its limits. Check that the inputs describe a real orbit, then try nearer values.

Example:

    hyperbolic_from_mean( 1.0, 1.5 )

Printed result:

    1.16163544450461

Method: Solves the hyperbolic Kepler equation with bounded Newton steps.


=head2 hyperbolic_from_mean_f32

Single-precision twin of L</hyperbolic_from_mean>. It takes the same arguments and gives the same kind of result.

Call form: C<<< hyperbolic_from_mean_f32(...) >>> with the arguments of L</hyperbolic_from_mean>.

The arguments pass as 32-bit floats. The result has about 7 digits. Print it with C<<< %.6g >>>.

Errors: the same classes as L</hyperbolic_from_mean>.


=head2 true_from_parabolic_mean

Tells you the direction to a body on the boundary between a bound orbit and escape. Use it when you know the parabolic time coordinate.

Call form: C<<< true_from_parabolic_mean($mean_anomaly) >>>.

For single precision, call C<<< true_from_parabolic_mean_f32 >>> with the same arguments.

Inputs:

C<<< mean_anomaly >>>: number; unit dimensionless; dimensionless parabolic mean anomaly from Barker's equation; limits: any finite value.

Returns: A number. True anomaly in rad.

Errors:

C<<< Math::RiceMath::Orbit::Error::InvalidInput >>>: an input breaks a limit in the Inputs table. Correct the input and call again.

C<<< Math::RiceMath::Orbit::Error::NoValue >>>: a calculated value is not finite. Use smaller or less extreme inputs.

Example:

    true_from_parabolic_mean( 1.0 )

Printed result:

    1.37091962104645

Method: Solves Barker's cubic relation with inverse hyperbolic functions.


=head2 true_from_parabolic_mean_f32

Single-precision twin of L</true_from_parabolic_mean>. It takes the same arguments and gives the same kind of result.

Call form: C<<< true_from_parabolic_mean_f32(...) >>> with the arguments of L</true_from_parabolic_mean>.

The arguments pass as 32-bit floats. The result has about 7 digits. Print it with C<<< %.6g >>>.

Errors: the same classes as L</true_from_parabolic_mean>.


=head2 parabolic_mean_from_true

Finds the time coordinate at a known direction on a parabolic path. Use it to connect a location to time.

Call form: C<<< parabolic_mean_from_true($true_anomaly) >>>.

For single precision, call C<<< parabolic_mean_from_true_f32 >>> with the same arguments.

Inputs:

C<<< true_anomaly >>>: number; unit none; true anomaly, with magnitude less than mathematical pi in rad; limits: any finite value.

Returns: A number. Dimensionless parabolic mean anomaly.

Errors:

C<<< Math::RiceMath::Orbit::Error::InvalidInput >>>: lies at; beyond the parabolic asymptote; while C<<< f32::PI >>> lies outside. Correct the input and call again.

C<<< Math::RiceMath::Orbit::Error::NoValue >>>: the angle is not finite; gives an answer that is not finite; C<<< f64::PI >>> lies inside mathematical pi. Use smaller or less extreme inputs.

Example:

    parabolic_mean_from_true( 1.0 )

Printed result:

    0.600649828874345

Method: Evaluates Barker's equation from the tangent of half the angle.


=head2 parabolic_mean_from_true_f32

Single-precision twin of L</parabolic_mean_from_true>. It takes the same arguments and gives the same kind of result.

Call form: C<<< parabolic_mean_from_true_f32(...) >>> with the arguments of L</parabolic_mean_from_true>.

The arguments pass as 32-bit floats. The result has about 7 digits. Print it with C<<< %.6g >>>.

Errors: the same classes as L</parabolic_mean_from_true>.


=head2 true_from_mean

Tells you the direction to a body from its time coordinate. Use it when the path can be closed or open.

Call form: C<<< true_from_mean($mean_anomaly, $e) >>>.

For single precision, call C<<< true_from_mean_f32 >>> with the same arguments.

Inputs:

C<<< mean_anomaly >>>: number; unit dimensionless; finite mean anomaly; limits: rad for an ellipse, dimensionless hyperbolic mean anomaly for a hyperbola, or Barker's parabolic mean anomaly for a parabola.

C<<< e >>>: number; unit dimensionless; dimensionless eccentricity; limits: finite and at least zero.

Returns: A number. True anomaly in rad; full turns are retained for an ellipse.

Errors:

C<<< Math::RiceMath::Orbit::Error::InvalidInput >>>: an input breaks a limit in the Inputs table. Correct the input and call again.

C<<< Math::RiceMath::Orbit::Error::NoValue >>>: a calculated value is not finite. Use smaller or less extreme inputs.

C<<< Math::RiceMath::Orbit::Error::NoConvergence >>>: the equation search cannot finish within its limits. Check that the inputs describe a real orbit, then try nearer values.

Example:

    true_from_mean( 1.0, 0.3 )

Printed result:

    1.5937661331096

Method: Selects the elliptic, parabolic, or hyperbolic solver from eccentricity.


=head2 true_from_mean_f32

Single-precision twin of L</true_from_mean>. It takes the same arguments and gives the same kind of result.

Call form: C<<< true_from_mean_f32(...) >>> with the arguments of L</true_from_mean>.

The arguments pass as 32-bit floats. The result has about 7 digits. Print it with C<<< %.6g >>>.

Errors: the same classes as L</true_from_mean>.


=head2 stumpff_c2

Calculates a helper value for a calculation of time and position that works for open and closed paths. Use it when you implement a universal-variable calculation.

Call form: C<<< stumpff_c2($psi) >>>.

For single precision, call C<<< stumpff_c2_f32 >>> with the same arguments.

Inputs:

C<<< psi >>>: number; unit dimensionless; dimensionless universal-variable argument C<<< alpha * chi^2 >>>; limits: any finite value.

Returns: A number. Dimensionless helper value; at zero the value is one half.

Errors:

C<<< Math::RiceMath::Orbit::Error::InvalidInput >>>: the result overflows the selected float type. Correct the input and call again.

C<<< Math::RiceMath::Orbit::Error::NoValue >>>: the input is not finite. Use smaller or less extreme inputs.

Example:

    stumpff_c2( 1.0 )

Printed result:

    0.45969769413186

Method: Uses a series near zero and trigonometric or hyperbolic forms elsewhere.


=head2 stumpff_c2_f32

Single-precision twin of L</stumpff_c2>. It takes the same arguments and gives the same kind of result.

Call form: C<<< stumpff_c2_f32(...) >>> with the arguments of L</stumpff_c2>.

The arguments pass as 32-bit floats. The result has about 7 digits. Print it with C<<< %.6g >>>.

Errors: the same classes as L</stumpff_c2>.


=head2 stumpff_c3

Calculates a helper value for a calculation of time and position that works for open and closed paths. Use it when you implement a universal-variable calculation.

Call form: C<<< stumpff_c3($psi) >>>.

For single precision, call C<<< stumpff_c3_f32 >>> with the same arguments.

Inputs:

C<<< psi >>>: number; unit dimensionless; dimensionless universal-variable argument C<<< alpha * chi^2 >>>; limits: any finite value.

Returns: A number. Dimensionless helper value; at zero the value is one sixth.

Errors:

C<<< Math::RiceMath::Orbit::Error::InvalidInput >>>: the result overflows the selected float type. Correct the input and call again.

C<<< Math::RiceMath::Orbit::Error::NoValue >>>: the input is not finite. Use smaller or less extreme inputs.

Example:

    stumpff_c3( 1.0 )

Printed result:

    0.158529015192103

Method: Uses a series near zero and trigonometric or hyperbolic forms elsewhere.


=head2 stumpff_c3_f32

Single-precision twin of L</stumpff_c3>. It takes the same arguments and gives the same kind of result.

Call form: C<<< stumpff_c3_f32(...) >>> with the arguments of L</stumpff_c3>.

The arguments pass as 32-bit floats. The result has about 7 digits. Print it with C<<< %.6g >>>.

Errors: the same classes as L</stumpff_c3>.


=head2 j2_rates

Estimates how a planet's bulge slowly turns an oval orbit and changes its timing. Use it to estimate average changes rather than changes within one orbit.

Call form: C<<< j2_rates($a, $e, $i, $mu, $j2, $r_eq) >>>.

For single precision, call C<<< j2_rates_f32 >>> with the same arguments.

Inputs:

C<<< a >>>: number; unit C<<< L >>>; semi-major axis; limits: finite and greater than zero.

C<<< e >>>: number; unit dimensionless; dimensionless eccentricity; limits: finite in C<<< [0, 1) >>>.

C<<< i >>>: number; unit none; inclination in rad; limits: finite in C<<< [0, pi] >>> with mathematical pi as the upper bound.

C<<< mu >>>: number; unit C<<< L^3/t^2 >>>; gravity strength; limits: finite and greater than zero.

C<<< j2 >>>: number; unit dimensionless; dimensionless bulge coefficient; limits: any finite value, including zero and either sign.

C<<< r_eq >>>: number; unit C<<< L >>>; equatorial radius of the central body; limits: finite and greater than zero.

Returns: Hash reference. C<<< raan_dot >>>, C<<< argp_dot >>>, and C<<< mean_anomaly_dot >>> in C<<< rad/t >>>; the last includes ordinary mean motion.

Errors:

C<<< Math::RiceMath::Orbit::Error::InvalidInput >>>: an input breaks a limit in the Inputs table. Correct the input and call again.

C<<< Math::RiceMath::Orbit::Error::NoValue >>>: a calculated value is not finite. Use smaller or less extreme inputs.

Example:

    j2_rates( 7000.0, 0.01, 0.9, 398600.4418, 0.00108263, 6378.137 )

Printed result:

    argp_dot=6.77415439721223e-07 mean_anomaly_dot=0.0010781233184768 raan_dot=-9.03627802617611e-07

Method: Evaluates the first-order secular J2 relations.


=head2 j2_rates_f32

Single-precision twin of L</j2_rates>. It takes the same arguments and gives the same kind of result.

Call form: C<<< j2_rates_f32(...) >>> with the arguments of L</j2_rates>.

The arguments pass as 32-bit floats. The result has about 7 digits. Print it with C<<< %.6g >>>.

Errors: the same classes as L</j2_rates>.


=head2 hohmann

Tells you the two velocity changes and travel time between circular paths in the same plane. Use it to plan a direct change of orbit height.

Call form: C<<< hohmann($r1, $r2, $mu) >>>.

For single precision, call C<<< hohmann_f32 >>> with the same arguments.

Inputs:

C<<< r1 >>>: number; unit C<<< L >>>; starting circular radius; limits: finite and greater than zero.

C<<< r2 >>>: number; unit C<<< L >>>; ending circular radius; limits: finite and greater than zero.

C<<< mu >>>: number; unit C<<< L^3/t^2 >>>; gravity strength; limits: finite and greater than zero.

Returns: Hash reference. C<<< dv1 >>>, C<<< dv2 >>> in C<<< L/t >>> and C<<< tof >>> in C<<< t >>>; inward-transfer changes are negative.

Errors:

C<<< Math::RiceMath::Orbit::Error::InvalidInput >>>: an input breaks a limit in the Inputs table. Correct the input and call again.

C<<< Math::RiceMath::Orbit::Error::NoValue >>>: a calculated value is not finite. Use smaller or less extreme inputs.

Example:

    hohmann( 7000.0, 42164.0, 398600.4418 )

Printed result:

    dv1=2.3367957823862 dv2=1.43393145091793 tof=19178.154205709

Method: Uses circular and transfer-ellipse speeds with stable differences and half an ellipse period.


=head2 hohmann_f32

Single-precision twin of L</hohmann>. It takes the same arguments and gives the same kind of result.

Call form: C<<< hohmann_f32(...) >>> with the arguments of L</hohmann>.

The arguments pass as 32-bit floats. The result has about 7 digits. Print it with C<<< %.6g >>>.

Errors: the same classes as L</hohmann>.


=head2 bielliptic

Tells you the three velocity changes and travel time for a change through an intermediate high point. Use it to compare this route with a direct two-burn transfer.

Call form: C<<< bielliptic($r1, $rb, $r2, $mu) >>>.

For single precision, call C<<< bielliptic_f32 >>> with the same arguments.

Inputs:

C<<< r1 >>>: number; unit C<<< L >>>; starting circular radius; limits: finite and greater than zero.

C<<< rb >>>: number; unit C<<< L >>>; intermediate apoapsis radius; limits: finite and greater than zero. It must be at least both C<<< r1 >>> and C<<< r2 >>>.

C<<< r2 >>>: number; unit C<<< L >>>; ending circular radius; limits: finite and greater than zero.

C<<< mu >>>: number; unit C<<< L^3/t^2 >>>; gravity strength; limits: finite and greater than zero.

Returns: Hash reference. C<<< dv1 >>>, C<<< dv2 >>>, C<<< dv3 >>> in C<<< L/t >>> and C<<< tof >>> in C<<< t >>>; C<<< dv1 >>> is outward, C<<< dv2 >>> follows the radius change, and C<<< dv3 >>> is braking.

Errors:

C<<< Math::RiceMath::Orbit::Error::InvalidInput >>>: an input breaks a limit in the Inputs table. Correct the input and call again.

C<<< Math::RiceMath::Orbit::Error::NoValue >>>: a calculated value is not finite. Use smaller or less extreme inputs.

Example:

    bielliptic( 7000.0, 100000.0, 42164.0, 398600.4418 )

Printed result:

    dv1=2.77069837728381 dv2=0.815486157546644 dv3=-0.572185945888535 tof=155877.926148651

Method: Uses speeds at the ends of two transfer ellipses and adds their half periods.


=head2 bielliptic_f32

Single-precision twin of L</bielliptic>. It takes the same arguments and gives the same kind of result.

Call form: C<<< bielliptic_f32(...) >>> with the arguments of L</bielliptic>.

The arguments pass as 32-bit floats. The result has about 7 digits. Print it with C<<< %.6g >>>.

Errors: the same classes as L</bielliptic>.


=head2 phasing

Tells you how to leave a circular path briefly and return at a different time. Use it to close an angular gap to another body.

Call form: C<<< phasing($r, $phase, $revs, $mu) >>>.

For single precision, call C<<< phasing_f32 >>> with the same arguments.

Inputs:

C<<< r >>>: number; unit C<<< L >>>; circular radius; limits: finite and greater than zero.

C<<< phase >>>: number; unit none; target angular lead in rad; limits: finite with magnitude less than mathematical C<<< 2 pi >>>; positive shortens the temporary period.

C<<< revs >>>: unsigned integer; unit dimensionless; temporary-orbit revolution count; limits: integer from 0 to 4294967295.

C<<< mu >>>: number; unit C<<< L^3/t^2 >>>; gravity strength; limits: finite and greater than zero.

Returns: Hash reference. C<<< dv1 >>> and C<<< dv2 >>> are equal burn magnitudes in C<<< L/t >>>; C<<< tof >>> is total time in C<<< t >>>.

Errors:

C<<< Math::RiceMath::Orbit::Error::InvalidInput >>>: an input breaks a limit in the Inputs table; the temporary period; other apsis is not positive. Correct the input and call again.

C<<< Math::RiceMath::Orbit::Error::NoValue >>>: a calculated value is not finite. Use smaller or less extreme inputs.

Example:

    phasing( 7000.0, 0.5, 2, 398600.4418 )

Printed result:

    dv1=0.104242939095984 dv2=0.104242939095984 tof=11193.2146584815

Method: Chooses an ellipse period from the gap and revolution count, then computes its burns.


=head2 phasing_f32

Single-precision twin of L</phasing>. It takes the same arguments and gives the same kind of result.

Call form: C<<< phasing_f32(...) >>> with the arguments of L</phasing>.

The arguments pass as 32-bit floats. The result has about 7 digits. Print it with C<<< %.6g >>>.

Errors: the same classes as L</phasing>.


=head2 plane_change

Tells you the velocity change needed to turn the direction of motion without a speed change. Use it to estimate the cost of a change of orbit plane.

Call form: C<<< plane_change($v, $angle) >>>.

For single precision, call C<<< plane_change_f32 >>> with the same arguments.

Inputs:

C<<< v >>>: number; unit C<<< L/t >>>; speed before and after the turn; limits: finite and at least zero.

C<<< angle >>>: number; unit none; angle between the old and new velocity directions in rad; limits: finite in C<<< [0, pi] >>>.

Returns: A number. Nonnegative delta-v magnitude in C<<< L/t >>>.

Errors:

C<<< Math::RiceMath::Orbit::Error::InvalidInput >>>: an input breaks a limit in the Inputs table. Correct the input and call again.

C<<< Math::RiceMath::Orbit::Error::NoValue >>>: a calculated value is not finite. Use smaller or less extreme inputs.

Example:

    plane_change( 7.5, 0.1 )

Printed result:

    0.749687539060175

Method: Uses the sine of half the turn angle.


=head2 plane_change_f32

Single-precision twin of L</plane_change>. It takes the same arguments and gives the same kind of result.

Call form: C<<< plane_change_f32(...) >>> with the arguments of L</plane_change>.

The arguments pass as 32-bit floats. The result has about 7 digits. Print it with C<<< %.6g >>>.

Errors: the same classes as L</plane_change>.


=head2 combined_plane_change

Tells you the velocity change needed to turn and change speed in one burn. Use it to compare one combined burn with separate burns.

Call form: C<<< combined_plane_change($v1, $v2, $angle) >>>.

For single precision, call C<<< combined_plane_change_f32 >>> with the same arguments.

Inputs:

C<<< v1 >>>: number; unit C<<< L/t >>>; speed before the burn; limits: finite and at least zero.

C<<< v2 >>>: number; unit C<<< L/t >>>; speed after the burn; limits: finite and at least zero.

C<<< angle >>>: number; unit none; angle between the old and new velocity directions in rad; limits: finite in C<<< [0, pi] >>>.

Returns: A number. Nonnegative delta-v magnitude in C<<< L/t >>>.

Errors:

C<<< Math::RiceMath::Orbit::Error::InvalidInput >>>: an input breaks a limit in the Inputs table. Correct the input and call again.

C<<< Math::RiceMath::Orbit::Error::NoValue >>>: a calculated value is not finite. Use smaller or less extreme inputs.

Example:

    combined_plane_change( 7.5, 3.07, 0.5 )

Printed result:

    5.02615389984711

Method: Combines the speed difference and half-angle turn cost with a hypotenuse.


=head2 combined_plane_change_f32

Single-precision twin of L</combined_plane_change>. It takes the same arguments and gives the same kind of result.

Call form: C<<< combined_plane_change_f32(...) >>> with the arguments of L</combined_plane_change>.

The arguments pass as 32-bit floats. The result has about 7 digits. Print it with C<<< %.6g >>>.

Errors: the same classes as L</combined_plane_change>.


=head2 departure_delta_v

Tells you the speed increase needed to leave a circular orbit with a chosen escape speed. Use it to estimate a departure burn.

Call form: C<<< departure_delta_v($r, $v_inf, $mu) >>>.

For single precision, call C<<< departure_delta_v_f32 >>> with the same arguments.

Inputs:

C<<< r >>>: number; unit C<<< L >>>; starting circular radius; limits: finite and greater than zero.

C<<< v_inf >>>: number; unit C<<< L/t >>>; speed remaining far from the central body; limits: finite and at least zero.

C<<< mu >>>: number; unit C<<< L^3/t^2 >>>; gravity strength; limits: finite and greater than zero.

Returns: A number. Departure delta-v magnitude in C<<< L/t >>>.

Errors:

C<<< Math::RiceMath::Orbit::Error::InvalidInput >>>: an input breaks a limit in the Inputs table. Correct the input and call again.

C<<< Math::RiceMath::Orbit::Error::NoValue >>>: a calculated value is not finite. Use smaller or less extreme inputs.

Example:

    departure_delta_v( 7000.0, 3.0, 398600.4418 )

Printed result:

    3.53933531446044

Method: Subtracts circular speed from hyperbolic periapsis speed with a stable quotient.


=head2 departure_delta_v_f32

Single-precision twin of L</departure_delta_v>. It takes the same arguments and gives the same kind of result.

Call form: C<<< departure_delta_v_f32(...) >>> with the arguments of L</departure_delta_v>.

The arguments pass as 32-bit floats. The result has about 7 digits. Print it with C<<< %.6g >>>.

Errors: the same classes as L</departure_delta_v>.


=head2 rendezvous_phase_angle

Tells you how far ahead a target must be when a direct two-burn transfer starts. Use it to time a meeting between circular paths in the same plane.

Call form: C<<< rendezvous_phase_angle($r1, $r2, $mu) >>>.

For single precision, call C<<< rendezvous_phase_angle_f32 >>> with the same arguments.

Inputs:

C<<< r1 >>>: number; unit C<<< L >>>; starting circular radius; limits: finite and greater than zero.

C<<< r2 >>>: number; unit C<<< L >>>; target circular radius; limits: finite and greater than zero.

C<<< mu >>>: number; unit C<<< L^3/t^2 >>>; gravity strength; limits: finite and greater than zero.

Returns: A number. Target lead angle in rad, without wrapping; a negative value means the target is behind.

Errors:

C<<< Math::RiceMath::Orbit::Error::InvalidInput >>>: an input breaks a limit in the Inputs table. Correct the input and call again.

C<<< Math::RiceMath::Orbit::Error::NoValue >>>: a calculated value is not finite. Use smaller or less extreme inputs.

Example:

    rendezvous_phase_angle( 7000.0, 42164.0, 398600.4418 )

Printed result:

    1.74309099036773

Method: Compares the target's circular motion during a Hohmann transfer with half a turn.


=head2 rendezvous_phase_angle_f32

Single-precision twin of L</rendezvous_phase_angle>. It takes the same arguments and gives the same kind of result.

Call form: C<<< rendezvous_phase_angle_f32(...) >>> with the arguments of L</rendezvous_phase_angle>.

The arguments pass as 32-bit floats. The result has about 7 digits. Print it with C<<< %.6g >>>.

Errors: the same classes as L</rendezvous_phase_angle>.


=head2 sun_synchronous_inclination

Finds the tilt that makes an orbit plane turn at a chosen rate. Use it to design a path that follows the Sun's apparent motion.

Call form: C<<< sun_synchronous_inclination($a, $e, $raan_dot, $mu, $j2, $r_eq) >>>.

For single precision, call C<<< sun_synchronous_inclination_f32 >>> with the same arguments.

Inputs:

C<<< a >>>: number; unit C<<< L >>>; semi-major axis; limits: finite and greater than zero.

C<<< e >>>: number; unit dimensionless; dimensionless eccentricity; limits: finite in C<<< [0, 1) >>>.

C<<< raan_dot >>>: number; unit C<<< rad/t >>>; desired node longitude rate; limits: any finite value.

C<<< mu >>>: number; unit C<<< L^3/t^2 >>>; gravity strength; limits: finite and greater than zero.

C<<< j2 >>>: number; unit dimensionless; dimensionless bulge coefficient; limits: any finite value, including zero and either sign.

C<<< r_eq >>>: number; unit C<<< L >>>; equatorial radius of the central body; limits: finite and greater than zero.

Returns: A number. Inclination in C<<< [0, pi] >>> rad.

Errors:

C<<< Math::RiceMath::Orbit::Error::InvalidInput >>>: an input breaks a limit in the Inputs table; the J2 rate factor is zero; the desired rate is unreachable. Correct the input and call again.

C<<< Math::RiceMath::Orbit::Error::NoValue >>>: a calculated value is not finite. Use smaller or less extreme inputs.

Example:

    sun_synchronous_inclination( 7000.0, 0.01, 1.99e-7, 398600.4418, 0.00108263, 6378.137 )

Printed result:

    1.70812059879746

Method: Inverts the first-order J2 node rate with inverse cosine.


=head2 sun_synchronous_inclination_f32

Single-precision twin of L</sun_synchronous_inclination>. It takes the same arguments and gives the same kind of result.

Call form: C<<< sun_synchronous_inclination_f32(...) >>> with the arguments of L</sun_synchronous_inclination>.

The arguments pass as 32-bit floats. The result has about 7 digits. Print it with C<<< %.6g >>>.

Errors: the same classes as L</sun_synchronous_inclination>.


=head2 sun_synchronous_semi_major_axis

Finds the size of an oval path whose plane turns at a chosen rate. Use it when you have already chosen the shape and tilt.

Call form: C<<< sun_synchronous_semi_major_axis($e, $i, $raan_dot, $mu, $j2, $r_eq) >>>.

For single precision, call C<<< sun_synchronous_semi_major_axis_f32 >>> with the same arguments.

Inputs:

C<<< e >>>: number; unit dimensionless; dimensionless eccentricity; limits: finite in C<<< [0, 1) >>>.

C<<< i >>>: number; unit none; inclination in rad; limits: finite in C<<< [0, pi] >>> with mathematical pi as the upper bound.

C<<< raan_dot >>>: number; unit C<<< rad/t >>>; desired node longitude rate; limits: any finite value.

C<<< mu >>>: number; unit C<<< L^3/t^2 >>>; gravity strength; limits: finite and greater than zero.

C<<< j2 >>>: number; unit dimensionless; dimensionless bulge coefficient; limits: any finite value, including zero and either sign.

C<<< r_eq >>>: number; unit C<<< L >>>; equatorial radius of the central body; limits: finite and greater than zero.

Returns: A number. Semi-major axis in C<<< L >>>.

Errors:

C<<< Math::RiceMath::Orbit::Error::InvalidInput >>>: an input breaks a limit in the Inputs table; the desired rate is zero; no positive axis can give that rate. Correct the input and call again.

C<<< Math::RiceMath::Orbit::Error::NoValue >>>: a calculated value is not finite. Use smaller or less extreme inputs.

Example:

    sun_synchronous_semi_major_axis( 0.01, 1.7, 1.99e-7, 398600.4418, 0.00108263, 6378.137 )

Printed result:

    6879.85520549108

Method: Inverts the first-order J2 node rate with a logarithm and exponential.


=head2 sun_synchronous_semi_major_axis_f32

Single-precision twin of L</sun_synchronous_semi_major_axis>. It takes the same arguments and gives the same kind of result.

Call form: C<<< sun_synchronous_semi_major_axis_f32(...) >>> with the arguments of L</sun_synchronous_semi_major_axis>.

The arguments pass as 32-bit floats. The result has about 7 digits. Print it with C<<< %.6g >>>.

Errors: the same classes as L</sun_synchronous_semi_major_axis>.


=head2 nodal_period

Estimates the time between two upward crossings of the reference plane. Use it when the central body's bulge changes the crossing time.

Call form: C<<< nodal_period($a, $e, $i, $mu, $j2, $r_eq) >>>.

For single precision, call C<<< nodal_period_f32 >>> with the same arguments.

Inputs:

C<<< a >>>: number; unit C<<< L >>>; semi-major axis; limits: finite and greater than zero.

C<<< e >>>: number; unit dimensionless; dimensionless eccentricity; limits: finite in C<<< [0, 1) >>>.

C<<< i >>>: number; unit none; inclination in rad; limits: finite in C<<< [0, pi] >>> with mathematical pi as the upper bound.

C<<< mu >>>: number; unit C<<< L^3/t^2 >>>; gravity strength; limits: finite and greater than zero.

C<<< j2 >>>: number; unit dimensionless; dimensionless bulge coefficient; limits: any finite value, including zero and either sign.

C<<< r_eq >>>: number; unit C<<< L >>>; equatorial radius of the central body; limits: finite and greater than zero.

Returns: A number. Node-to-node period in C<<< t >>>.

Errors:

C<<< Math::RiceMath::Orbit::Error::InvalidInput >>>: an input breaks a limit in the Inputs table; the summed rate is not positive. Correct the input and call again.

C<<< Math::RiceMath::Orbit::Error::NoValue >>>: a calculated value is not finite. Use smaller or less extreme inputs.

Example:

    nodal_period( 7000.0, 0.01, 0.9, 398600.4418, 0.00108263, 6378.137 )

Printed result:

    5824.23158387079

Method: Divides a full turn by the sum of mean-anomaly and periapsis rates.


=head2 nodal_period_f32

Single-precision twin of L</nodal_period>. It takes the same arguments and gives the same kind of result.

Call form: C<<< nodal_period_f32(...) >>> with the arguments of L</nodal_period>.

The arguments pass as 32-bit floats. The result has about 7 digits. Print it with C<<< %.6g >>>.

Errors: the same classes as L</nodal_period>.


=head2 apsidal_period

Estimates how long the nearest point of an orbit takes to turn once in the orbit plane. Use it to compare slow changes caused by a planet's bulge.

Call form: C<<< apsidal_period($a, $e, $i, $mu, $j2, $r_eq) >>>.

For single precision, call C<<< apsidal_period_f32 >>> with the same arguments.

Inputs:

C<<< a >>>: number; unit C<<< L >>>; semi-major axis; limits: finite and greater than zero.

C<<< e >>>: number; unit dimensionless; dimensionless eccentricity; limits: finite in C<<< [0, 1) >>>.

C<<< i >>>: number; unit none; inclination in rad; limits: finite in C<<< [0, pi] >>> with mathematical pi as the upper bound.

C<<< mu >>>: number; unit C<<< L^3/t^2 >>>; gravity strength; limits: finite and greater than zero.

C<<< j2 >>>: number; unit dimensionless; dimensionless bulge coefficient; limits: any finite value, including zero and either sign.

C<<< r_eq >>>: number; unit C<<< L >>>; equatorial radius of the central body; limits: finite and greater than zero.

Returns: A number. Periapsis rotation period in C<<< t >>>, using the magnitude of its rate.

Errors:

C<<< Math::RiceMath::Orbit::Error::InvalidInput >>>: an input breaks a limit in the Inputs table; the periapsis argument rate is zero. Correct the input and call again.

C<<< Math::RiceMath::Orbit::Error::NoValue >>>: a calculated value is not finite. Use smaller or less extreme inputs.

Example:

    apsidal_period( 7000.0, 0.01, 0.9, 398600.4418, 0.00108263, 6378.137 )

Printed result:

    9275231.91642238

Method: Divides a full turn by the magnitude of the periapsis argument rate.


=head2 apsidal_period_f32

Single-precision twin of L</apsidal_period>. It takes the same arguments and gives the same kind of result.

Call form: C<<< apsidal_period_f32(...) >>> with the arguments of L</apsidal_period>.

The arguments pass as 32-bit floats. The result has about 7 digits. Print it with C<<< %.6g >>>.

Errors: the same classes as L</apsidal_period>.


=head2 time_of_flight

Tells you how long travel takes between two directions on the same path. Use it to schedule arrival at a chosen location.

Call form: C<<< time_of_flight($p, $e, $nu1, $nu2, $mu) >>>.

For single precision, call C<<< time_of_flight_f32 >>> with the same arguments.

Inputs:

C<<< p >>>: number; unit C<<< L >>>; semi-latus rectum; limits: finite and greater than zero.

C<<< e >>>: number; unit dimensionless; dimensionless eccentricity; limits: finite and at least zero.

C<<< nu1 >>>: number; unit none; starting true anomaly in rad; limits: any finite value.

C<<< nu2 >>>: number; unit none; ending true anomaly in rad; limits: any finite value.

C<<< mu >>>: number; unit C<<< L^3/t^2 >>>; gravity strength; limits: finite and greater than zero.

Returns: A number. Time in C<<< t >>>; in C<<< [0, period) >>> for an ellipse, and signed for an open path.

Errors:

C<<< Math::RiceMath::Orbit::Error::InvalidInput >>>: an input breaks a limit in the Inputs table; an endpoint is at; beyond an open-path asymptote. Correct the input and call again.

C<<< Math::RiceMath::Orbit::Error::NoValue >>>: a calculated value is not finite. Use smaller or less extreme inputs.

Example:

    time_of_flight( 7000.0, 0.1, 0.0, 1.0, 398600.4418 )

Printed result:

    789.61853389862

Method: Converts endpoint angles to mean anomalies and divides their difference by mean motion.


=head2 time_of_flight_f32

Single-precision twin of L</time_of_flight>. It takes the same arguments and gives the same kind of result.

Call form: C<<< time_of_flight_f32(...) >>> with the arguments of L</time_of_flight>.

The arguments pass as 32-bit floats. The result has about 7 digits. Print it with C<<< %.6g >>>.

Errors: the same classes as L</time_of_flight>.


=head2 true_at_time

Tells you the direction to a body after a time step. Use it when you know its path and starting direction.

Call form: C<<< true_at_time($p, $e, $nu0, $dt, $mu) >>>.

For single precision, call C<<< true_at_time_f32 >>> with the same arguments.

Inputs:

C<<< p >>>: number; unit C<<< L >>>; semi-latus rectum; limits: finite and greater than zero.

C<<< e >>>: number; unit dimensionless; dimensionless eccentricity; limits: finite and at least zero.

C<<< nu0 >>>: number; unit none; starting true anomaly in rad; limits: any finite value.

C<<< dt >>>: number; unit C<<< t >>>; time step; limits: finite, with either sign or zero.

C<<< mu >>>: number; unit C<<< L^3/t^2 >>>; gravity strength; limits: finite and greater than zero.

Returns: A number. True anomaly in C<<< (-pi, pi] >>> rad.

Errors:

C<<< Math::RiceMath::Orbit::Error::InvalidInput >>>: an input breaks a limit in the Inputs table; the starting point is beyond an asymptote; a calculation. Correct the input and call again.

C<<< Math::RiceMath::Orbit::Error::NoConvergence >>>: equation search fails. Check that the inputs describe a real orbit, then try nearer values.

Example:

    true_at_time( 7000.0, 0.1, 0.0, 600.0, 398600.4418 )

Printed result:

    0.768939511335266

Method: Advances mean anomaly with time and solves for true anomaly.


=head2 true_at_time_f32

Single-precision twin of L</true_at_time>. It takes the same arguments and gives the same kind of result.

Call form: C<<< true_at_time_f32(...) >>> with the arguments of L</true_at_time>.

The arguments pass as 32-bit floats. The result has about 7 digits. Print it with C<<< %.6g >>>.

Errors: the same classes as L</true_at_time>.


=head2 flight_path_angle

Tells you how steeply a body moves toward or away from the central body. Use it to compare the motion direction with a direction across the radius.

Call form: C<<< flight_path_angle($e, $nu) >>>.

For single precision, call C<<< flight_path_angle_f32 >>> with the same arguments.

Inputs:

C<<< e >>>: number; unit dimensionless; dimensionless eccentricity; limits: finite and at least zero.

C<<< nu >>>: number; unit none; true anomaly in rad; limits: any finite value.

Returns: A number. Flight-path angle in rad; positive for motion away from the centre.

Errors:

C<<< Math::RiceMath::Orbit::Error::InvalidInput >>>: an input breaks a limit in the Inputs table; the conic radius denominator is nonpositive. Correct the input and call again.

C<<< Math::RiceMath::Orbit::Error::NoValue >>>: a calculated value is not finite. Use smaller or less extreme inputs.

Example:

    flight_path_angle( 0.1, 1.0 )

Printed result:

    0.0796647083316253

Method: Uses the two-argument arctangent of radial and sideways velocity factors.


=head2 flight_path_angle_f32

Single-precision twin of L</flight_path_angle>. It takes the same arguments and gives the same kind of result.

Call form: C<<< flight_path_angle_f32(...) >>> with the arguments of L</flight_path_angle>.

The arguments pass as 32-bit floats. The result has about 7 digits. Print it with C<<< %.6g >>>.

Errors: the same classes as L</flight_path_angle>.


=head2 radius_at_true

Tells you the distance from the central body at a chosen direction on a path. Use it to check height or clearance.

Call form: C<<< radius_at_true($p, $e, $nu) >>>.

For single precision, call C<<< radius_at_true_f32 >>> with the same arguments.

Inputs:

C<<< p >>>: number; unit C<<< L >>>; semi-latus rectum; limits: finite and greater than zero.

C<<< e >>>: number; unit dimensionless; dimensionless eccentricity; limits: finite and at least zero.

C<<< nu >>>: number; unit none; true anomaly in rad; limits: any finite value.

Returns: A number. Radius in C<<< L >>>, measured from the centre rather than the surface.

Errors:

C<<< Math::RiceMath::Orbit::Error::InvalidInput >>>: an input breaks a limit in the Inputs table; the conic radius denominator is nonpositive. Correct the input and call again.

C<<< Math::RiceMath::Orbit::Error::NoValue >>>: a calculated value is not finite. Use smaller or less extreme inputs.

Example:

    radius_at_true( 7000.0, 0.1, 1.0 )

Printed result:

    6641.17574322595

Method: Evaluates the conic radius relation.


=head2 radius_at_true_f32

Single-precision twin of L</radius_at_true>. It takes the same arguments and gives the same kind of result.

Call form: C<<< radius_at_true_f32(...) >>> with the arguments of L</radius_at_true>.

The arguments pass as 32-bit floats. The result has about 7 digits. Print it with C<<< %.6g >>>.

Errors: the same classes as L</radius_at_true>.


=head2 speed_at_true

Tells you how fast a body moves at a chosen direction on a path. Use it to estimate speed near or far from the central body.

Call form: C<<< speed_at_true($p, $e, $nu, $mu) >>>.

For single precision, call C<<< speed_at_true_f32 >>> with the same arguments.

Inputs:

C<<< p >>>: number; unit C<<< L >>>; semi-latus rectum; limits: finite and greater than zero.

C<<< e >>>: number; unit dimensionless; dimensionless eccentricity; limits: finite and at least zero.

C<<< nu >>>: number; unit none; true anomaly in rad; limits: any finite value.

C<<< mu >>>: number; unit C<<< L^3/t^2 >>>; gravity strength; limits: finite and greater than zero.

Returns: A number. Speed in C<<< L/t >>>.

Errors:

C<<< Math::RiceMath::Orbit::Error::InvalidInput >>>: an input breaks a limit in the Inputs table; the conic radius denominator is nonpositive. Correct the input and call again.

C<<< Math::RiceMath::Orbit::Error::NoValue >>>: a calculated value is not finite. Use smaller or less extreme inputs.

Example:

    speed_at_true( 7000.0, 0.1, 1.0, 398600.4418 )

Printed result:

    7.97907436256075

Method: Combines radial and sideways velocity factors with a scaled hypotenuse.


=head2 speed_at_true_f32

Single-precision twin of L</speed_at_true>. It takes the same arguments and gives the same kind of result.

Call form: C<<< speed_at_true_f32(...) >>> with the arguments of L</speed_at_true>.

The arguments pass as 32-bit floats. The result has about 7 digits. Print it with C<<< %.6g >>>.

Errors: the same classes as L</speed_at_true>.


=head2 true_at_radius

Finds a direction on a path that reaches a chosen distance. Use it to locate an outward crossing of that distance.

Call form: C<<< true_at_radius($p, $e, $r) >>>.

For single precision, call C<<< true_at_radius_f32 >>> with the same arguments.

Inputs:

C<<< p >>>: number; unit C<<< L >>>; semi-latus rectum; limits: finite and greater than zero.

C<<< e >>>: number; unit dimensionless; dimensionless eccentricity; limits: finite and at least zero.

C<<< r >>>: number; unit C<<< L >>>; required radius; limits: finite and greater than zero.

Returns: A number. Nonnegative true anomaly in C<<< [0, pi] >>> rad; the negative angle gives the other crossing.

Errors:

C<<< Math::RiceMath::Orbit::Error::InvalidInput >>>: an input breaks a limit in the Inputs table; the path is a circle; the radius is unreachable. Correct the input and call again.

C<<< Math::RiceMath::Orbit::Error::NoValue >>>: a calculated value is not finite. Use smaller or less extreme inputs.

Example:

    true_at_radius( 7000.0, 0.1, 7500.0 )

Printed result:

    2.30052398302186

Method: Inverts the conic radius relation with inverse cosine.


=head2 true_at_radius_f32

Single-precision twin of L</true_at_radius>. It takes the same arguments and gives the same kind of result.

Call form: C<<< true_at_radius_f32(...) >>> with the arguments of L</true_at_radius>.

The arguments pass as 32-bit floats. The result has about 7 digits. Print it with C<<< %.6g >>>.

Errors: the same classes as L</true_at_radius>.


=head2 classical_to_state

Gives position and velocity from six path coordinates. Use it when your orbit data describes the size, shape, tilt, and current angle.

Call form: C<<< classical_to_state($elements, $mu) >>>.

For single precision, call C<<< classical_to_state_f32 >>> with the same arguments.

Inputs:

C<<< elements >>>: Classical hash; unit see Shared types; classical input; limits: every key present; see Shared types.

C<<< mu >>>: number; unit C<<< L^3/t^2 >>>; gravity strength; limits: finite and greater than zero.

Returns: Hash reference (state hash). A state hash with position in C<<< L >>> and velocity in C<<< L/t >>>.

Errors:

C<<< Math::RiceMath::Orbit::Error::InvalidInput >>>: an input breaks a limit in the Inputs table; the angle has no point on the conic. Correct the input and call again.

C<<< Math::RiceMath::Orbit::Error::NoValue >>>: a calculated value is not finite. Use smaller or less extreme inputs.

Example:

    classical_to_state( { p => 7000.0, e => 0.1, i => 0.5, raan => 1.0, argp => 2.0, nu => 0.3 }, 398600.4418 )

Printed result:

    r=[-5818.76144880401 -1323.08041215003 2284.33956674775] v=[0.533606787263951 -7.84531023708158 -2.56098622488421]

Method: Builds radial and sideways vectors in the orbit plane and rotates them into the reference frame.


=head2 classical_to_state_f32

Single-precision twin of L</classical_to_state>. It takes the same arguments and gives the same kind of result.

Call form: C<<< classical_to_state_f32(...) >>> with the arguments of L</classical_to_state>.

The arguments pass as 32-bit floats. The result has about 7 digits. Print it with C<<< %.6g >>>.

Errors: the same classes as L</classical_to_state>.


=head2 state_to_classical

Finds the size, shape, and orientation of a path from position and velocity. Use it to interpret a measured state.

Call form: C<<< state_to_classical($state, $mu) >>>.

For single precision, call C<<< state_to_classical_f32 >>> with the same arguments.

Inputs:

C<<< state >>>: State hash; unit see Shared types; state input; limits: every key present; see Shared types.

C<<< mu >>>: number; unit C<<< L^3/t^2 >>>; gravity strength; limits: finite and greater than zero.

Returns: Hash reference (classical hash). Classical elements with the units and principal angle ranges above.

Errors:

C<<< Math::RiceMath::Orbit::Error::InvalidInput >>>: an input breaks a limit in the Inputs table; motion is purely radial and has no orbit plane. Correct the input and call again.

C<<< Math::RiceMath::Orbit::Error::NoValue >>>: a calculated value is not finite. Use smaller or less extreme inputs.

Example:

    state_to_classical( { r => [7000.0, 0.0, 0.0], v => [0.0, 7.5, 1.0] }, 398600.4418 )

Printed result:

    argp=0 e=0.00539276421845658 i=0.132551532296674 nu=0 p=7037.7493495292 raan=0

Method: Uses angular momentum and the eccentricity vector.


=head2 state_to_classical_f32

Single-precision twin of L</state_to_classical>. It takes the same arguments and gives the same kind of result.

Call form: C<<< state_to_classical_f32(...) >>> with the arguments of L</state_to_classical>.

The arguments pass as 32-bit floats. The result has about 7 digits. Print it with C<<< %.6g >>>.

Errors: the same classes as L</state_to_classical>.


=head2 classical_to_delaunay

Changes an oval path description into size and angle coordinates used in orbit theory. Use it when a calculation needs Delaunay coordinates.

Call form: C<<< classical_to_delaunay($elements, $mu) >>>.

For single precision, call C<<< classical_to_delaunay_f32 >>> with the same arguments.

Inputs:

C<<< elements >>>: Classical hash; unit see Shared types; elliptic classical input; limits: every key present; see Shared types.

C<<< mu >>>: number; unit C<<< L^3/t^2 >>>; gravity strength; limits: finite and greater than zero.

Returns: Hash reference (Delaunay hash). Delaunay actions C<<< big_l >>>, C<<< big_g >>>, C<<< big_h >>> in C<<< L^2/t >>>, and angles C<<< l >>> (mean anomaly), C<<< g >>> (periapsis argument), C<<< h >>> (node longitude) in rad; supplied angle turns are retained.

Errors:

C<<< Math::RiceMath::Orbit::Error::InvalidInput >>>: an input breaks a limit in the Inputs table. Correct the input and call again.

C<<< Math::RiceMath::Orbit::Error::NoValue >>>: a calculated value is not finite. Use smaller or less extreme inputs.

Example:

    classical_to_delaunay( { p => 7000.0, e => 0.1, i => 0.5, raan => 1.0, argp => 2.0, nu => 0.3 }, 398600.4418 )

Printed result:

    big_g=52822.3730307528 big_h=46355.993449457 big_l=53088.4823876349 g=2 h=1 l=0.244889699818456

Method: Forms the actions from orbit size and angular momentum and converts true to mean anomaly.


=head2 classical_to_delaunay_f32

Single-precision twin of L</classical_to_delaunay>. It takes the same arguments and gives the same kind of result.

Call form: C<<< classical_to_delaunay_f32(...) >>> with the arguments of L</classical_to_delaunay>.

The arguments pass as 32-bit floats. The result has about 7 digits. Print it with C<<< %.6g >>>.

Errors: the same classes as L</classical_to_delaunay>.


=head2 delaunay_to_classical

Recovers an oval path description from its Delaunay coordinates. Use it to get size, shape, and orientation for other orbit calculations.

Call form: C<<< delaunay_to_classical($d, $mu) >>>.

For single precision, call C<<< delaunay_to_classical_f32 >>> with the same arguments.

Inputs:

C<<< d >>>: Delaunay hash; unit C<<< L^3/t^2 >>>; gravity strength; limits: finite and greater than zero.

C<<< mu >>>: number; unit C<<< L^3/t^2 >>>; gravity strength; limits: finite and greater than zero.

Returns: Hash reference (classical hash). Elliptic classical elements; C<<< p >>> in C<<< L >>>, C<<< e >>> dimensionless, angles in rad, with supplied angle turns retained.

Errors:

C<<< Math::RiceMath::Orbit::Error::InvalidInput >>>: an input breaks a limit in the Inputs table; the ellipse is not representable. Correct the input and call again.

C<<< Math::RiceMath::Orbit::Error::NoValue >>>: a calculated value is not finite. Use smaller or less extreme inputs.

C<<< Math::RiceMath::Orbit::Error::NoConvergence >>>: the equation search fails. Check that the inputs describe a real orbit, then try nearer values.

Example:

    delaunay_to_classical( { big_l => 53000.0, big_g => 52000.0, big_h => 45000.0, l => 0.5, g => 1.0, h => 2.0 }, 398600.4418 )

Printed result:

    argp=1 e=0.193338693697351 i=0.524878933501675 nu=0.732433704331145 p=6783.7355819007 raan=2

Method: Recovers eccentricity and inclination from action ratios, then solves Kepler's equation.


=head2 delaunay_to_classical_f32

Single-precision twin of L</delaunay_to_classical>. It takes the same arguments and gives the same kind of result.

Call form: C<<< delaunay_to_classical_f32(...) >>> with the arguments of L</delaunay_to_classical>.

The arguments pass as 32-bit floats. The result has about 7 digits. Print it with C<<< %.6g >>>.

Errors: the same classes as L</delaunay_to_classical>.


=head2 equinoctial_to_state

Gives position and velocity from path coordinates that also work for circular or untilted orbits. Use it when your data uses modified equinoctial elements.

Call form: C<<< equinoctial_to_state($elements, $mu) >>>.

For single precision, call C<<< equinoctial_to_state_f32 >>> with the same arguments.

Inputs:

C<<< elements >>>: Equinoctial hash; unit see Shared types; equinoctial input; limits: every key present; see Shared types.

C<<< mu >>>: number; unit C<<< L^3/t^2 >>>; gravity strength; limits: finite and greater than zero.

Returns: Hash reference (state hash). A state hash with position in C<<< L >>> and velocity in C<<< L/t >>>.

Errors:

C<<< Math::RiceMath::Orbit::Error::InvalidInput >>>: an input breaks a limit in the Inputs table; the longitude gives a nonpositive radius denominator. Correct the input and call again.

C<<< Math::RiceMath::Orbit::Error::NoValue >>>: a calculated value is not finite. Use smaller or less extreme inputs.

Example:

    equinoctial_to_state( { p => 7000.0, f => 0.05, g => 0.02, h => 0.1, k => 0.05, l => 1.0 }, 398600.4418 )

Printed result:

    r=[3661.09575518189 5567.20794023902 756.791911422396] v=[-6.42460911344453 4.30225896575977 1.52193691594573]

Method: Builds the equinoctial frame and evaluates the position and velocity in it.


=head2 equinoctial_to_state_f32

Single-precision twin of L</equinoctial_to_state>. It takes the same arguments and gives the same kind of result.

Call form: C<<< equinoctial_to_state_f32(...) >>> with the arguments of L</equinoctial_to_state>.

The arguments pass as 32-bit floats. The result has about 7 digits. Print it with C<<< %.6g >>>.

Errors: the same classes as L</equinoctial_to_state>.


=head2 state_to_equinoctial

Describes a measured path with coordinates that stay useful near a circle or an untilted plane. Use it to avoid poorly defined classical orientation angles.

Call form: C<<< state_to_equinoctial($state, $mu) >>>.

For single precision, call C<<< state_to_equinoctial_f32 >>> with the same arguments.

Inputs:

C<<< state >>>: State hash; unit see Shared types; state input; limits: every key present; see Shared types.

C<<< mu >>>: number; unit C<<< L^3/t^2 >>>; gravity strength; limits: finite and greater than zero.

Returns: Hash reference (equinoctial hash). Modified equinoctial elements, with C<<< p >>> in C<<< L >>>, C<<< f >>>, C<<< g >>>, C<<< h >>>, C<<< k >>> dimensionless, and C<<< l >>> in C<<< [0, 2 pi) >>> rad.

Errors:

C<<< Math::RiceMath::Orbit::Error::InvalidInput >>>: an input breaks a limit in the Inputs table; motion is radial; inclination is pi. Correct the input and call again.

C<<< Math::RiceMath::Orbit::Error::NoValue >>>: a calculated value is not finite. Use smaller or less extreme inputs.

Example:

    state_to_equinoctial( { r => [7000.0, 0.0, 0.0], v => [0.0, 7.5, 1.0] }, 398600.4418 )

Printed result:

    f=0.00539276421845658 g=0 h=0.066372975210778 k=0 l=0 p=7037.7493495292

Method: Builds an equinoctial frame from angular momentum and projects the state into it.


=head2 state_to_equinoctial_f32

Single-precision twin of L</state_to_equinoctial>. It takes the same arguments and gives the same kind of result.

Call form: C<<< state_to_equinoctial_f32(...) >>> with the arguments of L</state_to_equinoctial>.

The arguments pass as 32-bit floats. The result has about 7 digits. Print it with C<<< %.6g >>>.

Errors: the same classes as L</state_to_equinoctial>.


=head2 classical_to_equinoctial

Changes a description by size and angles into coordinates suited to nearly circular or untilted paths. Use it before calculations that need those coordinates.

Call form: C<<< classical_to_equinoctial($elements) >>>.

For single precision, call C<<< classical_to_equinoctial_f32 >>> with the same arguments.

Inputs:

C<<< elements >>>: Classical hash; unit see Shared types; classical input; limits: every key present; see Shared types.

Returns: Hash reference (equinoctial hash). Modified equinoctial elements; C<<< p >>> in C<<< L >>>, C<<< f >>>, C<<< g >>>, C<<< h >>>, C<<< k >>> dimensionless, and C<<< l >>> in rad with turns retained.

Errors:

C<<< Math::RiceMath::Orbit::Error::InvalidInput >>>: an input breaks a limit in the Inputs table. Correct the input and call again.

C<<< Math::RiceMath::Orbit::Error::NoValue >>>: a calculated value is not finite. Use smaller or less extreme inputs.

Example:

    classical_to_equinoctial( { p => 7000.0, e => 0.1, i => 0.5, raan => 1.0, argp => 2.0, nu => 0.3 } )

Printed result:

    f=-0.0989992496600445 g=0.0141120008059867 h=0.137961828820527 k=0.214862817912606 l=3.3 p=7000

Method: Combines node and periapsis angles and uses the tangent of half the inclination.


=head2 classical_to_equinoctial_f32

Single-precision twin of L</classical_to_equinoctial>. It takes the same arguments and gives the same kind of result.

Call form: C<<< classical_to_equinoctial_f32(...) >>> with the arguments of L</classical_to_equinoctial>.

The arguments pass as 32-bit floats. The result has about 7 digits. Print it with C<<< %.6g >>>.

Errors: the same classes as L</classical_to_equinoctial>.


=head2 equinoctial_to_classical

Changes modified equinoctial coordinates into familiar size, shape, and orientation angles. Use it to display or exchange orbit data.

Call form: C<<< equinoctial_to_classical($elements) >>>.

For single precision, call C<<< equinoctial_to_classical_f32 >>> with the same arguments.

Inputs:

C<<< elements >>>: Equinoctial hash; unit see Shared types; equinoctial input; limits: every key present; see Shared types.

Returns: Hash reference (classical hash). Classical elements; C<<< raan >>> and C<<< argp >>> in C<<< [0, 2 pi) >>>, C<<< nu >>> in C<<< (-pi, pi] >>>, C<<< i >>> in C<<< [0, pi] >>> rad; zero tilt or eccentricity uses zero node or periapsis longitude.

Errors:

C<<< Math::RiceMath::Orbit::Error::InvalidInput >>>: an input breaks a limit in the Inputs table. Correct the input and call again.

C<<< Math::RiceMath::Orbit::Error::NoValue >>>: a calculated value is not finite. Use smaller or less extreme inputs.

Example:

    equinoctial_to_classical( { p => 7000.0, f => 0.05, g => 0.02, h => 0.1, k => 0.05, l => 1.0 } )

Printed result:

    argp=6.20004407529114 e=0.053851648071345 i=0.222682028681928 nu=0.619493622887635 p=7000 raan=0.463647609000806

Method: Recovers lengths and directions of the shape and tilt coordinate pairs.


=head2 equinoctial_to_classical_f32

Single-precision twin of L</equinoctial_to_classical>. It takes the same arguments and gives the same kind of result.

Call form: C<<< equinoctial_to_classical_f32(...) >>> with the arguments of L</equinoctial_to_classical>.

The arguments pass as 32-bit floats. The result has about 7 digits. Print it with C<<< %.6g >>>.

Errors: the same classes as L</equinoctial_to_classical>.


=head2 mean_longitude_from_true

Turns a current path direction into a mean longitude. Use it to connect an equinoctial position to time.

Call form: C<<< mean_longitude_from_true($f, $g, $true_longitude) >>>.

For single precision, call C<<< mean_longitude_from_true_f32 >>> with the same arguments.

Inputs:

C<<< f >>>: number; unit dimensionless; dimensionless equinoctial shape coordinates; limits: both finite, with C<<< hypot(f, g) < 1 >>>.

C<<< g >>>: number; unit dimensionless; dimensionless equinoctial shape coordinates; limits: both finite, with C<<< hypot(f, g) < 1 >>>.

C<<< true_longitude >>>: number; unit none; true longitude in rad; limits: any finite value.

Returns: A number. Mean longitude in C<<< [0, 2 pi) >>> rad.

Errors:

C<<< Math::RiceMath::Orbit::Error::InvalidInput >>>: a shape coordinate; the shape is not elliptic. Correct the input and call again.

C<<< Math::RiceMath::Orbit::Error::NoValue >>>: longitude is not finite. Use smaller or less extreme inputs.

Example:

    mean_longitude_from_true( 0.05, 0.02, 1.0 )

Printed result:

    0.939473189708296

Method: Converts true to eccentric longitude and evaluates the longitude form of Kepler's equation.


=head2 mean_longitude_from_true_f32

Single-precision twin of L</mean_longitude_from_true>. It takes the same arguments and gives the same kind of result.

Call form: C<<< mean_longitude_from_true_f32(...) >>> with the arguments of L</mean_longitude_from_true>.

The arguments pass as 32-bit floats. The result has about 7 digits. Print it with C<<< %.6g >>>.

Errors: the same classes as L</mean_longitude_from_true>.


=head2 eccentric_longitude_from_mean

Finds the helper-circle longitude from a mean longitude. Use it as an intermediate step in an equinoctial position calculation.

Call form: C<<< eccentric_longitude_from_mean($f, $g, $mean_longitude) >>>.

For single precision, call C<<< eccentric_longitude_from_mean_f32 >>> with the same arguments.

Inputs:

C<<< f >>>: number; unit dimensionless; dimensionless equinoctial shape coordinates; limits: both finite, with C<<< hypot(f, g) < 1 >>>.

C<<< g >>>: number; unit dimensionless; dimensionless equinoctial shape coordinates; limits: both finite, with C<<< hypot(f, g) < 1 >>>.

C<<< mean_longitude >>>: number; unit none; mean longitude in rad; limits: any finite value.

Returns: A number. Eccentric longitude in C<<< [0, 2 pi) >>> rad.

Errors:

C<<< Math::RiceMath::Orbit::Error::InvalidInput >>>: a shape coordinate; the shape is not elliptic. Correct the input and call again.

C<<< Math::RiceMath::Orbit::Error::NoValue >>>: longitude is not finite. Use smaller or less extreme inputs.

C<<< Math::RiceMath::Orbit::Error::NoConvergence >>>: the equation search reaches its 100-step limit. Check that the inputs describe a real orbit, then try nearer values.

Example:

    eccentric_longitude_from_mean( 0.05, 0.02, 1.0 )

Printed result:

    1.03268354409869

Method: Solves the longitude form of Kepler's equation with bounded Newton steps.


=head2 eccentric_longitude_from_mean_f32

Single-precision twin of L</eccentric_longitude_from_mean>. It takes the same arguments and gives the same kind of result.

Call form: C<<< eccentric_longitude_from_mean_f32(...) >>> with the arguments of L</eccentric_longitude_from_mean>.

The arguments pass as 32-bit floats. The result has about 7 digits. Print it with C<<< %.6g >>>.

Errors: the same classes as L</eccentric_longitude_from_mean>.


=head2 true_longitude_from_mean

Finds the current path direction from a mean longitude. Use it to recover position in an equinoctial orbit calculation.

Call form: C<<< true_longitude_from_mean($f, $g, $mean_longitude) >>>.

For single precision, call C<<< true_longitude_from_mean_f32 >>> with the same arguments.

Inputs:

C<<< f >>>: number; unit dimensionless; dimensionless equinoctial shape coordinates; limits: both finite, with C<<< hypot(f, g) < 1 >>>.

C<<< g >>>: number; unit dimensionless; dimensionless equinoctial shape coordinates; limits: both finite, with C<<< hypot(f, g) < 1 >>>.

C<<< mean_longitude >>>: number; unit none; mean longitude in rad; limits: any finite value.

Returns: A number. True longitude in C<<< [0, 2 pi) >>> rad.

Errors:

C<<< Math::RiceMath::Orbit::Error::InvalidInput >>>: a shape coordinate; the shape is not elliptic. Correct the input and call again.

C<<< Math::RiceMath::Orbit::Error::NoValue >>>: longitude is not finite. Use smaller or less extreme inputs.

C<<< Math::RiceMath::Orbit::Error::NoConvergence >>>: the equation search reaches its 100-step limit. Check that the inputs describe a real orbit, then try nearer values.

Example:

    true_longitude_from_mean( 0.05, 0.02, 1.0 )

Printed result:

    1.06610346902204

Method: Solves for eccentric longitude and applies a half-angle correction.


=head2 true_longitude_from_mean_f32

Single-precision twin of L</true_longitude_from_mean>. It takes the same arguments and gives the same kind of result.

Call form: C<<< true_longitude_from_mean_f32(...) >>> with the arguments of L</true_longitude_from_mean>.

The arguments pass as 32-bit floats. The result has about 7 digits. Print it with C<<< %.6g >>>.

Errors: the same classes as L</true_longitude_from_mean>.


=head2 lambert

Finds the departure and arrival velocities needed to reach a chosen place at a chosen time. Use it to plan travel with less than one full revolution.

Call form: C<<< lambert($r1, $r2, $tof, $mu, $direction) >>>.

For single precision, call C<<< lambert_f32 >>> with the same arguments.

Inputs:

C<<< r1 >>>: vector; unit C<<< L >>>; starting position vector; limits: three finite parts and a nonzero vector.

C<<< r2 >>>: vector; unit C<<< L >>>; ending position vector; limits: three finite parts and a nonzero vector.

C<<< tof >>>: number; unit C<<< t >>>; travel time; limits: finite and greater than zero.

C<<< mu >>>: number; unit C<<< L^3/t^2 >>>; gravity strength; limits: finite and greater than zero.

C<<< direction >>>: integer, 0 or 1; unit none; Direction of travel, C<<< 0 >>> for prograde and C<<< 1 >>> for retrograde; limits: C<<< 0 >>> or C<<< 1 >>>.

Returns: Hash reference. C<<< v1 >>> and C<<< v2 >>>, each a velocity vector in C<<< L/t >>>.

Errors:

C<<< Math::RiceMath::Orbit::Error::InvalidInput >>>: an input breaks a limit in the Inputs table; the positions are collinear and do not fix a plane. Correct the input and call again.

C<<< Math::RiceMath::Orbit::Error::NoValue >>>: a calculation is not finite. Use smaller or less extreme inputs.

C<<< Math::RiceMath::Orbit::Error::NoConvergence >>>: the equation search cannot finish. Check that the inputs describe a real orbit, then try nearer values.

Example:

    lambert( [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 1.0, 1.0, 0 )

Printed result:

    v1=[-0.509776860526508 1.2868613523315 0] v2=[-1.2868613523315 0.509776860526508 0]

Method: Solves the universal-variable time equation in an interval below the first full revolution.


=head2 lambert_f32

Single-precision twin of L</lambert>. It takes the same arguments and gives the same kind of result.

Call form: C<<< lambert_f32(...) >>> with the arguments of L</lambert>.

The arguments pass as 32-bit floats. The result has about 7 digits. Print it with C<<< %.6g >>>.

Errors: the same classes as L</lambert>.


=head2 lambert_multi

Finds departure and arrival velocities for travel that can include full trips around the central body. Use it to compare longer travel options.

Call form: C<<< lambert_multi($r1, $r2, $tof, $mu, $direction, $revs, $right_branch) >>>.

For single precision, call C<<< lambert_multi_f32 >>> with the same arguments.

Inputs:

C<<< r1 >>>: vector; unit C<<< L >>>; starting position vector; limits: three finite parts and a nonzero vector.

C<<< r2 >>>: vector; unit C<<< L >>>; ending position vector; limits: three finite parts and a nonzero vector.

C<<< tof >>>: number; unit C<<< t >>>; travel time; limits: finite and greater than zero.

C<<< mu >>>: number; unit C<<< L^3/t^2 >>>; gravity strength; limits: finite and greater than zero.

C<<< direction >>>: integer, 0 or 1; unit none; Direction of travel, C<<< 0 >>> for prograde and C<<< 1 >>> for retrograde; limits: C<<< 0 >>> or C<<< 1 >>>.

C<<< revs >>>: unsigned integer; unit dimensionless; number of full revolutions; limits: integer from 0 to 4294967295.

C<<< right_branch >>>: integer, 0 or 1; unit none; Selects the solution; limits: C<<< 1 >>> selects the higher universal-variable solution, C<<< 0 >>> the lower; ignored when C<<< revs >>> is C<<< 0 >>>.

Returns: Hash reference. C<<< v1 >>> and C<<< v2 >>>, each a velocity vector in C<<< L/t >>>.

Errors:

C<<< Math::RiceMath::Orbit::Error::InvalidInput >>>: an input breaks a limit in the Inputs table; the positions are collinear and do not fix a plane. Correct the input and call again.

C<<< Math::RiceMath::Orbit::Error::NoValue >>>: a calculation is not finite. Use smaller or less extreme inputs.

C<<< Math::RiceMath::Orbit::Error::NoConvergence >>>: the equation search cannot finish. Check that the inputs describe a real orbit, then try nearer values.

Example:

    lambert_multi( [7000.0, 0.0, 0.0], [0.0, 8000.0, 0.0], 12000.0, 398600.4418, 0, 1, 0 )

Printed result:

    v1=[-0.991714566251527 8.65364434582728 0] v2=[-7.57193880259887 2.07342010947994 0]

Method: Finds the minimum travel time in the revolution interval, then bisects the selected side; zero revolutions uses C<<< lambert >>>.


=head2 lambert_multi_f32

Single-precision twin of L</lambert_multi>. It takes the same arguments and gives the same kind of result.

Call form: C<<< lambert_multi_f32(...) >>> with the arguments of L</lambert_multi>.

The arguments pass as 32-bit floats. The result has about 7 digits. Print it with C<<< %.6g >>>.

Errors: the same classes as L</lambert_multi>.


=head2 tle_checksum

Finds the check digit of one two-line element line. Call form: C<<< tle_checksum($line) >>>.

Input: C<<< line >>>: string; unit none; one TLE line in ASCII. Returns: integer, 0 to 9.
Errors: none from the library (it never fails); a reference or undef input raises C<<< Math::RiceMath::Orbit::Error::InvalidInput >>>.
Example: C<<< tle_checksum('1 05745U 98067A   77356.54280437  .58790894 -53430-6 -15512-6 0 55604') >>> returns C<<< 8 >>>.

=head2 parse_tle

Reads the two lines of a two-line element set. Call form: C<<< parse_tle($line1, $line2) >>>.

Inputs: C<<< line1 >>> and C<<< line2 >>>: strings of 69 ASCII characters each.
Returns: hash reference with C<<< satnum classification designator epoch_year epoch_day ndot nddot bstar
ephemeris_type element_number inclination raan eccentricity arg_perigee mean_anomaly mean_motion
rev_number >>>. Angles are in degrees and C<<< mean_motion >>> is in revolutions per day.
Errors: C<<< Math::RiceMath::Orbit::Error::InvalidInput >>>: a field is bad; its C<<< field >>> names it.
Example: for the first reference pair, C<<< satnum >>> is C<<< 5745 >>>, C<<< inclination >>> is C<<< 105.5573 >>> and C<<< rev_number >>> is C<<< 19816 >>>.

=head2 sgp4_init

Starts the SGP4 model of a parsed element set. Call form: C<<< sgp4_init($tle, $gravity) >>>.

Inputs: C<<< tle >>>: the hash reference from C<<< parse_tle >>>; C<<< gravity >>>: C<<< 'wgs72' >>> (default) or C<<< 'wgs84' >>>.
Returns: an opaque C<<< Math::RiceMath::Orbit::Sgp4 >>> object. C<<< sgp4_propagate >>> is not in Perl yet.
Errors: C<<< Math::RiceMath::Orbit::Error::InvalidInput >>>: bad eccentricity, a deep-space orbit (period 225 minutes or more), or another gravity text.

=head2 lambert_izzo

Finds the departure and arrival velocities needed to reach a chosen place at a chosen time, by the Izzo method. Use it to plan travel with less than one full revolution.

Call form: C<<< lambert_izzo($r1, $r2, $tof, $mu, $direction) >>>.

For single precision, call C<<< lambert_izzo_f32 >>> with the same arguments.

Inputs:

C<<< r1 >>>: vector; unit C<<< L >>>; starting position vector; limits: three finite parts and a nonzero vector.

C<<< r2 >>>: vector; unit C<<< L >>>; ending position vector; limits: three finite parts and a nonzero vector.

C<<< tof >>>: number; unit C<<< t >>>; travel time; limits: finite and greater than zero.

C<<< mu >>>: number; unit C<<< L^3/t^2 >>>; gravity strength; limits: finite and greater than zero.

C<<< direction >>>: integer, 0 or 1; unit none; Direction of travel, C<<< 0 >>> for prograde and C<<< 1 >>> for retrograde; limits: C<<< 0 >>> or C<<< 1 >>>.

Returns: Hash reference. C<<< v1 >>> and C<<< v2 >>>, each a velocity vector in C<<< L/t >>>.

Errors:

C<<< Math::RiceMath::Orbit::Error::InvalidInput >>>: an input breaks a limit in the Inputs table. Correct the input and call again.

C<<< Math::RiceMath::Orbit::Error::NoValue >>>: the positions are collinear, the time is below the minimum, or a result is not finite. Change the inputs and call again.

Example:

    lambert_izzo( [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 1.0, 1.0, 0 )

Printed result:

    v1=[-0.509776860526512 1.2868613523315 0] v2=[-1.2868613523315 0.509776860526512 0]

Method: Izzo method: a bracketed bisection on the time equation.


=head2 lambert_izzo_f32

Single-precision twin of L</lambert_izzo>. It takes the same arguments and gives the same kind of result.

Call form: C<<< lambert_izzo_f32(...) >>> with the arguments of L</lambert_izzo>.

The arguments pass as 32-bit floats. The result has about 7 digits. Print it with C<<< %.6g >>>.

Errors: the same classes as L</lambert_izzo>.


=head2 lambert_izzo_multi

Finds departure and arrival velocities by the Izzo method for travel that can include full trips around the central body. Use it to compare longer travel options.

Call form: C<<< lambert_izzo_multi($r1, $r2, $tof, $mu, $direction, $revs, $right_branch) >>>.

For single precision, call C<<< lambert_izzo_multi_f32 >>> with the same arguments.

Inputs:

C<<< r1 >>>: vector; unit C<<< L >>>; starting position vector; limits: three finite parts and a nonzero vector.

C<<< r2 >>>: vector; unit C<<< L >>>; ending position vector; limits: three finite parts and a nonzero vector.

C<<< tof >>>: number; unit C<<< t >>>; travel time; limits: finite and greater than zero.

C<<< mu >>>: number; unit C<<< L^3/t^2 >>>; gravity strength; limits: finite and greater than zero.

C<<< direction >>>: integer, 0 or 1; unit none; Direction of travel, C<<< 0 >>> for prograde and C<<< 1 >>> for retrograde; limits: C<<< 0 >>> or C<<< 1 >>>.

C<<< revs >>>: unsigned integer; unit dimensionless; number of full revolutions; limits: integer from 0 to 65535.

C<<< right_branch >>>: integer, 0 or 1; unit none; Selects the solution; limits: C<<< 1 >>> selects the larger Izzo x, which is the lower universal-variable solution (the opposite of C<<< lambert_multi >>>); ignored when C<<< revs >>> is C<<< 0 >>>.

Returns: Hash reference. C<<< v1 >>> and C<<< v2 >>>, each a velocity vector in C<<< L/t >>>.

Errors:

C<<< Math::RiceMath::Orbit::Error::InvalidInput >>>: an input breaks a limit in the Inputs table. Correct the input and call again.

C<<< Math::RiceMath::Orbit::Error::NoValue >>>: the positions are collinear, the time is below the minimum, or a result is not finite. Change the inputs and call again.

Example:

    lambert_izzo_multi( [7000.0, 0.0, 0.0], [0.0, 8000.0, 0.0], 12000.0, 398600.4418, 0, 1, 0 )

Printed result:

    v1=[5.79053594876524 5.41042817528596 0] v2=[-4.73412465337522 -5.11423242685449 0]

Method: Izzo method: finds the time minimum, then bisects the selected side; zero revolutions uses the C<<< lambert_izzo >>> path.


=head2 lambert_izzo_multi_f32

Single-precision twin of L</lambert_izzo_multi>. It takes the same arguments and gives the same kind of result.

Call form: C<<< lambert_izzo_multi_f32(...) >>> with the arguments of L</lambert_izzo_multi>.

The arguments pass as 32-bit floats. The result has about 7 digits. Print it with C<<< %.6g >>>.

Errors: the same classes as L</lambert_izzo_multi>.


=head2 lambert_min_energy

Finds the oval transfer path with the least orbital energy between two positions. Use its size and travel time as a reference when you compare transfers.

Call form: C<<< lambert_min_energy($r1, $r2, $mu, $direction) >>>.

For single precision, call C<<< lambert_min_energy_f32 >>> with the same arguments.

Inputs:

C<<< r1 >>>: vector; unit C<<< L >>>; starting position vector; limits: three finite parts and a nonzero vector.

C<<< r2 >>>: vector; unit C<<< L >>>; ending position vector; limits: three finite parts and a nonzero vector.

C<<< mu >>>: number; unit C<<< L^3/t^2 >>>; gravity strength; limits: finite and greater than zero.

C<<< direction >>>: integer, 0 or 1; unit none; Direction of travel, C<<< 0 >>> for prograde and C<<< 1 >>> for retrograde; limits: C<<< 0 >>> or C<<< 1 >>>.

Returns: Hash reference. A pair C<<< (axis, time) >>>: semi-major axis in C<<< L >>> and transfer time in C<<< t >>>.

Errors:

C<<< Math::RiceMath::Orbit::Error::InvalidInput >>>: an input breaks a limit in the Inputs table; the positions are collinear and do not fix a plane. Correct the input and call again.

C<<< Math::RiceMath::Orbit::Error::NoValue >>>: a calculation is not finite. Use smaller or less extreme inputs.

Example:

    lambert_min_energy( [7000.0, 0.0, 0.0], [0.0, 8000.0, 0.0], 398600.4418, 0 )

Printed result:

    axis=6407.53645318366 time=2471.65836511291

Method: Uses endpoint distances and chord length in the minimum-energy ellipse relation.


=head2 lambert_min_energy_f32

Single-precision twin of L</lambert_min_energy>. It takes the same arguments and gives the same kind of result.

Call form: C<<< lambert_min_energy_f32(...) >>> with the arguments of L</lambert_min_energy>.

The arguments pass as 32-bit floats. The result has about 7 digits. Print it with C<<< %.6g >>>.

Errors: the same classes as L</lambert_min_energy>.


=head2 lambert_parabolic_time

Finds the travel time at the boundary between a bound transfer and an escape transfer. Use it to compare a proposed transfer time with that boundary.

Call form: C<<< lambert_parabolic_time($r1, $r2, $mu, $direction) >>>.

For single precision, call C<<< lambert_parabolic_time_f32 >>> with the same arguments.

Inputs:

C<<< r1 >>>: vector; unit C<<< L >>>; starting position vector; limits: three finite parts and a nonzero vector.

C<<< r2 >>>: vector; unit C<<< L >>>; ending position vector; limits: three finite parts and a nonzero vector.

C<<< mu >>>: number; unit C<<< L^3/t^2 >>>; gravity strength; limits: finite and greater than zero.

C<<< direction >>>: integer, 0 or 1; unit none; Direction of travel, C<<< 0 >>> for prograde and C<<< 1 >>> for retrograde; limits: C<<< 0 >>> or C<<< 1 >>>.

Returns: A number. Parabolic transfer time in C<<< t >>>.

Errors:

C<<< Math::RiceMath::Orbit::Error::InvalidInput >>>: an input breaks a limit in the Inputs table; the positions are collinear and do not fix a plane. Correct the input and call again.

C<<< Math::RiceMath::Orbit::Error::NoValue >>>: a calculation is not finite. Use smaller or less extreme inputs.

Example:

    lambert_parabolic_time( [7000.0, 0.0, 0.0], [0.0, 8000.0, 0.0], 398600.4418, 0 )

Printed result:

    1006.93747814713

Method: Uses the parabolic endpoint distance relation with a factored difference of cubes.


=head2 lambert_parabolic_time_f32

Single-precision twin of L</lambert_parabolic_time>. It takes the same arguments and gives the same kind of result.

Call form: C<<< lambert_parabolic_time_f32(...) >>> with the arguments of L</lambert_parabolic_time>.

The arguments pass as 32-bit floats. The result has about 7 digits. Print it with C<<< %.6g >>>.

Errors: the same classes as L</lambert_parabolic_time>.


=head2 universal_anomaly

Finds the shared helper coordinate for travel during a time step. Use it when you build a position calculation that must handle every path shape.

Call form: C<<< universal_anomaly($r0, $rv0, $alpha, $dt, $mu) >>>.

For single precision, call C<<< universal_anomaly_f32 >>> with the same arguments.

Inputs:

C<<< r0 >>>: number; unit C<<< L >>>; starting radius; limits: finite and greater than zero.

C<<< rv0 >>>: number; unit C<<< L^2/t >>>; starting position dot velocity; limits: any finite value.

C<<< alpha >>>: number; unit C<<< 1/L >>>; reciprocal semi-major axis, calculated as C<<< 2/r0 - speed^2/mu >>>; limits: any finite value.

C<<< dt >>>: number; unit C<<< t >>>; time step; limits: finite, with either sign or zero.

C<<< mu >>>: number; unit C<<< L^3/t^2 >>>; gravity strength; limits: finite and greater than zero.

Returns: A number. Universal anomaly C<<< chi >>> in C<<< sqrt(L) >>>.

Errors:

C<<< Math::RiceMath::Orbit::Error::InvalidInput >>>: an input breaks a limit in the Inputs table. Correct the input and call again.

C<<< Math::RiceMath::Orbit::Error::NoValue >>>: a calculated value is not finite. Use smaller or less extreme inputs.

C<<< Math::RiceMath::Orbit::Error::NoConvergence >>>: the equation search cannot finish within its limits. Check that the inputs describe a real orbit, then try nearer values.

Example:

    universal_anomaly( 7000.0, 0.0, 0.000142857, 600.0, 398600.4418 )

Printed result:

    54.1155489842758

Method: Solves the universal Kepler equation with a widening interval and bounded Newton steps.


=head2 universal_anomaly_f32

Single-precision twin of L</universal_anomaly>. It takes the same arguments and gives the same kind of result.

Call form: C<<< universal_anomaly_f32(...) >>> with the arguments of L</universal_anomaly>.

The arguments pass as 32-bit floats. The result has about 7 digits. Print it with C<<< %.6g >>>.

Errors: the same classes as L</universal_anomaly>.


=head2 propagate

Tells you where a body will be and how fast it will move after a time step. Use it to predict a satellite location from a measured position and velocity.

Call form: C<<< propagate($state, $dt, $mu) >>>.

For single precision, call C<<< propagate_f32 >>> with the same arguments.

Inputs:

C<<< state >>>: State hash; unit see Shared types; state input; limits: every key present; see Shared types.

C<<< dt >>>: number; unit C<<< t >>>; time step; limits: finite, with either sign or zero.

C<<< mu >>>: number; unit C<<< L^3/t^2 >>>; gravity strength; limits: finite and greater than zero.

Returns: Hash reference (state hash). A state hash with position in C<<< L >>> and velocity in C<<< L/t >>>, in the input frame.

Errors:

C<<< Math::RiceMath::Orbit::Error::InvalidInput >>>: an input breaks a limit in the Inputs table; the new radius is zero. Correct the input and call again.

C<<< Math::RiceMath::Orbit::Error::NoValue >>>: a calculated value is not finite. Use smaller or less extreme inputs.

C<<< Math::RiceMath::Orbit::Error::NoConvergence >>>: the universal-anomaly search fails. Check that the inputs describe a real orbit, then try nearer values.

Example:

    propagate( { r => [7000.0, 0.0, 0.0], v => [0.0, 7.5, 1.0] }, 600.0, 398600.4418 )

Printed result:

    r=[5586.8311966844 4193.03082864811 559.070777153081] v=[-4.54292879119842 5.98753718315388 0.798338291087184]

Method: Uses the universal anomaly and Lagrange position and velocity coefficients.


=head2 propagate_f32

Single-precision twin of L</propagate>. It takes the same arguments and gives the same kind of result.

Call form: C<<< propagate_f32(...) >>> with the arguments of L</propagate>.

The arguments pass as 32-bit floats. The result has about 7 digits. Print it with C<<< %.6g >>>.

Errors: the same classes as L</propagate>.


=head2 propagate_j2_secular

Estimates the later average path when the central body has a bulge. Use it for slow changes over many orbits.

Call form: C<<< propagate_j2_secular($elements, $dt, $mu, $j2, $r_eq) >>>.

For single precision, call C<<< propagate_j2_secular_f32 >>> with the same arguments.

Inputs:

C<<< elements >>>: Classical hash; unit see Shared types; elliptic classical input; limits: every key present; see Shared types.

C<<< dt >>>: number; unit C<<< t >>>; time step; limits: finite, with either sign or zero.

C<<< mu >>>: number; unit C<<< L^3/t^2 >>>; gravity strength; limits: finite and greater than zero.

C<<< j2 >>>: number; unit dimensionless; dimensionless bulge coefficient; limits: any finite value.

C<<< r_eq >>>: number; unit C<<< L >>>; central body equatorial radius; limits: finite and greater than zero.

Returns: Hash reference (classical hash). Classical mean elements; C<<< p >>>, C<<< e >>>, and C<<< i >>> stay fixed; C<<< raan >>> and C<<< argp >>> are in C<<< [0, 2 pi) >>>, and C<<< nu >>> is in C<<< (-pi, pi] >>> rad.

Errors:

C<<< Math::RiceMath::Orbit::Error::InvalidInput >>>: an input breaks a limit in the Inputs table. Correct the input and call again.

C<<< Math::RiceMath::Orbit::Error::NoValue >>>: a calculated value is not finite. Use smaller or less extreme inputs.

C<<< Math::RiceMath::Orbit::Error::NoConvergence >>>: the equation search cannot finish within its limits. Check that the inputs describe a real orbit, then try nearer values.

Example:

    propagate_j2_secular( { p => 7000.0, e => 0.1, i => 0.5, raan => 1.0, argp => 2.0, nu => 0.3 }, 600.0, 398600.4418, 0.00108263, 6378.137 )

Printed result:

    argp=2.00122438727973 e=0.1 i=0.5 nu=1.04953737741979 p=7000 raan=0.999246164165302

Method: Advances node, periapsis, and mean anomaly with first-order J2 rates, then solves Kepler's equation.


=head2 propagate_j2_secular_f32

Single-precision twin of L</propagate_j2_secular>. It takes the same arguments and gives the same kind of result.

Call form: C<<< propagate_j2_secular_f32(...) >>> with the arguments of L</propagate_j2_secular>.

The arguments pass as 32-bit floats. The result has about 7 digits. Print it with C<<< %.6g >>>.

Errors: the same classes as L</propagate_j2_secular>.


=head2 add

Adds two directed amounts. Use it to combine two position changes or two velocity changes.

Call form: C<<< add($a, $b) >>>.

For single precision, call C<<< add_f32 >>> with the same arguments.

Inputs:

C<<< a >>>: vector; unit none; three-part vectors in the same frame and unit; limits: no range checks.

C<<< b >>>: vector; unit none; three-part vectors in the same frame and unit; limits: no range checks.

Returns: A vector (array reference of three numbers). Three-part sum in the input unit.

Errors: None. It returns no error; invalid numbers and overflow follow float arithmetic and can produce infinity or NaN.

Example:

    add( [1.0, 2.0, 3.0], [4.0, 5.0, 6.0] )

Printed result:

    [5 7 9]

Method: Adds matching parts.


=head2 add_f32

Single-precision twin of L</add>. It takes the same arguments and gives the same kind of result.

Call form: C<<< add_f32(...) >>> with the arguments of L</add>.

The arguments pass as 32-bit floats. The result has about 7 digits. Print it with C<<< %.6g >>>.

Errors: the same classes as L</add>.


=head2 sub

Finds the directed change from one amount to another. Use the new vector first and the old vector second.

Call form: C<<< sub($a, $b) >>>.

For single precision, call C<<< sub_f32 >>> with the same arguments.

Inputs:

C<<< a >>>: vector; unit none; three-part vectors in the same frame and unit; limits: no range checks.

C<<< b >>>: vector; unit none; three-part vectors in the same frame and unit; limits: no range checks.

Returns: A vector (array reference of three numbers). Three-part difference in the input unit.

Errors: None. It returns no error; invalid numbers and overflow follow float arithmetic and can produce infinity or NaN.

Example:

    sub( [4.0, 5.0, 6.0], [1.0, 2.0, 3.0] )

Printed result:

    [3 3 3]

Method: Subtracts matching parts.


=head2 sub_f32

Single-precision twin of L</sub>. It takes the same arguments and gives the same kind of result.

Call form: C<<< sub_f32(...) >>> with the arguments of L</sub>.

The arguments pass as 32-bit floats. The result has about 7 digits. Print it with C<<< %.6g >>>.

Errors: the same classes as L</sub>.


=head2 scale

Changes the size of a directed amount. Use it to turn a velocity into a position change by multiplying by time.

Call form: C<<< scale($s, $a) >>>.

For single precision, call C<<< scale_f32 >>> with the same arguments.

Inputs:

C<<< s >>>: number; unit none; multiplier; limits: any float value, with the unit needed for the calculation.

C<<< a >>>: vector; unit none; three-part vector; limits: any float parts in a common unit.

Returns: A vector (array reference of three numbers). A vector whose unit is the product of the input units.

Errors: None. It returns no error; invalid numbers and overflow follow float arithmetic and can produce infinity or NaN.

Example:

    scale( 2.0, [1.0, 2.0, 3.0] )

Printed result:

    [2 4 6]

Method: Multiplies each vector part by the scalar.


=head2 scale_f32

Single-precision twin of L</scale>. It takes the same arguments and gives the same kind of result.

Call form: C<<< scale_f32(...) >>> with the arguments of L</scale>.

The arguments pass as 32-bit floats. The result has about 7 digits. Print it with C<<< %.6g >>>.

Errors: the same classes as L</scale>.


=head2 dot

Measures how much two directed amounts point along each other. Use it to find the part of one vector along another.

Call form: C<<< dot($a, $b) >>>.

For single precision, call C<<< dot_f32 >>> with the same arguments.

Inputs:

C<<< a >>>: vector; unit none; three-part vectors in the same frame; limits: no range checks.

C<<< b >>>: vector; unit none; three-part vectors in the same frame; limits: no range checks.

Returns: A number. One number with the product of the input units.

Errors: None. It returns no error; invalid numbers and overflow follow float arithmetic and can produce infinity or NaN.

Example:

    dot( [1.0, 2.0, 3.0], [4.0, 5.0, 6.0] )

Printed result:

    32

Method: Sums the three matching-part products in a fixed order.


=head2 dot_f32

Single-precision twin of L</dot>. It takes the same arguments and gives the same kind of result.

Call form: C<<< dot_f32(...) >>> with the arguments of L</dot>.

The arguments pass as 32-bit floats. The result has about 7 digits. Print it with C<<< %.6g >>>.

Errors: the same classes as L</dot>.


=head2 cross

Finds a direction perpendicular to two directed amounts. Use it to find the plane of orbital motion from position and velocity.

Call form: C<<< cross($a, $b) >>>.

For single precision, call C<<< cross_f32 >>> with the same arguments.

Inputs:

C<<< a >>>: vector; unit none; three-part vectors in the same frame; limits: no range checks.

C<<< b >>>: vector; unit none; three-part vectors in the same frame; limits: no range checks.

Returns: A vector (array reference of three numbers). A perpendicular vector with the product of the input units.

Errors: None. It returns no error; invalid numbers and overflow follow float arithmetic and can produce infinity or NaN.

Example:

    cross( [1.0, 0.0, 0.0], [0.0, 1.0, 0.0] )

Printed result:

    [0 0 1]

Method: Uses the three cross-product differences in a fixed order.


=head2 cross_f32

Single-precision twin of L</cross>. It takes the same arguments and gives the same kind of result.

Call form: C<<< cross_f32(...) >>> with the arguments of L</cross>.

The arguments pass as 32-bit floats. The result has about 7 digits. Print it with C<<< %.6g >>>.

Errors: the same classes as L</cross>.


=head2 norm

Tells you the size of a directed amount. Use it to get distance from a position vector or speed from a velocity vector.

Call form: C<<< norm($a) >>>.

For single precision, call C<<< norm_f32 >>> with the same arguments.

Inputs:

C<<< a >>>: vector; unit none; three-part vector with a common unit; limits: no range checks.

Returns: A number. Nonnegative vector length in the input unit for finite inputs.

Errors: None. It returns no error; invalid numbers and overflow follow float arithmetic and can produce infinity or NaN.

Example:

    norm( [3.0, 4.0, 0.0] )

Printed result:

    5

Method: Scales by the largest part before calculating the square root.


=head2 norm_f32

Single-precision twin of L</norm>. It takes the same arguments and gives the same kind of result.

Call form: C<<< norm_f32(...) >>> with the arguments of L</norm>.

The arguments pass as 32-bit floats. The result has about 7 digits. Print it with C<<< %.6g >>>.

Errors: the same classes as L</norm>.


=head2 hill_drift_per_orbit

Tells how far a chaser with a slightly different orbit size slips along the track in one orbit. Use it to size a coasting phase.

Call form: C<<< hill_drift_per_orbit($da) >>>.

For single precision, call C<<< hill_drift_per_orbit_f32 >>> with the same arguments.

Inputs:

C<<< da >>>: number; unit L; difference of semi-major axis, chaser minus target, in C<<< L >>>; limits: finite and not zero is allowed.

Returns: Number. Along-track drift per orbit in C<<< L >>> (negative when the chaser is lower).

Errors:

C<<< Math::RiceMath::Orbit::Error::InvalidInput >>>: an input breaks a limit in the Inputs table. Correct the input and call again.

C<<< Math::RiceMath::Orbit::Error::NoValue >>>: a calculated value is not finite, or the case has no answer (see the Result). Use smaller or less extreme inputs.

Example:

    hill_drift_per_orbit( 1.0 )

Printed result:

    -9.42477796076938

Method: Multiplies the semi-major axis difference by minus three pi.


=head2 hill_drift_per_orbit_f32

Single-precision twin of L</hill_drift_per_orbit>. It takes the same arguments and gives the same kind of result.

Call form: C<<< hill_drift_per_orbit_f32(...) >>> with the arguments of L</hill_drift_per_orbit>.

The arguments pass as 32-bit floats. The result has about 7 digits. Print it with C<<< %.6g >>>.

Errors: the same classes as L</hill_drift_per_orbit>.


=head2 hill_drift_rate

Tells how fast a chaser with a slightly different orbit size slips along the track. Use it with a drift time.

Call form: C<<< hill_drift_rate($n, $da) >>>.

For single precision, call C<<< hill_drift_rate_f32 >>> with the same arguments.

Inputs:

C<<< n >>>: number; unit rad/t; mean motion of the target in rad/t; limits: finite and greater than zero.

C<<< da >>>: number; unit L; difference of semi-major axis, chaser minus target, in C<<< L >>>; limits: finite.

Returns: Number. Along-track drift speed in C<<< L/t >>>.

Errors:

C<<< Math::RiceMath::Orbit::Error::InvalidInput >>>: an input breaks a limit in the Inputs table. Correct the input and call again.

C<<< Math::RiceMath::Orbit::Error::NoValue >>>: a calculated value is not finite, or the case has no answer (see the Result). Use smaller or less extreme inputs.

Example:

    hill_drift_rate( 0.00113, 5.0 )

Printed result:

    -0.008475

Method: Multiplies the semi-major axis difference by minus three halves of the mean motion.


=head2 hill_drift_rate_f32

Single-precision twin of L</hill_drift_rate>. It takes the same arguments and gives the same kind of result.

Call form: C<<< hill_drift_rate_f32(...) >>> with the arguments of L</hill_drift_rate>.

The arguments pass as 32-bit floats. The result has about 7 digits. Print it with C<<< %.6g >>>.

Errors: the same classes as L</hill_drift_rate>.


=head2 edelbaum_delta_v

Gives the total speed change of a slow transfer with a small engine push between two circular orbits and a tilt of the plane. Use it to size an electric-propulsion orbit raise.

Call form: C<<< edelbaum_delta_v($v0, $vf, $di) >>>.

For single precision, call C<<< edelbaum_delta_v_f32 >>> with the same arguments.

Inputs:

C<<< v0 >>>: number; unit L/t; start circular speed in C<<< L/t >>>; limits: finite and greater than zero.

C<<< vf >>>: number; unit L/t; end circular speed in C<<< L/t >>>; limits: finite and greater than zero.

C<<< di >>>: number; unit rad; change of inclination in rad; limits: finite.

Returns: Number. Total speed change in C<<< L/t >>>.

Errors:

C<<< Math::RiceMath::Orbit::Error::InvalidInput >>>: an input breaks a limit in the Inputs table. Correct the input and call again.

C<<< Math::RiceMath::Orbit::Error::NoValue >>>: a calculated value is not finite, or the case has no answer (see the Result). Use smaller or less extreme inputs.

Example:

    edelbaum_delta_v( 7.726, 3.0747, 0.4974188368183839 )

Printed result:

    5.95097410826018

Method: Applies the Edelbaum formula for a transfer with constant thrust and a plane change.


=head2 edelbaum_delta_v_f32

Single-precision twin of L</edelbaum_delta_v>. It takes the same arguments and gives the same kind of result.

Call form: C<<< edelbaum_delta_v_f32(...) >>> with the arguments of L</edelbaum_delta_v>.

The arguments pass as 32-bit floats. The result has about 7 digits. Print it with C<<< %.6g >>>.

Errors: the same classes as L</edelbaum_delta_v>.


=head2 edelbaum_start_yaw

Gives the first steering angle of a slow transfer with a plane change. Use it with the total speed change.

Call form: C<<< edelbaum_start_yaw($v0, $vf, $di) >>>.

For single precision, call C<<< edelbaum_start_yaw_f32 >>> with the same arguments.

Inputs:

C<<< v0 >>>: number; unit L/t; start circular speed in C<<< L/t >>>; limits: finite and greater than zero.

C<<< vf >>>: number; unit L/t; end circular speed in C<<< L/t >>>; limits: finite and greater than zero.

C<<< di >>>: number; unit rad; change of inclination in rad; limits: finite.

Returns: Number. Start yaw angle in rad.

Errors:

C<<< Math::RiceMath::Orbit::Error::InvalidInput >>>: an input breaks a limit in the Inputs table. Correct the input and call again.

C<<< Math::RiceMath::Orbit::Error::NoValue >>>: a calculated value is not finite, or the case has no answer (see the Result). Use smaller or less extreme inputs.

Example:

    edelbaum_start_yaw( 7.726, 3.0747, 0.4974188368183839 )

Printed result:

    0.372406256819917

Method: Applies the Edelbaum formula for the steering angle at the start of the transfer.


=head2 edelbaum_start_yaw_f32

Single-precision twin of L</edelbaum_start_yaw>. It takes the same arguments and gives the same kind of result.

Call form: C<<< edelbaum_start_yaw_f32(...) >>> with the arguments of L</edelbaum_start_yaw>.

The arguments pass as 32-bit floats. The result has about 7 digits. Print it with C<<< %.6g >>>.

Errors: the same classes as L</edelbaum_start_yaw>.


=head2 constant_acceleration_time

Gives the time of a burn at a steady push. Use it to turn a speed change into a duration.

Call form: C<<< constant_acceleration_time($dv, $a) >>>.

For single precision, call C<<< constant_acceleration_time_f32 >>> with the same arguments.

Inputs:

C<<< dv >>>: number; unit L/t; speed change in C<<< L/t >>>; limits: finite and greater than zero.

C<<< a >>>: number; unit L/t^2; acceleration in C<<< L/t^2 >>>; limits: finite and greater than zero.

Returns: Number. Time in C<<< t >>>.

Errors:

C<<< Math::RiceMath::Orbit::Error::InvalidInput >>>: an input breaks a limit in the Inputs table. Correct the input and call again.

C<<< Math::RiceMath::Orbit::Error::NoValue >>>: a calculated value is not finite, or the case has no answer (see the Result). Use smaller or less extreme inputs.

Example:

    constant_acceleration_time( 0.5, 0.0001 )

Printed result:

    5000

Method: Divides the speed change by the acceleration.


=head2 constant_acceleration_time_f32

Single-precision twin of L</constant_acceleration_time>. It takes the same arguments and gives the same kind of result.

Call form: C<<< constant_acceleration_time_f32(...) >>> with the arguments of L</constant_acceleration_time>.

The arguments pass as 32-bit floats. The result has about 7 digits. Print it with C<<< %.6g >>>.

Errors: the same classes as L</constant_acceleration_time>.


=head2 oberth_excess_speed

Gives the speed that is left far away after a burn near a planet. Use it to see why a burn at the lowest point of a path gains more.

Call form: C<<< oberth_excess_speed($v_inf, $dv, $rp, $mu) >>>.

For single precision, call C<<< oberth_excess_speed_f32 >>> with the same arguments.

Inputs:

C<<< v_inf >>>: number; unit L/t; excess speed before the burn in C<<< L/t >>>; limits: finite and not negative.

C<<< dv >>>: number; unit L/t; speed change of the burn in C<<< L/t >>>; limits: finite.

C<<< rp >>>: number; unit L; distance of the closest point in C<<< L >>>; limits: finite and greater than zero.

C<<< mu >>>: number; unit L^3/t^2; gravity strength in C<<< L^3/t^2 >>>; limits: finite and greater than zero.

Returns: Number. Excess speed after the burn in C<<< L/t >>>. A burn that leaves a bound orbit gives no value.

Errors:

C<<< Math::RiceMath::Orbit::Error::InvalidInput >>>: an input breaks a limit in the Inputs table. Correct the input and call again.

C<<< Math::RiceMath::Orbit::Error::NoValue >>>: a calculated value is not finite, or the case has no answer (see the Result). Use smaller or less extreme inputs.

Example:

    oberth_excess_speed( 3.0, 1.0, 6678.0, 398600.4418 )

Printed result:

    5.71495684935734

Method: Keeps the energy of the hyperbola: the speed at the closest point rises by the burn and the escape energy is taken away.


=head2 oberth_excess_speed_f32

Single-precision twin of L</oberth_excess_speed>. It takes the same arguments and gives the same kind of result.

Call form: C<<< oberth_excess_speed_f32(...) >>> with the arguments of L</oberth_excess_speed>.

The arguments pass as 32-bit floats. The result has about 7 digits. Print it with C<<< %.6g >>>.

Errors: the same classes as L</oberth_excess_speed>.


=head2 ground_track_shift

Gives how far west the ground track moves in one orbit. Use it to see how passes line up.

Call form: C<<< ground_track_shift($period, $omega) >>>.

For single precision, call C<<< ground_track_shift_f32 >>> with the same arguments.

Inputs:

C<<< period >>>: number; unit t; orbit period in C<<< t >>>; limits: finite and greater than zero.

C<<< omega >>>: number; unit rad/t; rotation rate of the central body in rad/t; limits: finite.

Returns: Number. Shift of the track per orbit in rad.

Errors:

C<<< Math::RiceMath::Orbit::Error::InvalidInput >>>: an input breaks a limit in the Inputs table. Correct the input and call again.

C<<< Math::RiceMath::Orbit::Error::NoValue >>>: a calculated value is not finite, or the case has no answer (see the Result). Use smaller or less extreme inputs.

Example:

    ground_track_shift( 5400.0, 7.2921159e-05 )

Printed result:

    -0.3937742586

Method: Multiplies the period by the rotation rate of the central body.


=head2 ground_track_shift_f32

Single-precision twin of L</ground_track_shift>. It takes the same arguments and gives the same kind of result.

Call form: C<<< ground_track_shift_f32(...) >>> with the arguments of L</ground_track_shift>.

The arguments pass as 32-bit floats. The result has about 7 digits. Print it with C<<< %.6g >>>.

Errors: the same classes as L</ground_track_shift>.


=head2 cw_state_transition

Gives the matrix that moves a small relative state forward in time near a target on a circular orbit. Use it to propagate many states with one matrix.

Call form: C<<< cw_state_transition($n, $t) >>>.

For single precision, call C<<< cw_state_transition_f32 >>> with the same arguments.

Inputs:

C<<< n >>>: number; unit rad/t; mean motion of the target in rad/t; limits: finite and greater than zero.

C<<< t >>>: number; unit t; time in C<<< t >>>; limits: finite and not negative.

Returns: Array reference of 6 array references of 6 numbers each: the matrix, row by row. The state order is C<<< x >>>, C<<< y >>>, C<<< z >>>, C<<< vx >>>, C<<< vy >>>, C<<< vz >>>.

Errors:

C<<< Math::RiceMath::Orbit::Error::InvalidInput >>>: an input breaks a limit in the Inputs table. Correct the input and call again.

C<<< Math::RiceMath::Orbit::Error::NoValue >>>: a calculated value is not finite, or the case has no answer (see the Result). Use smaller or less extreme inputs.

Example:

    cw_state_transition( 0.00113, 1700.0 )

Printed result:

    [5.02926737617949 0 0 831.241463954426 2377.14889450118 0]
    [-5.89018287438899 1 0 -2377.14889450118 -1775.0341441823 0]
    [0 0 -0.343089125393164 0 0 831.241463954426]
    [0.00318423667597022 0 0 -0.343089125393164 1.878605708537 0]
    [-0.00910614427016566 0 0 -1.878605708537 -4.37235650157266 0]
    [0 0 -0.00106141222532341 0 0 -0.343089125393164]

Method: Builds the closed-form Clohessy-Wiltshire matrix for the time.


=head2 cw_state_transition_f32

Single-precision twin of L</cw_state_transition>. It takes the same arguments and gives the same kind of result.

Call form: C<<< cw_state_transition_f32(...) >>> with the arguments of L</cw_state_transition>.

The arguments pass as 32-bit floats. The result has about 7 digits. Print it with C<<< %.6g >>>.

Errors: the same classes as L</cw_state_transition>.


=head2 cw_propagate

Predicts where a chaser is, relative to a target on a circular orbit, after some time. Use it to follow a close approach.

Call form: C<<< cw_propagate($state, $n, $t) >>>.

For single precision, call C<<< cw_propagate_f32 >>> with the same arguments.

Inputs:

C<<< state >>>: State hash; unit L, L/t; start position C<<< r >>> in C<<< L >>> and velocity C<<< v >>> in C<<< L/t >>> in the frame of the target; limits: none.

C<<< n >>>: number; unit rad/t; mean motion of the target in rad/t; limits: finite and greater than zero.

C<<< t >>>: number; unit t; time in C<<< t >>>; limits: finite and not negative.

Returns: Hash reference with the keys C<<< r >>> (position in C<<< L >>>) and C<<< v >>> (velocity in C<<< L/t >>>) at the time C<<< t >>>.

Errors:

C<<< Math::RiceMath::Orbit::Error::InvalidInput >>>: an input breaks a limit in the Inputs table. Correct the input and call again.

C<<< Math::RiceMath::Orbit::Error::NoValue >>>: a calculated value is not finite, or the case has no answer (see the Result). Use smaller or less extreme inputs.

Example:

    cw_propagate( { r => [100.0, -250.0, 40.0], v => [0.2, -0.1, 0.05] }, 0.00113, 1700.0 )

Printed result:

    r=[431.460140958717 -1136.9446519209 27.8385081819947] v=[0.0619452716646888 -0.8490999185667 -0.0596109452825945]

Method: Multiplies the start state by the Clohessy-Wiltshire transition matrix.


=head2 cw_propagate_f32

Single-precision twin of L</cw_propagate>. It takes the same arguments and gives the same kind of result.

Call form: C<<< cw_propagate_f32(...) >>> with the arguments of L</cw_propagate>.

The arguments pass as 32-bit floats. The result has about 7 digits. Print it with C<<< %.6g >>>.

Errors: the same classes as L</cw_propagate>.


=head2 cw_two_impulse

Finds the two burns that take a chaser to the target and leave it at rest there. Use it to plan the last part of a rendezvous.

Call form: C<<< cw_two_impulse($state, $n, $tof) >>>.

For single precision, call C<<< cw_two_impulse_f32 >>> with the same arguments.

Inputs:

C<<< state >>>: State hash; unit L, L/t; start position C<<< r >>> in C<<< L >>> and velocity C<<< v >>> in C<<< L/t >>> in the frame of the target; limits: none.

C<<< n >>>: number; unit rad/t; mean motion of the target in rad/t; limits: finite and greater than zero.

C<<< tof >>>: number; unit t; flight time in C<<< t >>>; limits: finite and greater than zero. A value near a multiple of half an orbit gives no value.

Returns: Hash reference. C<<< v1 >>> is the first burn and C<<< v2 >>> the second burn, each an array reference of three numbers in C<<< L/t >>>.

Errors:

C<<< Math::RiceMath::Orbit::Error::InvalidInput >>>: an input breaks a limit in the Inputs table. Correct the input and call again.

C<<< Math::RiceMath::Orbit::Error::NoValue >>>: a calculated value is not finite, or the case has no answer (see the Result). Use smaller or less extreme inputs.

Example:

    cw_two_impulse( { r => [100.0, -250.0, 40.0], v => [0.2, -0.1, 0.05] }, 0.00113, 2000.0 )

Printed result:

    v1=[-0.424106559841086 -0.0511755309219425 -0.0127552806428813] v2=[-0.170798390333529 -0.0748244690780578 0.0585679871601418]

Method: Solves the Clohessy-Wiltshire equations for the start velocity that reaches the origin at the flight time.


=head2 cw_two_impulse_f32

Single-precision twin of L</cw_two_impulse>. It takes the same arguments and gives the same kind of result.

Call form: C<<< cw_two_impulse_f32(...) >>> with the arguments of L</cw_two_impulse>.

The arguments pass as 32-bit floats. The result has about 7 digits. Print it with C<<< %.6g >>>.

Errors: the same classes as L</cw_two_impulse>.


=head2 repeat_ground_track_semi_major_axis

Gives the size of a circular orbit whose ground track repeats. Use it to choose a height for a survey mission.

Call form: C<<< repeat_ground_track_semi_major_axis($revs, $days, $omega, $mu) >>>.

For single precision, call C<<< repeat_ground_track_semi_major_axis_f32 >>> with the same arguments.

Inputs:

C<<< revs >>>: unsigned integer; unit none; number of revolutions; limits: greater than zero.

C<<< days >>>: unsigned integer; unit none; number of days; limits: greater than zero.

C<<< omega >>>: number; unit rad/t; rotation rate of the central body in rad/t; limits: finite and greater than zero.

C<<< mu >>>: number; unit L^3/t^2; gravity strength in C<<< L^3/t^2 >>>; limits: finite and greater than zero.

Returns: Number. Semi-major axis in C<<< L >>>.

Errors:

C<<< Math::RiceMath::Orbit::Error::InvalidInput >>>: an input breaks a limit in the Inputs table. Correct the input and call again.

C<<< Math::RiceMath::Orbit::Error::NoValue >>>: a calculated value is not finite, or the case has no answer (see the Result). Use smaller or less extreme inputs.

Example:

    repeat_ground_track_semi_major_axis( 15, 1, 7.2921159e-05, 398600.4418 )

Printed result:

    6932.38558873065

Method: Sets the period to the repeat time divided by the number of revolutions, then solves for the semi-major axis.


=head2 repeat_ground_track_semi_major_axis_f32

Single-precision twin of L</repeat_ground_track_semi_major_axis>. It takes the same arguments and gives the same kind of result.

Call form: C<<< repeat_ground_track_semi_major_axis_f32(...) >>> with the arguments of L</repeat_ground_track_semi_major_axis>.

The arguments pass as 32-bit floats. The result has about 7 digits. Print it with C<<< %.6g >>>.

Errors: the same classes as L</repeat_ground_track_semi_major_axis>.


=head2 cr3bp_mass_ratio

Gives the mass ratio of a two-body system for the three-body problem. Use it to set up the other three-body calls.

Call form: C<<< cr3bp_mass_ratio($m1, $m2) >>>.

For single precision, call C<<< cr3bp_mass_ratio_f32 >>> with the same arguments.

Inputs:

C<<< m1 >>>: mass of the larger body in any one unit; finite and greater than zero.

C<<< m2 >>>: mass of the smaller body in the same unit; finite, greater than zero and at most `m1`.

Returns: Number: the mass ratio.

Errors:

C<<< Math::RiceMath::Orbit::Error::InvalidInput >>>: an input breaks a limit in the Inputs table. Correct the input and call again.

C<<< Math::RiceMath::Orbit::Error::NoValue >>>: a calculated value is not finite. Use smaller or less extreme inputs.

Example:

    cr3bp_mass_ratio( 81.0, 1.0 )

Printed result:

    0.0121951219512195


=head2 cr3bp_mass_ratio_f32

Single-precision twin of L</cr3bp_mass_ratio>. It takes the same arguments and gives the same kind of result.

Call form: C<<< cr3bp_mass_ratio_f32(...) >>> with the arguments of L</cr3bp_mass_ratio>.

The arguments pass as 32-bit floats. The result has about 7 digits. Print it with C<<< %.6g >>>.

Errors: the same classes as L</cr3bp_mass_ratio>.


=head2 cr3bp_angular_rate

Gives the angular rate of two bodies on a circular orbit around each other. Use it to change between three-body units and seconds.

Call form: C<<< cr3bp_angular_rate($a, $mu) >>>.

For single precision, call C<<< cr3bp_angular_rate_f32 >>> with the same arguments.

Inputs:

C<<< mu_total >>>: summed gravity strength in `m^3/s^2`; finite and greater than zero.

C<<< a >>>: distance between the bodies in m; finite and greater than zero.

Returns: Number: the rate in radians per time unit.

Errors:

C<<< Math::RiceMath::Orbit::Error::InvalidInput >>>: an input breaks a limit in the Inputs table. Correct the input and call again.

C<<< Math::RiceMath::Orbit::Error::NoValue >>>: a calculated value is not finite. Use smaller or less extreme inputs.

Example:

    cr3bp_angular_rate( 384400000.0, 4.0350e14 )

Printed result:

    2.66530369292022e-06


=head2 cr3bp_angular_rate_f32

Single-precision twin of L</cr3bp_angular_rate>. It takes the same arguments and gives the same kind of result.

Call form: C<<< cr3bp_angular_rate_f32(...) >>> with the arguments of L</cr3bp_angular_rate>.

The arguments pass as 32-bit floats. The result has about 7 digits. Print it with C<<< %.6g >>>.

Errors: the same classes as L</cr3bp_angular_rate>.


=head2 cr3bp_time_to_si

Changes a time from three-body units to seconds. Use it to read the length of a path.

Call form: C<<< cr3bp_time_to_si($t, $n) >>>.

For single precision, call C<<< cr3bp_time_to_si_f32 >>> with the same arguments.

Inputs:

C<<< t >>>: time in three-body units; finite.

C<<< n >>>: angular rate in rad/s; finite and greater than zero.

Returns: Number: the time in seconds.

Errors:

C<<< Math::RiceMath::Orbit::Error::InvalidInput >>>: an input breaks a limit in the Inputs table. Correct the input and call again.

C<<< Math::RiceMath::Orbit::Error::NoValue >>>: a calculated value is not finite. Use smaller or less extreme inputs.

Example:

    cr3bp_time_to_si( 2.0, 2.6653e-06 )

Printed result:

    750384.572093198


=head2 cr3bp_time_to_si_f32

Single-precision twin of L</cr3bp_time_to_si>. It takes the same arguments and gives the same kind of result.

Call form: C<<< cr3bp_time_to_si_f32(...) >>> with the arguments of L</cr3bp_time_to_si>.

The arguments pass as 32-bit floats. The result has about 7 digits. Print it with C<<< %.6g >>>.

Errors: the same classes as L</cr3bp_time_to_si>.


=head2 cr3bp_time_from_si

Changes a time from seconds to three-body units. Use it to set the length of an integration.

Call form: C<<< cr3bp_time_from_si($t, $n) >>>.

For single precision, call C<<< cr3bp_time_from_si_f32 >>> with the same arguments.

Inputs:

C<<< t >>>: time in s; finite.

C<<< n >>>: angular rate in rad/s; finite and greater than zero.

Returns: Number: the normalized time.

Errors:

C<<< Math::RiceMath::Orbit::Error::InvalidInput >>>: an input breaks a limit in the Inputs table. Correct the input and call again.

C<<< Math::RiceMath::Orbit::Error::NoValue >>>: a calculated value is not finite. Use smaller or less extreme inputs.

Example:

    cr3bp_time_from_si( 750384.572093, 2.6653e-06 )

Printed result:

    1.99999999999947


=head2 cr3bp_time_from_si_f32

Single-precision twin of L</cr3bp_time_from_si>. It takes the same arguments and gives the same kind of result.

Call form: C<<< cr3bp_time_from_si_f32(...) >>> with the arguments of L</cr3bp_time_from_si>.

The arguments pass as 32-bit floats. The result has about 7 digits. Print it with C<<< %.6g >>>.

Errors: the same classes as L</cr3bp_time_from_si>.


=head2 cr3bp_to_si

Changes a state from three-body units to metres and metres per second. Use it to show a result in SI units.

Call form: C<<< cr3bp_to_si($state, $a, $n) >>>.

For single precision, call C<<< cr3bp_to_si_f32 >>> with the same arguments.

Inputs:

C<<< state >>>: position and velocity in three-body units; finite numbers.

C<<< a >>>: distance between the bodies in m; finite and greater than zero.

C<<< n >>>: angular rate in rad/s; finite and greater than zero.

Returns: Hash reference with C<<< r >>> and C<<< v >>>, each an array of three numbers.

Errors:

C<<< Math::RiceMath::Orbit::Error::InvalidInput >>>: an input breaks a limit in the Inputs table. Correct the input and call again.

C<<< Math::RiceMath::Orbit::Error::NoValue >>>: a calculated value is not finite. Use smaller or less extreme inputs.

Example:

    cr3bp_to_si( { r => [0.2, 0.3, 0.1], v => [0.1, -0.2, 0.05] }, 384400000.0, 2.6653e-06 )

Printed result:

    r=[76880000 115320000 38440000] v=[102.454132 -204.908264 51.227066]


=head2 cr3bp_to_si_f32

Single-precision twin of L</cr3bp_to_si>. It takes the same arguments and gives the same kind of result.

Call form: C<<< cr3bp_to_si_f32(...) >>> with the arguments of L</cr3bp_to_si>.

The arguments pass as 32-bit floats. The result has about 7 digits. Print it with C<<< %.6g >>>.

Errors: the same classes as L</cr3bp_to_si>.


=head2 cr3bp_from_si

Changes a state from metres and metres per second to three-body units. Use it to start an integration from SI data.

Call form: C<<< cr3bp_from_si($state, $a, $n) >>>.

For single precision, call C<<< cr3bp_from_si_f32 >>> with the same arguments.

Inputs:

C<<< state >>>: position in m and velocity in m/s; finite numbers.

C<<< a >>>: distance between the bodies in m; finite and greater than zero.

C<<< n >>>: angular rate in rad/s; finite and greater than zero.

Returns: Hash reference with C<<< r >>> and C<<< v >>>, each an array of three numbers.

Errors:

C<<< Math::RiceMath::Orbit::Error::InvalidInput >>>: an input breaks a limit in the Inputs table. Correct the input and call again.

C<<< Math::RiceMath::Orbit::Error::NoValue >>>: a calculated value is not finite. Use smaller or less extreme inputs.

Example:

    cr3bp_from_si( { r => [0.2, 0.3, 0.1], v => [0.1, -0.2, 0.05] }, 384400000.0, 2.6653e-06 )

Printed result:

    r=[5.20291363163372e-10 7.80437044745057e-10 2.60145681581686e-10] v=[9.76046529777833e-05 -0.000195209305955567 4.88023264888916e-05]


=head2 cr3bp_from_si_f32

Single-precision twin of L</cr3bp_from_si>. It takes the same arguments and gives the same kind of result.

Call form: C<<< cr3bp_from_si_f32(...) >>> with the arguments of L</cr3bp_from_si>.

The arguments pass as 32-bit floats. The result has about 7 digits. Print it with C<<< %.6g >>>.

Errors: the same classes as L</cr3bp_from_si>.


=head2 cr3bp_acceleration

Gives the acceleration of a small body in the rotating frame of two large bodies. Use it to integrate a path near the Earth and the Moon.

Call form: C<<< cr3bp_acceleration($r, $v, $m) >>>.

For single precision, call C<<< cr3bp_acceleration_f32 >>> with the same arguments.

Inputs:

C<<< r >>>: position in distance units; three finite numbers, not at a body.

C<<< v >>>: velocity in the rotating frame; three finite numbers.

C<<< m >>>: mass ratio; finite, greater than zero and at most 1/2.

Returns: Array reference of three numbers: the acceleration.

Errors:

C<<< Math::RiceMath::Orbit::Error::InvalidInput >>>: an input breaks a limit in the Inputs table. Correct the input and call again.

C<<< Math::RiceMath::Orbit::Error::NoValue >>>: a calculated value is not finite. Use smaller or less extreme inputs.

Example:

    cr3bp_acceleration( [0.2, 0.3, 0.1], [0.1, -0.2, 0.05], 0.01215058560962404 )

Printed result:

    [-3.97966719501566 -5.27287173917374 -1.79095724639125]


=head2 cr3bp_acceleration_f32

Single-precision twin of L</cr3bp_acceleration>. It takes the same arguments and gives the same kind of result.

Call form: C<<< cr3bp_acceleration_f32(...) >>> with the arguments of L</cr3bp_acceleration>.

The arguments pass as 32-bit floats. The result has about 7 digits. Print it with C<<< %.6g >>>.

Errors: the same classes as L</cr3bp_acceleration>.


=head2 jacobi_constant

Gives the Jacobi constant of a small body near two large bodies. Use it to see if an integration keeps its energy or to compare a path with the zero-velocity curves.

Call form: C<<< jacobi_constant($r, $v, $m) >>>.

For single precision, call C<<< jacobi_constant_f32 >>> with the same arguments.

Inputs:

C<<< r >>>: position in distance units; three finite numbers, not at a body.

C<<< v >>>: velocity in the rotating frame; three finite numbers.

C<<< m >>>: mass ratio; finite, greater than zero and at most 1/2.

Returns: Number: the Jacobi constant.

Errors:

C<<< Math::RiceMath::Orbit::Error::InvalidInput >>>: an input breaks a limit in the Inputs table. Correct the input and call again.

C<<< Math::RiceMath::Orbit::Error::NoValue >>>: a calculated value is not finite. Use smaller or less extreme inputs.

Example:

    jacobi_constant( [0.2, 0.3, 0.1], [0.1, -0.2, 0.05], 0.01215058560962404 )

Printed result:

    5.29442365722478


=head2 jacobi_constant_f32

Single-precision twin of L</jacobi_constant>. It takes the same arguments and gives the same kind of result.

Call form: C<<< jacobi_constant_f32(...) >>> with the arguments of L</jacobi_constant>.

The arguments pass as 32-bit floats. The result has about 7 digits. Print it with C<<< %.6g >>>.

Errors: the same classes as L</jacobi_constant>.


=head2 lagrange_points

Finds the five Lagrange points of two large bodies. Use it to see where a small body can rest in the rotating frame.

Call form: C<<< lagrange_points($m) >>>.

For single precision, call C<<< lagrange_points_f32 >>> with the same arguments.

Inputs:

C<<< m >>>: mass ratio; finite, greater than zero and at most 1/2.

Returns: Hash reference with C<<< l1 >>> to C<<< l5 >>>, each an array of three numbers.

Errors:

C<<< Math::RiceMath::Orbit::Error::InvalidInput >>>: an input breaks a limit in the Inputs table. Correct the input and call again.

C<<< Math::RiceMath::Orbit::Error::NoValue >>>: a calculated value is not finite. Use smaller or less extreme inputs.

Example:

    lagrange_points( 0.01215058560962404 )

Printed result:

    l1=[0.836915125772357 0 0] l2=[1.15568216544488 0 0] l3=[-1.00506264581028 0 0] l4=[0.487849414390376 0.866025403784439 0] l5=[0.487849414390376 -0.866025403784439 0]


=head2 lagrange_points_f32

Single-precision twin of L</lagrange_points>. It takes the same arguments and gives the same kind of result.

Call form: C<<< lagrange_points_f32(...) >>> with the arguments of L</lagrange_points>.

The arguments pass as 32-bit floats. The result has about 7 digits. Print it with C<<< %.6g >>>.

Errors: the same classes as L</lagrange_points>.


=head2 state_transition_matrix

Gives the matrix that shows how a small change of the start state of a two-body orbit changes the state later. Use it to carry an uncertainty or a filter forward.

Call form: C<<< state_transition_matrix($state, $dt, $mu) >>>.

For single precision, call C<<< state_transition_matrix_f32 >>> with the same arguments.

Inputs:

C<<< state >>>: position in `L` and velocity in `L/t`; finite, position not zero.

C<<< dt >>>: time step in `t`; finite, may be negative.

C<<< mu >>>: gravity strength in `L^3/t^2`; finite and greater than zero.

Returns: Hash reference with C<<< m >>>, an array of 36 numbers (6 by 6, row by row).

Errors:

C<<< Math::RiceMath::Orbit::Error::InvalidInput >>>: an input breaks a limit in the Inputs table. Correct the input and call again.

C<<< Math::RiceMath::Orbit::Error::NoValue >>>: a calculated value is not finite. Use smaller or less extreme inputs.

Example:

    state_transition_matrix( { r => [0.2, 0.3, 0.1], v => [0.1, -0.2, 0.05] }, 1.3, 1.0 )

Printed result:

    m=[-4.29891538144429 -6.71837145325946 -2.28675860948401 -0.369243613086479 0.143032750132351 -0.106710375129364 -7.98057944074206 -11.409298072642 -3.99028972037103 -0.395540481787331 0.0613195988521431 -0.197770240893665 -2.28675860948401 -3.35918572662973 -0.86877746721828 -0.106710375129364 0.0715163750661754 -0.209178050392434 67.5513834163499 84.7029276857389 29.4839786515499 2.53822033107848 -0.0364850963997222 1.88362540855532 174.826811700156 261.453491471959 87.413405850078 10.1523021219021 -2.79333034678637 5.07615106095106 29.4839786515499 42.3514638428695 23.3254154390251 1.88362540855532 -0.0182425481998611 -0.287217781754498]


=head2 state_transition_matrix_f32

Single-precision twin of L</state_transition_matrix>. It takes the same arguments and gives the same kind of result.

Call form: C<<< state_transition_matrix_f32(...) >>> with the arguments of L</state_transition_matrix>.

The arguments pass as 32-bit floats. The result has about 7 digits. Print it with C<<< %.6g >>>.

Errors: the same classes as L</state_transition_matrix>.


=head2 propagate_covariance

Gives the covariance of an orbit state after some time. Use it to see how the uncertainty grows.

Call form: C<<< propagate_covariance($state, $cov, $dt, $mu) >>>.

For single precision, call C<<< propagate_covariance_f32 >>> with the same arguments.

Inputs:

C<<< state >>>: position in `L` and velocity in `L/t`; finite, position not zero.

C<<< cov >>>: 6 by 6 covariance of the state; finite, symmetric, no negative diagonal.

C<<< dt >>>: time step in `t`; finite, may be negative.

C<<< mu >>>: gravity strength in `L^3/t^2`; finite and greater than zero.

Returns: Hash reference with C<<< m >>>, an array of 36 numbers (6 by 6, row by row).

Errors:

C<<< Math::RiceMath::Orbit::Error::InvalidInput >>>: an input breaks a limit in the Inputs table. Correct the input and call again.

C<<< Math::RiceMath::Orbit::Error::NoValue >>>: a calculated value is not finite. Use smaller or less extreme inputs.

Example:

        propagate_covariance( { r => [0.2, 0.3, 0.1], v => [0.1, -0.2, 0.05] }, { m => [1e-6, 0, 0, 0, 0, 0, 0, 1e-6, 0, 0, 0, 0, 0, 0, 1e-6, 0, 0, 0, 0, 0, 0, 1e-6, 0, 0, 0, 0, 0, 0, 1e-6, 0, 0, 0, 0, 0, 0, 1e-6] }, 1.3, 1.0 )

Printed result:

    m=[6.9014639696415e-05 0.000120260493200077 3.44574763813319e-05 -0.000928029597184515 -0.00271269059020097 -0.000465289066408149 0.000120260493200077 0.000209983468207005 6.01302466000387e-05 -0.00162452847940208 -0.00473221573425449 -0.000812264239701038 3.44574763813319e-05 6.01302466000387e-05 1.73284251244172e-05 -0.000465289066408149 -0.00135634529510048 -0.000230095997572291 -0.000928029597184515 -0.00162452847940208 -0.000465289066408149 0.0126170722954144 0.0365683964235876 0.00627094328781859 -0.00271269059020097 -0.00473221573425449 -0.00135634529510048 0.0365683964235876 0.106700085056824 0.0182841982117938 -0.000465289066408149 -0.000812264239701038 -0.000230095997572291 0.00627094328781859 0.0182841982117938 0.00321065736368651]


=head2 propagate_covariance_f32

Single-precision twin of L</propagate_covariance>. It takes the same arguments and gives the same kind of result.

Call form: C<<< propagate_covariance_f32(...) >>> with the arguments of L</propagate_covariance>.

The arguments pass as 32-bit floats. The result has about 7 digits. Print it with C<<< %.6g >>>.

Errors: the same classes as L</propagate_covariance>.


=head2 propagate_covariance_with_noise

Gives the covariance of an orbit state after some time with process noise added. Use it for the prediction step of a filter.

Call form: C<<< propagate_covariance_with_noise($state, $cov, $noise, $dt, $mu) >>>.

For single precision, call C<<< propagate_covariance_with_noise_f32 >>> with the same arguments.

Inputs:

C<<< state >>>: position in `L` and velocity in `L/t`; finite, position not zero.

C<<< cov >>>: 6 by 6 covariance of the state; finite, symmetric, no negative diagonal.

C<<< noise >>>: 6 by 6 process noise to add; finite, symmetric, no negative diagonal.

C<<< dt >>>: time step in `t`; finite, may be negative.

C<<< mu >>>: gravity strength in `L^3/t^2`; finite and greater than zero.

Returns: Hash reference with C<<< m >>>, an array of 36 numbers (6 by 6, row by row).

Errors:

C<<< Math::RiceMath::Orbit::Error::InvalidInput >>>: an input breaks a limit in the Inputs table. Correct the input and call again.

C<<< Math::RiceMath::Orbit::Error::NoValue >>>: a calculated value is not finite. Use smaller or less extreme inputs.

Example:

        propagate_covariance_with_noise( { r => [0.2, 0.3, 0.1], v => [0.1, -0.2, 0.05] }, { m => [1e-6, 0, 0, 0, 0, 0, 0, 1e-6, 0, 0, 0, 0, 0, 0, 1e-6, 0, 0, 0, 0, 0, 0, 1e-6, 0, 0, 0, 0, 0, 0, 1e-6, 0, 0, 0, 0, 0, 0, 1e-6] }, { m => [1e-6, 0, 0, 0, 0, 0, 0, 1e-6, 0, 0, 0, 0, 0, 0, 1e-6, 0, 0, 0, 0, 0, 0, 1e-6, 0, 0, 0, 0, 0, 0, 1e-6, 0, 0, 0, 0, 0, 0, 1e-6] }, 1.3, 1.0 )

Printed result:

    m=[7.0014639696415e-05 0.000120260493200077 3.44574763813319e-05 -0.000928029597184515 -0.00271269059020097 -0.000465289066408149 0.000120260493200077 0.000210983468207005 6.01302466000387e-05 -0.00162452847940208 -0.00473221573425449 -0.000812264239701038 3.44574763813319e-05 6.01302466000387e-05 1.83284251244172e-05 -0.000465289066408149 -0.00135634529510048 -0.000230095997572291 -0.000928029597184515 -0.00162452847940208 -0.000465289066408149 0.0126180722954144 0.0365683964235876 0.00627094328781859 -0.00271269059020097 -0.00473221573425449 -0.00135634529510048 0.0365683964235876 0.106701085056824 0.0182841982117938 -0.000465289066408149 -0.000812264239701038 -0.000230095997572291 0.00627094328781859 0.0182841982117938 0.00321165736368652]


=head2 propagate_covariance_with_noise_f32

Single-precision twin of L</propagate_covariance_with_noise>. It takes the same arguments and gives the same kind of result.

Call form: C<<< propagate_covariance_with_noise_f32(...) >>> with the arguments of L</propagate_covariance_with_noise>.

The arguments pass as 32-bit floats. The result has about 7 digits. Print it with C<<< %.6g >>>.

Errors: the same classes as L</propagate_covariance_with_noise>.


=head1 ERRORS

A nonzero C status throws an object of a subclass of
C<<< Math::RiceMath::Orbit::Error >>>. Catch it with C<<< eval >>> and test it with C<<< isa >>>.

=over 4

=item Math::RiceMath::Orbit::Error::InvalidInput

An input breaks a limit.

=item Math::RiceMath::Orbit::Error::NoValue

A calculated value is not finite.

=item Math::RiceMath::Orbit::Error::NoConvergence

An iterative method does not converge.

=item Math::RiceMath::Orbit::Error::NullPointer

The C library gets a null pointer.

=item Math::RiceMath::Orbit::Error::Panic

The Rust core reports a panic.

=item Math::RiceMath::Orbit::Error::UnknownError

The C status has no known kind.

=item Math::RiceMath::Orbit::Error::LibraryNotFound

The native library is not found. The message names C<<< RICEMATH_ORBIT_LIB >>>,
the platform file name, and the release archives.

=back

Each error object has these methods: C<<< status >>>, C<<< kind >>>, C<<< kind_name >>>,
C<<< field >>>, C<<< reason >>>, C<<< position >>> (the zero-based argument, or undef) and, when
the C detail sets them, C<<< expected >>>, C<<< found >>>, C<<< index >>>, C<<< expected_value >>>
and C<<< found_value >>>. The object prints as C<<< kind_name: field: reason >>>.

    my $done = eval { eccentric_from_true( 1.0, 1.0 ); 1 };
    if ( !$done && ref $@ && $@->isa('Math::RiceMath::Orbit::Error') ) {
        printf "%s (field %s)\n", $@->kind_name, $@->field;
    }

Set C<<< RICEMATH_ORBIT_LIB >>> to an existing native library file to override
discovery. An invalid override fails at once. Without an override, discovery
checks optional L<Alien::RiceMath>, installed share directories, optional
L<FFI::CheckLib>, system paths, and then the repository release build.

=head1 NUMBER TYPES AND ACCURACY

Double precision (C<<< name >>>): a Perl number is a 64-bit float. The result has
about 15 to 16 digits.

Single precision (C<<< name_f32 >>>): the module passes the arguments as 32-bit
floats. The result has about 7 digits. Perl shows it as a 64-bit number, so
print it with C<<< %.6g >>>.

All numbers of one call have the same precision. Integer arguments
(C<<< direction >>>, C<<< revs >>>, C<<< right_branch >>>) are whole numbers in both cases.

The Rust library was compared with a reference that has 60 digits. The largest
error was 49.92 times the rounding step of the number type for double
precision and 4.562 times for single precision. Each value has its own bound.
This is not one limit for all inputs. The Perl module passes the numbers of
the C library through, so it gives the same values.

=head1 SEE ALSO

L<Math::RiceMath::Orbit::Error>, L<Math::RiceMath::Orbit::FFI>, L<Math::RiceMath>,
L<https://github.com/ricemath/ricemath-orbit/blob/HEAD/docs/perl.md>,
L<https://ricemath.com/>

=head1 SUPPORT

Report problems at L<https://github.com/ricemath/ricemath-orbit/issues>.
Read this document at L<https://metacpan.org/pod/Math::RiceMath::Orbit>.

=head1 AUTHOR

Kevin J. Rice E<lt>info@ricemath.comE<gt>

=head1 COPYRIGHT AND LICENSE

Copyright (c) Kevin J. Rice. All rights reserved.

This library is released under the terms MIT OR Apache-2.0.
See L<https://justanyone.com>.

=cut
