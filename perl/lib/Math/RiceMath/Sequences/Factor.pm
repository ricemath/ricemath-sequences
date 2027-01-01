package Math::RiceMath::Sequences::Factor;

use strict;
use warnings;
use Exporter 'import';
use Math::BigInt;
use Math::RiceMath::Sequences::Arithmetic ();
use Math::RiceMath::Sequences::Primes     ();
use Math::RiceMath::Sequences::Uint       ();
use Math::RiceMath::Sequences::Error      ();

our $VERSION   = 'v0.1.2';
our @EXPORT_OK = qw(is_prime_u128 factor_u128 radical abc_quality);
my @SMALL = (
    2,  3,  5,  7,  11, 13, 17, 19, 23, 29, 31, 37, 41, 43,
    47, 53, 59, 61, 67, 71, 73, 79, 83, 89, 97
);
my $U64 = Math::RiceMath::Sequences::Uint->u64;

sub _arg {
    my ( $value, $bits, $name, $positive ) = @_;
    my $n
        = defined $value && "$value" =~ /\A\+?[0-9]+\z/xms
        ? Math::RiceMath::Sequences::Uint->new($bits)->from_u128($value)
        : undef;
    Math::RiceMath::Sequences::Error::InvalidInput->throw(
        name   => $name,
        reason => 'integer outside its unsigned range'
    ) if !defined $n || ( $positive && $n->is_zero );
    return $n;
}

sub _jacobi {
    my ( $a, $n ) = @_;
    my $x    = Math::BigInt->new($a)->bmod($n);
    my $m    = $n->copy;
    my $sign = 1;
    while ( !$x->is_zero ) {
        while ( $x->is_even ) {
            $x->brsft(1);
            my $mod = $m->copy->bmod(8)->numify;
            $sign = -$sign if $mod == 3 || $mod == 5;
        }
        ( $x, $m ) = ( $m, $x );
        $sign = -$sign
            if $x->copy->bmod(4)->bcmp(3) == 0
            && $m->copy->bmod(4)->bcmp(3) == 0;
        $x->bmod($m);
    }
    return $m->is_one ? $sign : 0;
}

sub _odd_part {
    my ($n) = @_;
    my $d   = $n->copy;
    my $s   = 0;
    while ( $d->is_even ) { $d->brsft(1); $s++ }
    return ( $d, $s );
}

sub _base2 {
    my ($n) = @_;
    my $nm1 = $n->copy->bdec;
    my ( $d, $s ) = _odd_part($nm1);
    my $x = Math::BigInt->new(2)->bmodpow( $d, $n );
    return 1 if $x->is_one || $x->bcmp($nm1) == 0;
    for ( 1 .. $s - 1 ) {
        $x->bmul($x)->bmod($n);
        return 1 if $x->bcmp($nm1) == 0;
    }
    return 0;
}

sub _half {
    my ( $x, $n ) = @_;
    $x->bmod($n);
    $x->badd($n) if $x->is_odd;
    return $x->brsft(1);
}

# Strong Lucas test with Selfridge parameters, following the core module's method.
sub _lucas {
    my ($n) = @_;
    my $d = 5;
    while (1) {
        my $j = _jacobi( $d, $n );
        last     if $j == -1;
        return 0 if $j == 0 && $n->bcmp( abs $d ) != 0;
        $d = $d > 0 ? -( $d + 2 ) : -$d + 2;
    }
    my $qm = Math::BigInt->new( ( 1 - $d ) / 4 )->bmod($n);
    my ( $e, $s ) = _odd_part( $n->copy->binc );
    my ( $u, $v, $qk ) = ( Math::BigInt->bone, Math::BigInt->bone, $qm->copy );
    my $binary = $e->as_bin;
    $binary =~ s/\A0b1//xms;
    for my $bit ( split //xms, $binary ) {
        $u->bmul($v)->bmod($n);
        $v->bmul($v)->bsub( $qk->copy->bmul(2) )->bmod($n);
        $qk->bmul($qk)->bmod($n);
        if ( $bit eq '1' ) {
            my $nu = _half( $u->copy->badd($v), $n );
            $v = _half( $u->copy->bmul($d)->badd($v), $n );
            $u = $nu;
            $qk->bmul($qm)->bmod($n);
        }
    }
    return 1 if $u->is_zero || $v->is_zero;
    for ( 1 .. $s - 1 ) {
        $v->bmul($v)->bsub( $qk->copy->bmul(2) )->bmod($n);
        $qk->bmul($qk)->bmod($n);
        return 1 if $v->is_zero;
    }
    return 0;
}

sub is_prime_u128 {
    my ($n) = @_;
    $n = _arg( $n, 128, 'n', 0 );
    return Math::RiceMath::Sequences::Primes::is_prime($n) ? 'Prime' : 'Composite'
        if $n->bcmp( $U64->max_u128 ) <= 0;
    for my $p (@SMALL) { return 'Composite' if $n->copy->bmod($p)->is_zero }
    my $root = $n->copy->bsqrt;
    return 'Composite' if $root->bmul($root)->bcmp($n) == 0 || !_base2($n) || !_lucas($n);
    return 'ProbablePrime';
}

sub _step {
    my ( $x, $c, $n ) = @_;
    return $x->bmul($x)->badd($c)->bmod($n);
}

