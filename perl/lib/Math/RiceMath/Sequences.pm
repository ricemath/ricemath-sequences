package Math::RiceMath::Sequences;

use strict;
use warnings;
use Exporter 'import';

our $VERSION   = '0.1.0';
our @EXPORT_OK = qw(totient mobius divisor_count divisor_sigma omega big_omega
    berlekamp_massey binomial catalan bell stirling2 stirling1
    factorial double_factorial subfactorial polygonal pyramidal polygonal_index
    euler_transform inverse_euler_transform fibonacci lucas fibonacci_into fibonacci_index);

use Math::RiceMath::Sequences::Error ();
use Math::RiceMath::Sequences::Uint  ();
use Math::RiceMath::Sequences::Arithmetic
    qw(totient mobius divisor_count divisor_sigma omega big_omega);
use Math::RiceMath::Sequences::BerlekampMassey qw(berlekamp_massey);
use Math::RiceMath::Sequences::Combinatorial   qw(binomial catalan bell stirling2 stirling1);

use Math::RiceMath::Sequences::Elementary
    qw(factorial double_factorial subfactorial polygonal pyramidal polygonal_index);
use Math::RiceMath::Sequences::EulerTransform qw(euler_transform inverse_euler_transform);
use Math::RiceMath::Sequences::Fibonacci      qw(fibonacci lucas fibonacci_into fibonacci_index);

1;

__END__

=head1 NAME

Math::RiceMath::Sequences - exact integer sequences, pure Perl

=head1 SYNOPSIS

    use Math::RiceMath::Sequences ();
    print $Math::RiceMath::Sequences::VERSION, "\n";

=head1 DESCRIPTION

A pure-Perl port of the ricemath sequence functions. It has no runtime
dependency outside the Perl core. Functions are exported on request.

=head1 FUNCTIONS

=head2 totient(n)

Counts positive integers up to C<n> that are coprime to C<n>.

=head2 mobius(n)

Returns zero for a square factor, otherwise the parity sign of the prime count.

=head2 divisor_count(n)

Counts positive divisors of C<n>.

=head2 divisor_sigma(k, n)

Sums the C<k>-th powers of positive divisors, with overflow above 2**128-1.

=head2 omega(n)

Counts distinct prime factors of C<n>.

=head2 big_omega(n)

Counts prime factors of C<n> with multiplicity.

All six functions require a positive u64 input C<n>; zero throws C<InvalidInput>.
See L<Math::RiceMath::Sequences::Arithmetic> for exact result conventions.

=head2 berlekamp_massey(seq, p, out, work)

Finds the shortest recurrence over a prime field; arrays are references.
See L<Math::RiceMath::Sequences::BerlekampMassey> for buffer rules.

=head2 binomial(n, k)

Counts subsets, returning zero for C<k E<gt> n>.

=head2 catalan(n)

Returns the Catalan number at index C<n>.

=head2 bell(n)

Counts partitions of an C<n> element set.

=head2 stirling2(n, k)

Counts partitions into C<k> nonempty subsets.

=head2 stirling1(n, k)

Counts permutations with C<k> cycles (unsigned). See
L<Math::RiceMath::Sequences::Combinatorial> for domains and exact results.

=head2 factorial(n)

The factorial, including the empty product one.

=head2 double_factorial(n)

The product with step two, with zero giving one.

=head2 subfactorial(n)

Counts derangements, with zero giving one.

=head2 polygonal(s, n)

The polygonal layer at index C<n>.

=head2 pyramidal(s, n)

The sum of polygonal layers through C<n>.

=head2 polygonal_index(s, x)

The polygonal index, or undef for a nonmember. See L<Math::RiceMath::Sequences::Elementary>.

=head2 euler_transform(a, out, work)

Fills Euler product coefficients using disjoint array references.

=head2 inverse_euler_transform(b, out, work)

Recovers Euler exponents. See L<Math::RiceMath::Sequences::EulerTransform>.

=head2 fibonacci(n)

The Fibonacci term, with F(0) = 0 and F(1) = 1.

=head2 lucas(n)

The Lucas term, with L(0) = 2 and L(1) = 1.

=head2 fibonacci_into(out)

Fills the array reference with a prefix starting at F(0).

=head2 fibonacci_index(x)

The first Fibonacci index, or undef. See L<Math::RiceMath::Sequences::Fibonacci>.

=head1 LICENSE

MIT OR Apache-2.0

=cut
