package Math::RiceMath::Sequences::Partitions;

use strict;
use warnings;
use integer;
use Exporter 'import';
use Math::RiceMath::Sequences::Error ();
our $VERSION   = '0.1.0';
our @EXPORT_OK = qw(partitions_into distinct_partitions_into);

sub _prefix {
    my ( $out, $distinct ) = @_;
    my $len = @{$out};
    Math::RiceMath::Sequences::Error::Overflow->throw(
        reason => 'partition term does not fit u128' )
        if $len > ( $distinct ? 2822 : 1459 );

    # Three base-10**15 limbs keep each addition below 2**51. The length
    # bounds ensure each term fits u128; all intermediate sums are smaller.
    my @terms = map { [ 0, 0, 0 ] } 1 .. $len;
    $terms[0][0] = 1 if $len;
    for my $k ( 1 .. $len - 1 ) {
        for my $offset ( 0 .. $len - $k - 1 ) {
            my $i     = $distinct ? $len - 1 - $offset : $k + $offset;
            my $carry = 0;
            for my $limb ( 0 .. 2 ) {
                my $sum = $terms[$i][$limb] + $terms[ $i - $k ][$limb] + $carry;
                $carry = $sum / 1_000_000_000_000_000;
                $terms[$i][$limb] = $sum % 1_000_000_000_000_000;
            }
        }
    }
    for my $i ( 0 .. $len - 1 ) {
        my $text = sprintf '%d%015d%015d', reverse @{ $terms[$i] };
        $text =~ s/\A0+(?=[0-9])//xms;
        $out->[$i] = $text;
    }
    return;
}
sub partitions_into          { my ($out) = @_; return _prefix( $out, 0 ) }
sub distinct_partitions_into { my ($out) = @_; return _prefix( $out, 1 ) }
1;

__END__

=head1 NAME

Math::RiceMath::Sequences::Partitions - partition prefixes

=head1 FUNCTIONS

C<partitions_into(out)> fills an array reference with p(0), p(1), ... .
C<distinct_partitions_into(out)> counts partitions with no repeated parts.
Empty arrays succeed. The array receives exact decimal strings;
C<Overflow> is thrown above u128, at lengths 1460 and 2823 respectively.
The coin-change products run in ascending or descending index order.

=head1 LICENSE

MIT OR Apache-2.0

=cut
