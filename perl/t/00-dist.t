package main;

use 5.020;
use strict;
use warnings;

use Carp       qw(croak);
use Cwd        qw(abs_path);
use File::Find qw(find);
use File::Spec;
use FindBin qw($Bin);

# Load at runtime so perl -c also works without the optional test dependency.
require Test2::V0;
Test2::V0->import();

my $dist          = abs_path( File::Spec->catdir( $Bin, '..' ) );
my $manifest_path = File::Spec->catfile( $dist, 'MANIFEST' );
open my $manifest, '<', $manifest_path or croak "Cannot open $manifest_path: $!";
my @listed = <$manifest>;
chomp @listed;
close $manifest or croak "Cannot close $manifest_path: $!";

my @files;
find(
    {   no_chdir => 1,
        wanted   => sub {
            return if !-f $File::Find::name;
            push @files, File::Spec->abs2rel( $File::Find::name, $dist );
        },
    },
    $dist
);
is( [ sort @listed ], [ sort @files ], 'MANIFEST lists every dist file exactly once' );
for my $file (@listed) {
    ok( -f File::Spec->catfile( $dist, $file ), "MANIFEST entry exists: $file" );
}

require Math::RiceMath::Orbit;
pass('Math::RiceMath::Orbit loads');

my $cargo_path = File::Spec->catfile( $dist, '..', 'Cargo.toml' );
open my $cargo, '<', $cargo_path or croak "Cannot open $cargo_path: $!";
my $version;
while ( my $line = <$cargo> ) {
    if ( $line =~ /\A version \s* = \s* " ([^"]+) " /xms ) {
        $version = $1;
        last;
    }
}
close $cargo or croak "Cannot close $cargo_path: $!";
ok( defined $version, 'Cargo.toml declares a version' );
is( $Math::RiceMath::Orbit::VERSION, $version, 'Perl and Cargo versions match' );
is( [ sort @Math::RiceMath::Orbit::EXPORT_OK ],
    [   sort
            qw(true_from_eccentric true_from_eccentric_f32 eccentric_from_true eccentric_from_true_f32 mean_from_eccentric mean_from_eccentric_f32 true_from_hyperbolic true_from_hyperbolic_f32 hyperbolic_from_true hyperbolic_from_true_f32 mean_from_hyperbolic mean_from_hyperbolic_f32 j2_rates j2_rates_f32 sun_synchronous_inclination sun_synchronous_inclination_f32 nodal_period nodal_period_f32 apsidal_period apsidal_period_f32 sun_synchronous_semi_major_axis sun_synchronous_semi_major_axis_f32 eccentric_from_mean eccentric_from_mean_f32 hyperbolic_from_mean hyperbolic_from_mean_f32 true_from_parabolic_mean true_from_parabolic_mean_f32 parabolic_mean_from_true parabolic_mean_from_true_f32 true_from_mean true_from_mean_f32 time_of_flight time_of_flight_f32 true_at_time true_at_time_f32 hohmann hohmann_f32 bielliptic bielliptic_f32 plane_change plane_change_f32 combined_plane_change combined_plane_change_f32 departure_delta_v departure_delta_v_f32 phasing phasing_f32 rendezvous_phase_angle rendezvous_phase_angle_f32 stumpff_c2 stumpff_c2_f32 stumpff_c3 stumpff_c3_f32)
    ],
    'Exactly the 54 part-2 names are exported'
);

done_testing();

1;
