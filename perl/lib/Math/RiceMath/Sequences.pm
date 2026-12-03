package Math::RiceMath::Sequences;

use strict;
use warnings;
use Exporter 'import';

our $VERSION   = '0.1.0';
our @EXPORT_OK = qw(totient mobius divisor_count divisor_sigma omega big_omega
    berlekamp_massey binomial catalan bell stirling2 stirling1
    factorial double_factorial subfactorial polygonal pyramidal polygonal_index
    euler_transform inverse_euler_transform fibonacci lucas fibonacci_into fibonacci_index
    guess_linear_recurrence linear_recurrence_nth linear_recurrence_nth_mod
    partitions_into distinct_partitions_into is_prime next_prime prev_prime primes_into nth_prime
    binomial_transform inverse_binomial_transform mobius_transform inverse_mobius_transform);

use Math::RiceMath::Sequences::Error ();
use Math::RiceMath::Sequences::Uint  ();
use Math::RiceMath::Sequences::Arithmetic
    qw(totient mobius divisor_count divisor_sigma omega big_omega);
use Math::RiceMath::Sequences::BerlekampMassey qw(berlekamp_massey);
use Math::RiceMath::Sequences::Combinatorial   qw(binomial catalan bell stirling2 stirling1);

use Math::RiceMath::Sequences::Elementary
    qw(factorial double_factorial subfactorial polygonal pyramidal polygonal_index);
use Math::RiceMath::Sequences::EulerTransform   qw(euler_transform inverse_euler_transform);
use Math::RiceMath::Sequences::Fibonacci        qw(fibonacci lucas fibonacci_into fibonacci_index);
use Math::RiceMath::Sequences::Guess            qw(guess_linear_recurrence);
use Math::RiceMath::Sequences::LinearRecurrence qw(linear_recurrence_nth linear_recurrence_nth_mod);

use Math::RiceMath::Sequences::Partitions qw(partitions_into distinct_partitions_into);
use Math::RiceMath::Sequences::Primes qw(is_prime next_prime prev_prime primes_into nth_prime);
use Math::RiceMath::Sequences::Transform qw(binomial_transform inverse_binomial_transform mobius_transform inverse_mobius_transform);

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

=head2 factorial(n), double_factorial(n), subfactorial(n)

Exact factorial, step-two factorial and derangement count at a u32 index.

=head2 polygonal(s, n), pyramidal(s, n), polygonal_index(s, x)

A polygonal layer, sum of layers, or membership index (undef for a nonmember).
See L<Math::RiceMath::Sequences::Elementary> for domains and overflow.

=head2 euler_transform(a, out, work), inverse_euler_transform(b, out, work)

Fills Euler product coefficients or recovers their exponents using disjoint
array references. See L<Math::RiceMath::Sequences::EulerTransform>.

=head2 fibonacci(n), lucas(n), fibonacci_into(out), fibonacci_index(x)

Exact terms, a Fibonacci prefix in an array reference, and first-index
membership (undef for a nonmember). See L<Math::RiceMath::Sequences::Fibonacci>.

=head2 guess_linear_recurrence(seq, out, work)

Guesses integer coefficients of a linear recurrence from a prefix; returns the
order or undef. See L<Math::RiceMath::Sequences::Guess>.

=head2 linear_recurrence_nth(coeffs, init, n, work), linear_recurrence_nth_mod(coeffs, init, n, p, work)

The exact term (i128 checked) or the term modulo C<p> of a constant-coefficient
recurrence. See L<Math::RiceMath::Sequences::LinearRecurrence>.

=head2 partitions_into(out), distinct_partitions_into(out)

Fill an array reference with partition counts from index zero, allowing repeated
parts or requiring distinct parts. See L<Math::RiceMath::Sequences::Partitions>.

=head2 is_prime(n), next_prime(n), prev_prime(n), primes_into(out), nth_prime(n)

Test a u64, find strict neighbors, fill an array of primes, or find a one-based
term. See L<Math::RiceMath::Sequences::Primes> for domains and errors.

=head2 binomial_transform(a, out), inverse_binomial_transform(a, out), mobius_transform(a, out), inverse_mobius_transform(a, out)

Fill signed i128 binomial or divisor transforms, checking each intermediate.
See L<Math::RiceMath::Sequences::Transform> for buffer and overflow rules.

=head1 LICENSE

MIT OR Apache-2.0

=cut
