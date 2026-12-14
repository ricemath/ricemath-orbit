package main;
use 5.020;
use strict;
use warnings;
use File::Spec;
use File::Temp qw(tempdir);
use Carp       qw(croak);
use version    ();
require Test2::V0;
Test2::V0->import();
require Math::RiceMath::Orbit;

# Given the release, when parsed, then its version uses strict CPAN syntax.
ok( version::is_strict($Math::RiceMath::Orbit::VERSION), 'strict version' );
is( $Math::RiceMath::Orbit::VERSION, 'v0.1.1', 'release version' );

# Given a platform, when filenames are requested, then native suffixes are used.
is( [ Math::RiceMath::Orbit::_library_names('MSWin32') ],
    [qw(ricemath_orbit_capi.dll libricemath_orbit_capi.dll)],
    'Windows names'
);
is( [ Math::RiceMath::Orbit::_library_names('darwin') ],
    ['libricemath_orbit_capi.dylib'],
    'macOS name'
);
is( [ Math::RiceMath::Orbit::_library_names('linux') ],
    ['libricemath_orbit_capi.so'],
    'Linux name'
);

my $temp    = tempdir( CLEANUP => 1 );
my $missing = File::Spec->catfile( $temp, 'missing' );
{
    local $ENV{RICEMATH_ORBIT_LIB} = $missing;
    my $error = dies( sub { Math::RiceMath::Orbit::_find_library() } );
    isa_ok( $error, ['Math::RiceMath::Orbit::Error::LibraryNotFound'] );
    like( "$error", qr/RICEMATH_ORBIT_LIB/xms, 'override is named' );
    like(
        "$error",
        qr{https://github[.]com/ricemath/ricemath-orbit/releases}xms,
        'release archives are named'
    );
}
my $fake = File::Spec->catfile( $temp, 'native' );
open my $file, '>', $fake or croak "Cannot create $fake: $!";
close $file or croak "Cannot close $fake: $!";
{
    local $ENV{RICEMATH_ORBIT_LIB} = $fake;
    is( Math::RiceMath::Orbit::_find_library(), $fake, 'existing override wins' );
}

# Given a native installation, when public calls run, then exact identities hold.
my $path = eval { Math::RiceMath::Orbit::_find_library() };
SKIP: {
    if ( !$path ) {
        note("Native library unavailable: $@");
        skip( 'native library is not installed', 3 );
    }
    is( Math::RiceMath::Orbit::stumpff_c2(0),               0.5, 'c2 at zero' );
    is( Math::RiceMath::Orbit::eccentric_from_mean( 0, 0 ), 0,   'circular origin' );
    is( Math::RiceMath::Orbit::norm( [ 3, 4, 0 ] ),         5,   'vector norm' );
}
done_testing();
1;
