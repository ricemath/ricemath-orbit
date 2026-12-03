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
is( $Math::RiceMath::Orbit::VERSION,    $version, 'Perl and Cargo versions match' );
is( \@Math::RiceMath::Orbit::EXPORT_OK, [],       'Initial export list is empty' );

done_testing();

1;
