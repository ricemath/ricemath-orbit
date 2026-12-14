package main;

use 5.020;
use strict;
use warnings;

use Carp qw(croak);
use CPAN::Meta;
use CPAN::Meta::Validator;
use Archive::Tar;
use Cwd        qw(abs_path getcwd);
use File::Copy qw(copy);
use File::Find qw(find);
use File::Path qw(make_path);
use File::Spec;
use File::Temp qw(tempdir);
use FindBin    qw($Bin);

# Load at runtime so perl -c also works without the optional test dependency.
require Test2::V0;
Test2::V0->import();
plan( skip_all => 'repository checkout required' ) if !-e "$Bin/../../.git";

my $dist = abs_path( File::Spec->catdir( $Bin, '..' ) );

sub have_make {
    for my $dir ( File::Spec->path() ) {
        return 1 if -x File::Spec->catfile( $dir, 'make' );
    }
    return 0;
}

SKIP: {
    skip( 'make is not installed', 1 ) if !have_make();

    # Given a copy of perl/ outside the tree, when the dist steps run, then each succeeds.
    my $scratch = tempdir( 'ricemath-perl-dist-XXXXXX', TMPDIR => 1, CLEANUP => 1 );
    my $copy    = File::Spec->catdir( $scratch, 'perl' );
    find(
        {   no_chdir => 1,
            wanted   => sub {
                my $relative = File::Spec->abs2rel( $File::Find::name, $dist );
                my $target   = File::Spec->catfile( $copy, $relative );
                if ( -d $File::Find::name ) {
                    make_path($target);
                    return;
                }
                copy( $File::Find::name, $target ) or croak "Cannot copy $relative: $!";
            },
        },
        $dist
    );
    my $here = getcwd();
    chdir $copy or croak "Cannot enter $copy: $!";
    my @steps = ( [ $^X, 'Makefile.PL' ], [ 'make', 'distcheck' ], [ 'make', 'dist' ] );
    for my $step (@steps) {
        open my $saved, '>&', \*STDOUT              or croak "Cannot save STDOUT: $!";
        open STDOUT,    '>',  File::Spec->devnull() or croak "Cannot silence STDOUT: $!";
        my $status = system @{$step};
        open STDOUT, '>&', $saved or croak "Cannot restore STDOUT: $!";
        close $saved or croak "Cannot close saved STDOUT: $!";
        is( $status, 0, join q{ }, 'dist step works:', map { $_ eq $^X ? 'perl' : $_ } @{$step} );
    }

    # Given generated metadata, when validated, then CPAN schema 2 and release fields hold.
    my $archive
        = Archive::Tar->new( File::Spec->catfile( $copy, 'Math-RiceMath-Orbit-v0.1.1.tar.gz' ) );
    my $meta = CPAN::Meta->load_json_string(
        $archive->get_content('Math-RiceMath-Orbit-v0.1.1/META.json') );
    my $data      = $meta->as_struct();
    my $validator = CPAN::Meta::Validator->new($data);
    ok( $validator->is_valid(), 'META.json validates' );
    is( $data->{'meta-spec'}{version},  2, 'meta-spec version 2' );
    is( $data->{author},                ['Kevin J. Rice <info@ricemath.com>'], 'author metadata' );
    my %licenses = map { $_ => 1 } @{ $data->{license} };
    is( [ sort keys %licenses ], [qw(apache_2_0 mit)], 'dual license metadata' );
    my $url = 'https://github.com/ricemath/ricemath-orbit';
    is( $data->{resources}{homepage}, "$url/blob/HEAD/docs/perl.md", 'homepage' );
    is( $data->{resources}{repository},
        { type => 'git', url => "$url.git", web => $url }, 'repository' );
    is( $data->{resources}{bugtracker}{web}, "$url/issues", 'bugtracker' );

    # Given the tarball outside the repository, when tested, then its tests pass.
    my $unpack = tempdir( 'ricemath-perl-test-XXXXXX', TMPDIR => 1, CLEANUP => 1 );
    chdir $unpack                      or croak "Cannot enter $unpack: $!";
    $archive->extract()                or croak 'Cannot extract distribution';
    chdir 'Math-RiceMath-Orbit-v0.1.1' or croak "Cannot enter distribution: $!";
    local $ENV{RICEMATH_ORBIT_RESULTS} = undef;
    is( system( $^X, 'Makefile.PL' ), 0, 'standalone configuration' );
    is( system('make test'),          0, 'standalone tests' );
    chdir $here or croak "Cannot return to $here: $!";
}

done_testing();

1;
