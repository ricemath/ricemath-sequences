package Math::RiceMath::Sequences::Error::Overflow;

use strict;
use warnings;

use parent -norequire, 'Math::RiceMath::Sequences::Error';

our $VERSION = '0.1.0';

sub message { my ($self) = @_; return "overflow: $self->{reason}" }

1;

__END__

=head1 NAME

Math::RiceMath::Sequences::Error::Overflow - the overflow error

=head1 DESCRIPTION

A subclass of C<Math::RiceMath::Sequences::Error> with the field C<reason>.

=head1 LICENSE

MIT OR Apache-2.0

=cut
