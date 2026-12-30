#!/usr/bin/env perl
use strict;
use warnings;
use IO::Handle;
use JSON::PP;

STDOUT->autoflush(1);
my ($program) = $0 =~ m{([^/]+)$};
my @arguments = @ARGV;
if (join(' ', @arguments) =~ /^(auth|login) status/) {
    print "{\"loggedIn\": true}\n";
    exit 0;
}

my ($reads_input, $session, $prompt, $previous) = (0, '', '', '');
for my $argument (@arguments) {
    $reads_input = 1 if $previous eq '--input-format';
    $session = $argument if $previous =~ /^(--resume|resume)$/;
    $session = $1 if $argument =~ /^--resume=(.*)$/;
    $previous = $argument;
}
$prompt = $previous;
for my $argument (@arguments) {
    $prompt = $1 if $argument =~ /^--prompt=(.*)$/s;
}
my $unread_text = '';
my $is_input_open = $reads_input;
my $is_finished = 0;
my $request_count = 0;

sub read_input_lines {
    my $ready = '';
    vec($ready, fileno(STDIN), 1) = 1 if $is_input_open;
    return () unless select($ready, undef, undef, 0.1);
    my $size = sysread(STDIN, $unread_text, 65536, length $unread_text);
    $is_input_open = 0 unless $size;
    my @lines = ();
    while ($unread_text =~ s/^([^\n]*)\n//) {
        push @lines, decode_json($1);
    }
    return @lines;
}

my @unhandled_lines = ();
if ($reads_input) {
    while (!@unhandled_lines && $is_input_open) {
        push @unhandled_lines, read_input_lines();
    }
    my $first_line = shift @unhandled_lines;
    $prompt = $first_line->{message}{content};
}
utf8::encode($prompt) if utf8::is_utf8($prompt);
