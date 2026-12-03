package Math::RiceMath::Sequences::Fibonacci;

use strict;
use warnings;
use Exporter 'import';
use Math::BigInt;
use Math::RiceMath::Sequences::Elementary ();
our $VERSION   = '0.1.0';
our @EXPORT_OK = qw(fibonacci lucas fibonacci_into fibonacci_index);

sub _term {
    my ( $n, $first ) = @_;
    $n = Math::RiceMath::Sequences::Elementary::_arg( $n, 'n', 32 )->numify;
    my ( $a, $b ) = ( Math::BigInt->new($first), Math::BigInt->bone );
    return $a->bstr if !$n;
    for ( my $i = 1; $i < $n; $i++ ) {
        ( $a, $b ) = ( $b, Math::RiceMath::Sequences::Elementary::_fit( $a->copy->badd($b) ) );
    }
    return $b->bstr;
}
sub fibonacci { my ($n) = @_; return _term( $n, 0 ) }
sub lucas     { my ($n) = @_; return _term( $n, 2 ) }

sub fibonacci_into {
    my ($out) = @_;
    my ( $a, $b ) = ( Math::BigInt->bzero, Math::BigInt->bone );
    for my $slot ( @{$out} ) {
        $slot = Math::RiceMath::Sequences::Elementary::_fit($a)->bstr;
        ( $a, $b ) = ( $b, $a->copy->badd($b) );
    }
    return;
}

sub fibonacci_index {
    my ($x) = @_;
    $x = Math::RiceMath::Sequences::Elementary::_arg( $x, 'x', 128 );
    my ( $a, $b, $n ) = ( Math::BigInt->bzero, Math::BigInt->bone, 0 );
    while ( $a->bcmp($x) <= 0 ) {
        return $n if $a->bcmp($x) == 0;
        ( $a, $b ) = ( $b, $a->copy->badd($b) );
        $n++;
    }
    return;
}
1;

__END__

=head1 NAME

Math::RiceMath::Sequences::Fibonacci - exact Fibonacci and Lucas numbers

=head1 FUNCTIONS

C<fibonacci(n)> and C<lucas(n)> take u32 indices and return exact decimal
strings, starting at (0, 1) and (2, 1) respectively. C<fibonacci_into(out)>
fills an array reference from F(0); an empty array succeeds. A term above
2**128-1 throws C<Overflow>. C<fibonacci_index(x)> takes a u128 value and
returns its first index, or undef for a nonmember; one has index one.
Out of range arguments throw C<InvalidInput>.

=head1 LICENSE

MIT OR Apache-2.0

=cut
