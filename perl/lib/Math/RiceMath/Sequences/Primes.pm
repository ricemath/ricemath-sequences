package Math::RiceMath::Sequences::Primes;

use strict;
use warnings;
use Exporter 'import';
use Math::BigInt;
use Math::RiceMath::Sequences::Uint  ();
use Math::RiceMath::Sequences::Error ();
our $VERSION = 'v0.1.2';
our @EXPORT_OK
    = qw(is_prime next_prime prev_prime primes_into nth_prime prime_count prime_count_work_len);

sub _arg {
    my ( $n, $bits ) = @_;
    my $v
        = defined $n && "$n" =~ /\A\+?[0-9]+\z/xms
        ? Math::RiceMath::Sequences::Uint->new($bits)->from_u128($n)
        : undef;
    Math::RiceMath::Sequences::Error::InvalidInput->throw(
        name   => 'n',
        reason => 'unsigned integer required'
    ) if !defined $v;
    return $v;
}

sub _miller_rabin {
    my ($n) = @_;
    my $nm1 = $n->copy->bdec;
    my $d   = $nm1->copy;
    my $s   = 0;
    while ( $d->is_even ) { $d->brsft(1); $s++ }
BASE: for my $a ( 2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37 ) {
        my $x = Math::BigInt->new($a)->bmodpow( $d, $n );
        next BASE if $x->is_one || $x->bcmp($nm1) == 0;
        for ( 2 .. $s ) {
            $x->bmul($x)->bmod($n);
            next BASE if $x->bcmp($nm1) == 0;
        }
        return 0;
    }
    return 1;
}

sub _small_prime {
    my ($n) = @_;
    return $n == 2 ? 1 : 0 if $n < 3 || $n % 2 == 0;
    for ( my $d = 3; $d * $d <= $n; $d += 2 ) { return 0 if $n % $d == 0 }
    return 1;
}

sub is_prime {
    my ($n) = @_;
    return _small_prime($n) if defined $n && "$n" =~ /\A[0-9]{1,7}\z/xms;
    $n = _arg( $n, 64 );
    return 0 if $n->bcmp(2) < 0;
    for my $p ( 2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37 ) {
        return 1 if $n->bcmp($p) == 0;
        return 0 if $n->copy->bmod($p)->is_zero;
    }
    return _miller_rabin($n);
}

sub _neighbor {
    my ( $n, $step ) = @_;
    if ( defined $n && "$n" =~ /\A[0-9]{1,7}\z/xms && $n > 2 ) {
        while (1) { $n += $step; return "$n" if is_prime($n) }
    }
    $n = _arg( $n, 64 );
    Math::RiceMath::Sequences::Error::NoValue->throw( reason => 'no prime below n' )
        if $step < 0 && $n->bcmp(2) <= 0;
    Math::RiceMath::Sequences::Error::Overflow->throw( reason => 'no greater prime fits u64' )
        if $step > 0 && $n->bcmp('18446744073709551557') >= 0;
    $n->badd($step);
    $n->badd($step) while !is_prime($n);
    return $n->bstr;
}
sub next_prime { my ($n) = @_; return _neighbor( $n,  1 ) }
sub prev_prime { my ($n) = @_; return _neighbor( $n, -1 ) }

sub primes_into {
    my ($out) = @_;
    my $p = 1;
    for my $slot ( @{$out} ) { $p = next_prime($p); $slot = $p }
    return;
}

sub nth_prime {
    my ($n) = @_;
    $n = _arg( $n, 32 )->numify;
    Math::RiceMath::Sequences::Error::InvalidInput->throw(
        name   => 'n',
        reason => 'must be positive'
    ) if !$n;
    my $p = 1;
    for ( 1 .. $n ) { $p = next_prime($p) }
    return $p;
}

sub _count_arg {
    my ($x) = @_;
    my $n = defined $x
        && "$x" =~ /\A\+?[0-9]+\z/xms ? Math::RiceMath::Sequences::Uint->u64->from_u128($x) : undef;
    Math::RiceMath::Sequences::Error::InvalidInput->throw(
        name   => 'x',
        reason => 'must be a u64 integer'
    ) if !defined $n;
    return $n;
}

sub prime_count_work_len {
    my ($x) = @_;
    return _count_arg($x)->bsqrt->binc->bmul(2)->bstr;
}

# Quotient sieve: lo[v] = S(v), hi[i] = S(floor(x/i)).
# BigInt division also keeps the quotient exact above the native integer range.
sub prime_count {
    my ($x) = @_;
    $x = _count_arg($x);
    return '0' if $x->bcmp(2) < 0;
    my $r  = $x->copy->bsqrt->numify;
    my @lo = map { Math::BigInt->new( $_ ? $_ - 1 : 0 ) } 0 .. $r;
    my @hi = ( Math::BigInt->bzero );
    for my $i ( 1 .. $r ) { push @hi, $x->copy->bdiv($i)->bdec }
    for my $p ( 2 .. $r ) {
        my $sp = $lo[ $p - 1 ]->copy;
        next if $lo[$p]->bcmp($sp) == 0;
        my $p2  = Math::BigInt->new($p)->bmul($p);
        my $top = $x->copy->bdiv($p2);
        $top = $top->bcmp($r) < 0 ? $top->numify : $r;
        for my $i ( 1 .. $top ) {
            my $ip    = Math::BigInt->new($i)->bmul($p);
            my $below = $ip <= $r ? $hi[ $ip->numify ] : $lo[ $x->copy->bdiv($ip)->numify ];
            $hi[$i]->bsub( $below->copy->bsub($sp) );
        }
        if ( $p2->bcmp($r) <= 0 ) {
            for my $v ( reverse $p2->numify .. $r ) {
                $lo[$v]->bsub( $lo[ int( $v / $p ) ]->copy->bsub($sp) );
            }
        }
    }
    return $hi[1]->bstr;
}

1;

__END__

=head1 NAME

Math::RiceMath::Sequences::Primes - exact u64 primes

=head1 SYNOPSIS

    use Math::RiceMath::Sequences::Primes ();
    print Math::RiceMath::Sequences::Primes::is_prime(97), "\n";

=head1 DESCRIPTION

This module provides exact u64 primes.
See L<Math::RiceMath::Sequences> for input domains, results and error rules.

=head1 FUNCTIONS

C<is_prime(n)> is deterministic for all u64 inputs. C<next_prime(n)> and
C<prev_prime(n)> find strictly greater and smaller primes; they throw
C<Overflow> when no greater u64 prime exists and C<NoValue> for n E<lt>= 2.
C<primes_into(out)> fills an array reference from 2 (empty arrays succeed).
C<nth_prime(n)> uses a one-based u32 index; zero throws C<InvalidInput>.
Results are exact decimal strings; invalid unsigned arguments are refused.

=head2 prime_count(x)

Returns the number of primes at most the u64 integer C<x>, as an exact
 decimal string. The quotient sieve allocates its own workspace, proportional
 to sqrt(x). Time grows as x^(3/4); choose inputs appropriate for available memory.

=head2 prime_count_work_len(x)

Returns C<2 * (floor(sqrt(x)) + 1)> as an exact decimal string: the number
of count entries used by the quotient sieve. No caller buffer is required.
Both functions throw C<InvalidInput> naming C<x> for an invalid u64 input.

=head1 AUTHOR

Kevin J. Rice E<lt>info@ricemath.comE<gt>

=head1 LICENSE

MIT OR Apache-2.0

=cut
