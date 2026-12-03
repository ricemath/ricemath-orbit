package Math::RiceMath::Orbit::Error;
use 5.020;
use strict;
use warnings;
use Carp qw(croak);
use overload q{""} => 'message', fallback => 1;
my @classes = qw(Ok InvalidInput NoValue NoConvergence NullPointer Panic UnknownError);
my @kinds   = qw(ok invalid_input no_value no_convergence null_pointer panic unknown_error);

sub new {
    my ( $class, %values ) = @_;
    return bless \%values, $class;
}

sub throw {
    my ( $class, $detail ) = @_;
    my $status = $detail->code;
    my $kind   = $status & 255;
    my %values = (
        status    => $status,
        kind      => $kind,
        kind_name => $kinds[$kind],
        field     => $detail->field,
        reason    => $detail->reason,
        position  => $status >= 256 ? int( $status / 256 ) - 1 : undef
    );
    for my $name (qw(field reason)) {
        $values{$name} =~ s/\x00.*\z//xms;
    }
    my $bit = 1;
    for my $name (qw(expected found index expected_value found_value)) {
        $values{$name} = $detail->$name() if $detail->set & $bit;
        $bit *= 2;
    }
    my $type = __PACKAGE__ . '::' . ( $classes[$kind] // 'UnknownError' );
    croak $type->new(%values);
}

sub message {
    my ($self) = @_;
    return $self->{message} // join ': ',
        grep { defined && length } @{$self}{qw(kind_name field reason)};
}
{
    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Generate accessors and inheritance from fixed names.
    no strict 'refs';
    for my $name (
        qw(status kind kind_name field reason position expected found index expected_value found_value)
        )
    {
        *{ __PACKAGE__ . '::' . $name } = sub { return $_[0]->{$name}; };
    }
    for my $name ( @classes, 'LibraryNotFound' ) {
        @{ __PACKAGE__ . '::' . $name . '::ISA' } = (__PACKAGE__);
    }
}
1;
__END__

=head1 NAME

Math::RiceMath::Orbit::Error - Structured C library failures

=head1 DESCRIPTION

Errors stringify to their message. Accessors: status, kind, kind_name, field,
reason, position (undef for kind-only codes), expected, found, index,
expected_value and found_value (undef unless set marks them valid).
Subclasses: InvalidInput, NoValue, NoConvergence, NullPointer, Panic,
UnknownError, LibraryNotFound. C<throw> takes a C detail; C<new> takes named fields.

=cut
