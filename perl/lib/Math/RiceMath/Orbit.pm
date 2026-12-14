package Math::RiceMath::Orbit;
use 5.020;
use strict;
use warnings;
use Exporter qw(import);
our $VERSION = 'v0.1.1';
our @EXPORT_OK;
require Math::RiceMath::Orbit::FFI;
use Carp           qw(croak);
use File::Basename qw(dirname);
use File::Spec;

sub _library_names {
    my ($platform) = @_;
    return qw(ricemath_orbit_capi.dll libricemath_orbit_capi.dll) if $platform eq 'MSWin32';
    return ('libricemath_orbit_capi.dylib')                       if $platform eq 'darwin';
    return ('libricemath_orbit_capi.so');
}

sub _scan_library {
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

sub _alien_library {
    my $paths = eval { require Alien::RiceMath; Alien::RiceMath->dynamic_libs() };
    return if !$paths;
    for my $path ( ref $paths eq 'ARRAY' ? @{$paths} : ($paths) ) {
        return $path if defined $path && -f $path;
    }
    return;
}

sub _system_library {
    my $path = eval {
        require FFI::CheckLib;
        FFI::CheckLib::find_lib( lib => 'ricemath_orbit_capi' );
    };
    return $path if defined $path && -f $path;
    return;
}

sub _find_library {
    my @names    = _library_names($^O);
    my $root     = File::Spec->rel2abs( File::Spec->catdir( dirname(__FILE__), ('..') x 4 ) );
    my $default  = File::Spec->catdir( $root, 'target', 'release' );
    my $override = $ENV{RICEMATH_ORBIT_LIB};
    if ( !defined $override || !length $override ) {
        my $path = _alien_library();
        return $path if defined $path;
        $path = _scan_library( \@names,
            map { File::Spec->catdir( $_, 'auto', 'share', 'dist', 'Math-RiceMath-Orbit' ) }
            grep { !ref } @INC );
        return $path if defined $path;
        $path = _system_library();
        return $path if defined $path;
        my @variables = $^O eq 'MSWin32' ? ('PATH') : qw(LD_LIBRARY_PATH DYLD_LIBRARY_PATH);
        my $separator = $^O eq 'MSWin32' ? qr/;/xms : qr/:/xms;
        my @dirs      = map { split $separator, $ENV{$_} // q{} } @variables;
        $path = _scan_library( \@names, @dirs, '/usr/local/lib', '/usr/lib',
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
    propagate_j2_secular     => [qw(Classical)],
    propagate                => [qw(State)],
    lambert_min_energy       => [qw(Pair)],
    lambert_multi            => [qw(Lambert)],
    lambert                  => [qw(Lambert)],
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
    j2_rates                 => [ 'Rates',      qw(raan_dot argp_dot mean_anomaly_dot) ]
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
);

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

Math::RiceMath::Orbit - Perl bindings for RiceMath orbital mechanics

=head1 SYNOPSIS

    use Math::RiceMath::Orbit qw(hohmann);
    my $transfer = hohmann(7000, 8000, 398600);

Arguments are positional, angles are radians, and units must be consistent.
_f32 twins round to float32. Results are scalars except hohmann/phasing
{dv1,dv2,tof}, bielliptic {dv1,dv2,dv3,tof}, j2_rates
{raan_dot,argp_dot,mean_anomaly_dot}. All names are optional exports.

Vectors are array references of exactly three numbers. State inputs and outputs
are hashes {r => [x,y,z], v => [vx,vy,vz]}; Lambert results use {v1,v2}.
Classical hashes have p,e,i,raan,argp,nu; equinoctial hashes have p,f,g,h,k,l;
Delaunay hashes have big_l,big_g,big_h,l,g,h. Minimum-energy results have axis,time.
Vector results are array references. Direction is 0 (prograde) or 1 (retrograde);
right_branch is 0 or 1; revs is an unsigned revolution count. Inputs are copied.

=head1 FUNCTIONS

=over 4

=item true_from_eccentric(eccentric_anomaly, e), true_from_eccentric_f32(eccentric_anomaly, e)

=item eccentric_from_true(true_anomaly, e), eccentric_from_true_f32(true_anomaly, e)

=item mean_from_eccentric(eccentric_anomaly, e), mean_from_eccentric_f32(eccentric_anomaly, e)

=item true_from_hyperbolic(hyperbolic_anomaly, e), true_from_hyperbolic_f32(hyperbolic_anomaly, e)

=item hyperbolic_from_true(true_anomaly, e), hyperbolic_from_true_f32(true_anomaly, e)

=item mean_from_hyperbolic(hyperbolic_anomaly, e), mean_from_hyperbolic_f32(hyperbolic_anomaly, e)

=item j2_rates(a, e, i, mu, j2, r_eq), j2_rates_f32(a, e, i, mu, j2, r_eq)

=item sun_synchronous_inclination(a, e, raan_dot, mu, j2, r_eq), sun_synchronous_inclination_f32(a, e, raan_dot, mu, j2, r_eq)

=item nodal_period(a, e, i, mu, j2, r_eq), nodal_period_f32(a, e, i, mu, j2, r_eq)

=item apsidal_period(a, e, i, mu, j2, r_eq), apsidal_period_f32(a, e, i, mu, j2, r_eq)

=item sun_synchronous_semi_major_axis(e, i, raan_dot, mu, j2, r_eq), sun_synchronous_semi_major_axis_f32(e, i, raan_dot, mu, j2, r_eq)

=item eccentric_from_mean(mean_anomaly, e), eccentric_from_mean_f32(mean_anomaly, e)

=item hyperbolic_from_mean(mean_anomaly, e), hyperbolic_from_mean_f32(mean_anomaly, e)

=item true_from_parabolic_mean(mean_anomaly), true_from_parabolic_mean_f32(mean_anomaly)

=item parabolic_mean_from_true(true_anomaly), parabolic_mean_from_true_f32(true_anomaly)

=item true_from_mean(mean_anomaly, e), true_from_mean_f32(mean_anomaly, e)

=item time_of_flight(p, e, nu1, nu2, mu), time_of_flight_f32(p, e, nu1, nu2, mu)

=item true_at_time(p, e, nu0, dt, mu), true_at_time_f32(p, e, nu0, dt, mu)

=item hohmann(r1, r2, mu), hohmann_f32(r1, r2, mu)

=item bielliptic(r1, rb, r2, mu), bielliptic_f32(r1, rb, r2, mu)

=item plane_change(v, angle), plane_change_f32(v, angle)

=item combined_plane_change(v1, v2, angle), combined_plane_change_f32(v1, v2, angle)

=item departure_delta_v(r, v_inf, mu), departure_delta_v_f32(r, v_inf, mu)

=item phasing(r, phase, revs, mu), phasing_f32(r, phase, revs, mu)

=item rendezvous_phase_angle(r1, r2, mu), rendezvous_phase_angle_f32(r1, r2, mu)

=item stumpff_c2(psi), stumpff_c2_f32(psi)

=item stumpff_c3(psi), stumpff_c3_f32(psi)

=item add(a, b), add_f32(a, b)

=item sub(a, b), sub_f32(a, b)

=item scale(s, a), scale_f32(s, a)

=item dot(a, b), dot_f32(a, b)

=item cross(a, b), cross_f32(a, b)

=item norm(a), norm_f32(a)

=item classical_to_state(elements, mu), classical_to_state_f32(elements, mu)

=item state_to_classical(state, mu), state_to_classical_f32(state, mu)

=item classical_to_delaunay(elements, mu), classical_to_delaunay_f32(elements, mu)

=item delaunay_to_classical(d, mu), delaunay_to_classical_f32(d, mu)

=item flight_path_angle(e, nu), flight_path_angle_f32(e, nu)

=item radius_at_true(p, e, nu), radius_at_true_f32(p, e, nu)

=item speed_at_true(p, e, nu, mu), speed_at_true_f32(p, e, nu, mu)

=item true_at_radius(p, e, r), true_at_radius_f32(p, e, r)

=item equinoctial_to_state(elements, mu), equinoctial_to_state_f32(elements, mu)

=item state_to_equinoctial(state, mu), state_to_equinoctial_f32(state, mu)

=item classical_to_equinoctial(elements), classical_to_equinoctial_f32(elements)

=item equinoctial_to_classical(elements), equinoctial_to_classical_f32(elements)

=item mean_longitude_from_true(f, g, true_longitude), mean_longitude_from_true_f32(f, g, true_longitude)

=item eccentric_longitude_from_mean(f, g, mean_longitude), eccentric_longitude_from_mean_f32(f, g, mean_longitude)

=item true_longitude_from_mean(f, g, mean_longitude), true_longitude_from_mean_f32(f, g, mean_longitude)

=item lambert(r1, r2, tof, mu, direction), lambert_f32(r1, r2, tof, mu, direction)

=item lambert_multi(r1, r2, tof, mu, direction, revs, right_branch), lambert_multi_f32(r1, r2, tof, mu, direction, revs, right_branch)

=item lambert_min_energy(r1, r2, mu, direction), lambert_min_energy_f32(r1, r2, mu, direction)

=item lambert_parabolic_time(r1, r2, mu, direction), lambert_parabolic_time_f32(r1, r2, mu, direction)

=item universal_anomaly(r0, rv0, alpha, dt, mu), universal_anomaly_f32(r0, rv0, alpha, dt, mu)

=item propagate(state, dt, mu), propagate_f32(state, dt, mu)

=item propagate_j2_secular(elements, dt, mu, j2, r_eq), propagate_j2_secular_f32(elements, dt, mu, j2, r_eq)

=back

=head1 ERRORS

Nonzero status throws a Math::RiceMath::Orbit::Error subclass: InvalidInput,
NoValue, NoConvergence, NullPointer, Panic or UnknownError. Accessors expose C
status, kind, kind_name, field, reason, position and valid numeric details.
LibraryNotFound names RICEMATH_ORBIT_LIB, the platform filename, and the release archives.
Set RICEMATH_ORBIT_LIB to an existing native library file to override discovery.
An invalid override fails immediately. Without an override, discovery checks optional
Alien::RiceMath, installed share directories, optional FFI::CheckLib, system paths,
and then the repository release build. Neither optional module is required.
Download native archives from L<https://github.com/ricemath/ricemath-orbit/releases>.

=cut
