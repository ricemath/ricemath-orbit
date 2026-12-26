package main;
use 5.020;
use strict;
use warnings;
use Carp    qw(croak);
use Cwd     qw(abs_path);
use FindBin qw($Bin);
use lib "$Bin/../lib";

# Load at runtime so perl -c works without the optional test dependency.
require Test2::V0;
Test2::V0->import();
require Math::RiceMath::Orbit::Measured;

my $m = 'Math::RiceMath::Orbit::Measured';

# Given plain numbers, when records are looked for, then none are found.
ok( !$m->can('any_measured')->( [ 1, '2.5', -3e-2 ], [ undef, undef, undef ] ), 'plain numbers' );
ok( !$m->can('any_measured')->( [ { p => 1, e => 0 } ], ['Classical'] ), 'plain hash' );
ok( $m->can('any_measured')->( [ 1, { value => 1, std_dev => 0.1 } ], [ undef, undef ] ),
    'record found' );
ok( $m->can('any_measured')->( [ { p => { value => 1, std_dev => 0 } } ], ['Classical'] ),
    'record inside a hash found' );

# Given mixed arguments, when flattened, then the plain order is kept and exact inputs have zero deviation.
my ( $v, $d, $l, $revs ) = $m->can('flatten')->(
    [ 7000, { value => 42164, std_dev => 2 }, 3 ],
    [qw(r phase revs)],
    [ undef, undef, undef ],
    [ undef, undef, undef ]
);
is( $v,    [ 7000, 42164 ], 'values in order' );
is( $d,    [ 0, 2 ],        'deviations in order' );
is( $l,    [qw(r phase)],   'labels' );
is( $revs, 3,               'revs stays exact' );

# Given a record inside a hash argument, when flattened, then fields follow the field list.
( $v, $d, $l ) = $m->can('flatten')->(
    [ { p => 1, e => { value => 0.5, std_dev => 0.01 } } ],
    ['elements'], ['Classical'], [ [qw(p e)] ]
);
is( $v, [ 1, 0.5 ],                  'record field values' );
is( $l, [qw(elements.p elements.e)], 'record field labels' );

# Given bad records, when flattened, then InvalidInput names the problem.
my $inf = 9**9**9;
for my $case (
    [ -1,          'std_dev' ],
    [ $inf,        'std_dev' ],
    [ $inf - $inf, 'std_dev' ],
    [ undef,       'std_dev' ]
    )
{
    my $err = dies(
        sub {
            $m->can('flatten')
                ->( [ { value => 1, std_dev => $case->[0] } ], ['x'], [undef], [undef] );
        }
    );
    isa_ok( $err, ['Math::RiceMath::Orbit::Error::InvalidInput'] );
    like( "$err", qr/$case->[1]/xms, 'names std_dev' );
}
my $err = dies(
    sub {
        $m->can('flatten')->( [ bless {}, 'Math::RiceMath::Uncertain' ], ['x'], [undef], [undef] );
    }
);
isa_ok( $err, ['Math::RiceMath::Orbit::Error::InvalidInput'] );
like( "$err", qr/correlation/xms, 'explains the correlation loss' );

# Given a raw result, when shaped, then unavailable outputs are undef with a reason and near_limit warns.
my $group = sub { return { a => $_[0]->[0], b => $_[0]->[1] } };
my %raw   = (
    value    => [ 1,   2 ],
    std_dev  => [ 0.1, 0.2 ],
    note     => [ 0,   2 ],
    gradient => [ 1,   2, 3, 4 ],
);
my $out = $m->can('result')->( 'f', \%raw, [qw(x y)], [qw(a b)], $group );
is( $out->{value},    { a => 1,   b => undef }, 'unavailable value is undef' );
is( $out->{std_dev},  { a => 0.1, b => undef }, 'unavailable std_dev is undef' );
is( $out->{gradient}, { a => [ 1, 2 ], b => undef }, 'gradient rows' );
like( $out->{unavailable}{b}, qr/unavailable/xms, 'reason map' );

%raw = (
    %raw,
    value    => [ 1,           2 ],
    std_dev  => [ 0.1,         0.2 ],
    note     => [ 1 + 256 * 2, 0 ],
    gradient => [ 1,           2, 3, 4 ]
);
my @warnings;
{
    local $SIG{__WARN__} = sub { push @warnings, @_ };
    $out = $m->can('result')->( 'f', \%raw, [qw(x y)], [qw(a b)], $group );
}
is( $out->{near_limit}, { a => 'y' }, 'near_limit names the input' );
like( $warnings[0], qr/near_limit.*\by\b/xms, 'carp warning names the input' );

%raw = ( %raw, note => [ 2, 2 ] );
isa_ok(
    dies( sub { $m->can('result')->( 'f', \%raw, [qw(x y)], [qw(a b)], $group ) } ),
    ['Math::RiceMath::Orbit::Error::NoValue'],
    'no output left'
);

# Given the page, when read, then the plain part omits uncertainty and the later section follows it.
my $doc = abs_path("$Bin/../../docs/perl.md");
SKIP: {
    skip( 'repository checkout required', 4 ) if !defined $doc || !-f $doc;
    open my $fh, '<', $doc or croak "Cannot open $doc: $!";
    my $text = do { local $/ = undef; <$fh> };
    close $fh or croak "Cannot close $doc: $!";
    my $at = index $text, "\n## Measured inputs\n";
    ok( $at > 0, 'measured section exists' );
    my $plain_end = index $text, "\n## Functions\n";
    unlike( substr( $text, 0, $plain_end > 0 ? $plain_end : $at ),
        qr/std_dev|uncertain/ixms, 'plain part omits uncertainty' );
    like( substr( $text, $at ), qr/independent/ixms,         'independence stated' );
    like( substr( $text, $at ), qr/g\[i\]\s*\*\s*g\[j\]/xms, 'correlated gradient usage' );
}
done_testing();
1;
