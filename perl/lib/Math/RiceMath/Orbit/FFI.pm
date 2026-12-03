package Math::RiceMath::Orbit::FFI;
use 5.020;
use strict;
use warnings;
use Carp           qw(croak);
use File::Basename qw(dirname);
use File::Spec;
use FFI::Platypus 2.00;
use FFI::Platypus::Record;
use Math::RiceMath::Orbit::Error;
{
    ## no critic (Modules::ProhibitMultiplePackages) -- C record classes belong to this internal loader.
    package Math::RiceMath::Orbit::FFI::Detail;
    FFI::Platypus::Record::record_layout_1(
        'sint32'      => 'code',
        'uint32'      => 'set',
        'uint64'      => 'expected',
        'uint64'      => 'found',
        'uint64'      => 'index',
        'double'      => 'expected_value',
        'double'      => 'found_value',
        'string(32)'  => 'field',
        'string(128)' => 'reason'
    );
}
{
    ## no critic (Modules::ProhibitMultiplePackages) -- C record classes belong to this internal loader.
    package Math::RiceMath::Orbit::FFI::Hohmann;
    FFI::Platypus::Record::record_layout_1( map { ( 'double' => $_ ) } qw(dv1 dv2 tof) );
}
{
    ## no critic (Modules::ProhibitMultiplePackages) -- C record classes belong to this internal loader.
    package Math::RiceMath::Orbit::FFI::HohmannF32;
    FFI::Platypus::Record::record_layout_1( map { ( 'float' => $_ ) } qw(dv1 dv2 tof) );
}
{
    ## no critic (Modules::ProhibitMultiplePackages) -- C record classes belong to this internal loader.
    package Math::RiceMath::Orbit::FFI::Bielliptic;
    FFI::Platypus::Record::record_layout_1( map { ( 'double' => $_ ) } qw(dv1 dv2 dv3 tof) );
}
{
    ## no critic (Modules::ProhibitMultiplePackages) -- C record classes belong to this internal loader.
    package Math::RiceMath::Orbit::FFI::BiellipticF32;
    FFI::Platypus::Record::record_layout_1( map { ( 'float' => $_ ) } qw(dv1 dv2 dv3 tof) );
}
{
    ## no critic (Modules::ProhibitMultiplePackages) -- C record classes belong to this internal loader.
    package Math::RiceMath::Orbit::FFI::Rates;
    FFI::Platypus::Record::record_layout_1( map { ( 'double' => $_ ) }
            qw(raan_dot argp_dot mean_anomaly_dot) );
}
{
    ## no critic (Modules::ProhibitMultiplePackages) -- C record classes belong to this internal loader.
    package Math::RiceMath::Orbit::FFI::RatesF32;
    FFI::Platypus::Record::record_layout_1( map { ( 'float' => $_ ) }
            qw(raan_dot argp_dot mean_anomaly_dot) );
}
my $ffi;
my @calls;
END { @calls = (); undef $ffi; }

sub instance {
    return $ffi if $ffi;
    my $root    = File::Spec->rel2abs( File::Spec->catdir( dirname(__FILE__), ('..') x 5 ) );
    my $default = File::Spec->catfile( $root, 'target', 'release',
        'libricemath_orbit_capi.' . ( $^O eq 'darwin' ? 'dylib' : 'so' ) );
    my $path = $ENV{RICEMATH_ORBIT_LIB} // $default;
    croak Math::RiceMath::Orbit::Error::LibraryNotFound->new( message =>
            "Cannot find RiceMath library: RICEMATH_ORBIT_LIB ($path); repository default ($default)"
    ) if !-f $path;
    $ffi = FFI::Platypus->new( api => 2, lib => $path );
    return $ffi;
}
## no critic (Subroutines::ProhibitManyArgs) -- Internal factory matches the function table metadata.
sub wrapper {
    my ( $class, $cname, $args, $single, $layout, $fields ) = @_;
    my $type     = $single ? 'float' : 'double';
    my @types    = map { $_ eq 'revs' ? 'uint32' : $type } @{$args};
    my $result   = $layout ? __PACKAGE__ . '::' . $layout . ( $single ? 'F32' : q{} ) : undef;
    my $out_type = $layout ? "record($result)*"                                       : "$type*";
    my $call
        = instance()
        ->function(
        $cname => [ @types, $out_type, 'record(Math::RiceMath::Orbit::FFI::Detail)*' ] =>
            'sint32' );
    push @calls, $call;
    my $slot = $#calls;
    undef $call;
    return sub {
        croak Math::RiceMath::Orbit::Error::InvalidInput->new( message => 'Wrong argument count' )
            if @_ != @{$args};
        my $detail = Math::RiceMath::Orbit::FFI::Detail->new;
        my $out    = $layout ? $result->new : 0;
        my $status = $calls[$slot]->call( @_, $layout ? $out : \$out, $detail );
        Math::RiceMath::Orbit::Error->throw($detail) if $status;
        return $layout ? { map { $_ => $out->$_() } @{$fields} } : $out;
    };
}
1;
__END__

=head1 NAME

Math::RiceMath::Orbit::FFI - Internal Platypus loader and C records

=head1 DESCRIPTION

Loads RICEMATH_ORBIT_LIB, or the repository target/release shared library.
Uses caller-owned output and error records for every invocation. Internal API.

=cut
