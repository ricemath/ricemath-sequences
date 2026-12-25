package Math::RiceMath::Sequences::NamedNumbers;

use strict;
use warnings;
use Exporter 'import';
use Math::BigInt;
use Math::RiceMath::Sequences::Error ();
use Math::RiceMath::Sequences::Uint  ();

our $VERSION   = 'v0.1.2';
our @EXPORT_OK = qw(motzkin schroeder_large schroeder_small zigzag bernoulli genocchi);

my $NAMED_MAX = 200;    # above this index the result needs more than 128 bits
my $REASON    = 'the number does not fit the output type';
my $U128      = Math::RiceMath::Sequences::Uint->u128;
my $U64       = Math::RiceMath::Sequences::Uint->u64;
my $LIMIT     = Math::BigInt->bone->blsft(129);    # large Schroeder / 2 still fits below 2**128

sub _overflow { return Math::RiceMath::Sequences::Error::Overflow->throw( reason => $REASON ) }

sub _index {
    my ($v) = @_;
    my $n = Math::BigInt->new( defined $v && "$v" =~ /\A\+?[0-9]+\z/xms ? "$v" : 'NaN' );
    if ( $n->is_nan || $n->bcmp( Math::BigInt->new(2)->bpow(32) ) >= 0 ) {
        Math::RiceMath::Sequences::Error::InvalidInput->throw(
            name   => 'n',
            reason => 'must be an unsigned integer in range'
        );
    }
    return $n->numify;
}

# The output width: 128 (the default) or 64 bits.
sub _type {
    my ($bits) = @_;
    return $U128 if !defined $bits || "$bits" eq '128';
    return $U64  if "$bits" eq '64';
    return Math::RiceMath::Sequences::Error::InvalidInput->throw(
        name   => 'bits',
        reason => 'must be 64 or 128'
    );
}

sub _binomial {
    my ( $n, $k ) = @_;
    my $r = Math::BigInt->bone;
    for my $i ( 1 .. $k ) { $r->bmul( $n - $k + $i )->bdiv($i) }
    return $r;
}

# sum over k of binomial(top, 2k) * Catalan(k), exact.
sub _sum {
    my ( $n, $plus_k, $top_k ) = @_;
    my $sum = Math::BigInt->bzero;
    my $cat = Math::BigInt->bone;
    for my $k ( 0 .. $top_k ) {
        $sum->badd( _binomial( $plus_k ? $n + $k : $n, 2 * $k )->bmul($cat) );
        _overflow() if $sum->bcmp($LIMIT) > 0;    # the sum only grows: stop early
        $cat->bmul( 4 * $k + 2 )->bdiv( $k + 2 );
    }
    return $sum;
}

sub motzkin {
    my ( $n, $bits ) = @_;
    my $type = _type($bits);
    $n = _index($n);
    _overflow() if $n > $NAMED_MAX;
    return $type->fit( _sum( $n, 0, int( $n / 2 ) ), $REASON )->bstr;
}

sub schroeder_large {
    my ( $n, $bits ) = @_;
    my $type = _type($bits);
    $n = _index($n);
    _overflow() if $n > $NAMED_MAX;
    return $type->fit( _sum( $n, 1, $n ), $REASON )->bstr;
}

sub schroeder_small {
    my ( $n, $bits ) = @_;
    my $type = _type($bits);
    $n = _index($n);
    _overflow() if $n > $NAMED_MAX;
    return $type->fit( 1, $REASON )->bstr if $n == 0;
    return $type->fit( _sum( $n, 1, $n )->brsft(1), $REASON )->bstr;
}

# Zigzag numbers by the Seidel triangle; every partial sum must fit u128, as in Rust.
sub _zigzag {
    my ($n) = @_;
    _overflow() if $n > $NAMED_MAX;
    my @prev = ( Math::BigInt->bone );
    for my $m ( 1 .. $n ) {
        my @cur = ( Math::BigInt->bzero );
        my $sum = Math::BigInt->bzero;
        for my $p ( reverse @prev ) {
            $sum = $U128->fit( $sum->copy->badd($p), $REASON );
            push @cur, $sum;
        }
        @prev = @cur;
    }
    return $prev[$n];
}

sub zigzag {
    my ( $n, $bits ) = @_;
    my $type = _type($bits);
    $n = _index($n);
    return $type->fit( _zigzag($n), $REASON )->bstr;
}

sub bernoulli {
    my ($n) = @_;
    $n = _index($n);
    return '1/1'  if $n == 0;
    return '-1/2' if $n == 1;
    return '0/1'  if $n % 2 == 1;
    _overflow() if $n >= 64;
    my $num = $U128->fit( _zigzag( $n - 1 )->bmul($n), $REASON );
    my $p   = Math::BigInt->bone->blsft($n);
    my $den = $p->copy->bmul( $p->copy->bsub(1) );
    my $g   = Math::BigInt::bgcd( $num, $den );
    $num = scalar $num->copy->bdiv($g);
    $den = scalar $den->copy->bdiv($g);
    _overflow() if $num->bcmp( Math::BigInt->bone->blsft(127) ) >= 0;
    $num->bneg if ( $n / 2 ) % 2 == 0;
    return $num->bstr . q{/} . $den->bstr;
}

sub genocchi {
    my ($n) = @_;
    $n = _index($n);
    return '0' if $n == 0;
    return '1' if $n == 1;
    return '0' if $n % 2 == 1;
    my $num = $U128->fit( _zigzag( $n - 1 )->bmul($n), $REASON );
    my $mag = $n - 1 >= 128 ? Math::BigInt->bzero : $num->copy->brsft( $n - 1 );
    _overflow() if $mag->bcmp( Math::BigInt->bone->blsft(127) ) >= 0;
    $mag->bneg if ( $n / 2 ) % 2 == 1;
    return $mag->bstr;
}

1;

__END__

=head1 NAME

Math::RiceMath::Sequences::NamedNumbers - exact named integer sequences

=head1 SYNOPSIS

    use Math::RiceMath::Sequences::NamedNumbers ();
    print Math::RiceMath::Sequences::NamedNumbers::motzkin(10), "\n";

=head1 DESCRIPTION

This module provides exact named numbers.
See L<Math::RiceMath::Sequences> for input domains, results and error rules.

=head1 FUNCTIONS

=head2 motzkin(n, bits)

The Motzkin number at the u32 index C<n>. The optional C<bits> is C<64> or
C<128> (the default) and sets the width that must hold the result.

=head2 schroeder_large(n, bits)

The large Schroeder number at the u32 index C<n>, with the same C<bits> rule.

=head2 schroeder_small(n, bits)

The small Schroeder number at the u32 index C<n>, with the same C<bits> rule.

=head2 zigzag(n, bits)

The zigzag (Euler up/down) number at the u32 index C<n>, with the same C<bits> rule.

=head2 bernoulli(n)

The Bernoulli number as the text C<numerator/denominator>, with
C<B(1) = -1/2>. Index C<n E<gt>= 64> or a numerator beyond i128 is C<Overflow>.

=head2 genocchi(n)

The Genocchi number, checked in i128.

Results are exact decimal strings. C<Overflow> means the result does not fit.
C<InvalidInput> names an argument outside its Rust input domain.

=head1 AUTHOR

Kevin J. Rice E<lt>info@ricemath.comE<gt>

=head1 LICENSE

MIT OR Apache-2.0

=cut
