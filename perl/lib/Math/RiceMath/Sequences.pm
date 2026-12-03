package Math::RiceMath::Sequences;

use strict;
use warnings;

use Exporter 'import';

our $VERSION   = '0.1.0';
our @EXPORT_OK = qw(totient mobius divisor_count divisor_sigma omega big_omega);

use Math::RiceMath::Sequences::Error ();
use Math::RiceMath::Sequences::Uint  ();
use Math::RiceMath::Sequences::Arithmetic qw(totient mobius divisor_count divisor_sigma omega big_omega);

1;

__END__

=head1 NAME

Math::RiceMath::Sequences - exact integer sequences, pure Perl

=head1 SYNOPSIS

    use Math::RiceMath::Sequences ();
    print $Math::RiceMath::Sequences::VERSION, "\n";

=head1 DESCRIPTION

A pure-Perl port of the ricemath sequence functions. It has no runtime
dependency outside the Perl core. This part holds the distribution only;
later parts add the functions.

=head1 LICENSE

MIT OR Apache-2.0

=cut