# Brent cycle search: the shared budget and fixed starts match the core module.
sub _rho {
    my ( $n, $steps ) = @_;
    my $c = Math::BigInt->bone;
    while ( !${$steps}->is_zero ) {
        my ( $y, $q, $g ) = ( Math::BigInt->new(2), Math::BigInt->bone, Math::BigInt->bone );
        my ( $x, $ys, $r ) = ( $y->copy, $y->copy, 1 );
        while ( $g->is_one ) {
            $x = $y->copy;
            for ( 1 .. $r ) { _step( $y, $c, $n ) }
            my $k = 0;
            while ( $k < $r && $g->is_one ) {
                $ys = $y->copy;
                my $m = $r - $k < 64 ? $r - $k : 64;
                for ( 1 .. $m ) {
                    return if ${$steps}->is_zero;
                    ${$steps}->bdec;
                    _step( $y, $c, $n );
                    $q->bmul( $x->copy->bsub($y)->babs )->bmod($n);
                }
                $g = Math::BigInt::bgcd( $q, $n );
                $k += 64;
            }
            $r *= 2;
        }
        if ( $g->bcmp($n) == 0 ) {
            while (1) {
                return if ${$steps}->is_zero;
                ${$steps}->bdec;
                _step( $ys, $c, $n );
                $g = Math::BigInt::bgcd( $x->copy->bsub($ys)->babs, $n );
                last if !$g->is_one;
            }
        }
        return $g if $g->bcmp($n) != 0;
        $c->binc;
    }
    return;
}

sub factor_u128 {
    my ( $n, $max_steps ) = @_;
    $n = _arg( $n, 128, 'n', 1 );
    my $steps = _arg( $max_steps, 64, 'max_steps', 0 );
    my @stack = ($n);
    my %count;
    my $rest = Math::BigInt->bone;
    while (@stack) {
        my $m = pop @stack;
        for my $p (@SMALL) {
            while ( $m->copy->bmod($p)->is_zero ) { $count{$p}++; $m->bdiv($p) }
        }
        next if $m->is_one;
        if ( $m->bcmp( $U64->max_u128 ) <= 0 ) {
            for my $pair ( @{ Math::RiceMath::Sequences::Arithmetic::factor( $m->bstr ) } ) {
                $count{ $pair->[0] } += $pair->[1];
            }
            next;
        }
        if ( is_prime_u128($m) eq 'ProbablePrime' ) { $count{ $m->bstr }++; next }
        my $root    = $m->copy->bsqrt;
        my $divisor = $root->copy->bmul($root)->bcmp($m) == 0 ? $root : _rho( $m, \$steps );
        if ( defined $divisor ) {
            my $quotient = $m->copy->bdiv($divisor);
            push @stack, $divisor, $quotient;
        }
        else { $rest->bmul($m) }
    }
    my @factors = map { [ "$_", $count{$_} ] }
        sort { Math::BigInt->new($a)->bcmp($b) } keys %count;
    return { factors => \@factors, count => scalar @factors, rest => $rest->bstr };
}

sub radical {
    my ($n) = @_;
    $n = _arg( $n, 64, 'n', 1 );
    my $r = Math::BigInt->bone;
    $r->bmul( $_->[0] ) for @{ Math::RiceMath::Sequences::Arithmetic::factor( $n->bstr ) };
    return $r->bstr;
}

sub abc_quality {
    my ( $summand_a, $summand_b, $c ) = @_;
    $summand_a = _arg( $summand_a, 64, 'a', 1 );
    $summand_b = _arg( $summand_b, 64, 'b', 1 );
    $c         = _arg( $c,         64, 'c', 0 );
    my $sum = $U64->fit( $summand_a->copy->badd($summand_b), 'a + b does not fit a u64' );
    Math::RiceMath::Sequences::Error::InvalidInput->throw(
        name   => 'c',
        reason => 'c must equal a + b'
    ) if $sum->bcmp($c) != 0;
    Math::RiceMath::Sequences::Error::InvalidInput->throw(
        name   => 'b',
        reason => 'a and b must be coprime'
    ) if !Math::BigInt::bgcd( $summand_a, $summand_b )->is_one;
    return
        log( $c->numify )
        / ( log( radical($summand_a) ) + log( radical($summand_b) ) + log( radical($c) ) );
}

1;

__END__

=head1 NAME

Math::RiceMath::Sequences::Factor - bounded factorization and wide primality

=head1 SYNOPSIS

    use Math::RiceMath::Sequences::Factor qw(factor_u128);
    my $result = factor_u128('360', 1000);

=head1 DESCRIPTION

Exact factors and prime classifications use the methods of the core API.
The implementation uses only core Perl modules.

=head1 FUNCTIONS

=head2 is_prime_u128(n)

Returns C<Composite>, C<Prime> below 2^64, or C<ProbablePrime> above it.
The wide test uses Baillie-PSW; a probable prime is not a certificate.

=head2 factor_u128(n, max_steps)

For positive u128 C<n> and u64 C<max_steps>, returns a hash reference with
C<factors> (ascending [prime string, exponent] pairs), C<count> and C<rest>
(the unsplit composite part, a decimal string; 1 means complete).
The Brent search has a shared step budget; trial division, u64 factoring,
prime tests and square splitting do not consume it. Wide factors are probable primes.

=head2 radical(n)

Product of distinct primes of positive u64 C<n>, as an exact decimal string.

=head2 abc_quality(a, b, c)

Returns the floating point ratio log(c) / log(rad(a) rad(b) rad(c)) for
positive coprime u64 C<a>, C<b> with C<a + b = c>. The sum is checked in u64.

=head1 ERRORS

Invalid arguments throw C<Math::RiceMath::Sequences::Error::InvalidInput>
with the argument name. An overflowing sum throws C<Error::Overflow>.

=head1 AUTHOR

Kevin J. Rice E<lt>info@ricemath.comE<gt>

=head1 LICENSE

MIT OR Apache-2.0

=cut
