use strict;
use warnings;
use FindBin;
use Test::More;

our %nrconf = (restart => 'a', override_rc => { qr/^other$/ => 1 });
do "$FindBin::Bin/needrestart-bigt.conf" or die $@ || $!;
my $rules = delete $nrconf{override_rc};
is_deeply(\%nrconf, { restart => 'a' }, 'no global policy changes');

sub decisions {
    my ($unit) = @_;
    return [map { $rules->{$_} } grep { $unit =~ /$_/ } keys %$rules];
}

is_deeply(decisions('other'), [1], 'existing override retained');
for my $base (qw(bigt-auth-proxy-parity bigt-serverless-gen20261212clock
                 bigt-serverless-genroll8ae96f8ae bigt-serverless-genroll8ae96f8ae-switch)) {
    for my $unit ($base, "$base.service") {
        is_deeply(decisions($unit), [0], "defer $unit");
    }
}
for my $unit (qw(bigt-auth-proxy.service bigt-auth-proxy-parity-test.service
                 bigt-auth-proxy-parityXservice xbigt-auth-proxy-parity.service
                 bigt-serverless-gen.service bigt-serverless-gen-switch.service
                 bigt-serverless-gen123-worker.service bigt-serverless-gen123-switch.timer
                 bigt-serverless-roll.service ssh.service)) {
    is_deeply(decisions($unit), [], "leave $unit alone");
}
done_testing();
