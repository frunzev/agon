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

my $named_by = $session eq '' ? $prompt : $session;
my ($key) = $named_by =~ /(agent-key-[0-9]+)/;
$key = '' unless defined $key;
my $work = "$ENV{AGENT_RECORDS}/$key";
for my $folder ($work, "$work/starts") {
    mkdir $folder unless -d $folder;
}

sub write_text {
    my ($path, $mode, $text) = @_;
    open(my $file, $mode, $path) or die "cannot write $path: $!";
    print {$file} $text;
    close($file);
}

sub emit {
    print encode_json($_[0]) . "\n";
}

sub remember {
    write_text("$work/heard", '>>', encode_json($_[0]) . "\n");
}

my %announcements = (
    claude => sub {
        return {
            type => 'system', subtype => 'init', session_id => $_[0],
            slash_commands => ['compact'],
        };
    },
    codex => sub {
        return { type => 'thread.started', thread_id => $_[0] };
    },
    gemini => sub {
        return { type => 'init', session_id => $_[0] };
    },
);

my %spoken_texts = (
    claude => sub {
        my $block = { type => 'text', text => $_[0] };
        return { type => 'assistant', message => { content => [$block] } };
    },
    codex => sub {
        my $item = { type => 'agent_message', text => $_[0] };
        return { type => 'item.completed', item => $item };
    },
    gemini => sub {
        return {
            type => 'message', role => 'assistant', content => $_[0],
        };
    },
);

my %turn_ends = (
    claude => {
        type => 'result', subtype => 'success',
        is_error => JSON::PP::false,
    },
    codex => { type => 'turn.completed', usage => {} },
    gemini => { type => 'result', status => 'success' },
);

sub say_text {
    emit($spoken_texts{$program}->($_[0]));
}

sub use_tool {
    my ($tool, $input) = @_;
    $request_count += 1;
    my $call = "call-$$-$request_count";
    my $block = {
        type => 'tool_use', id => $call, name => $tool, input => $input,
    };
    emit({ type => 'assistant', message => { content => [$block] } });
    return $call;
}

sub answer_tool {
    my ($call, $text) = @_;
    my $block = {
        type => 'tool_result', tool_use_id => $call, content => $text,
    };
    emit({ type => 'user', message => { content => [$block] } });
}

sub end_turn {
    emit($turn_ends{$program});
}

sub hear_message {
    my ($message) = @_;
    remember({ message => $message });
    if ($message =~ m{^/}) {
        say_text("ran $message");
    } else {
        say_text("Understood: $message");
    }
}

sub hear_line {
    my ($line) = @_;
    if ($line->{type} eq 'user') {
        hear_message($line->{message}{content});
    } elsif ($line->{type} eq 'control_request') {
        my $answer = {
            subtype => 'success', request_id => $line->{request_id},
        };
        emit({ type => 'control_response', response => $answer });
        end_turn();
    }
}

sub ask_permission {
    my ($tool, $input) = @_;
    $request_count += 1;
    my $request_id = "request-$$-$request_count";
    my $request = {
        subtype => 'can_use_tool', tool_name => $tool, input => $input,
    };
    emit({
        type => 'control_request', request_id => $request_id,
        request => $request,
    });
    while ($is_input_open || @unhandled_lines) {
        push @unhandled_lines, read_input_lines();
        while (my $line = shift @unhandled_lines) {
            my $response = $line->{response};
            if ($response && $response->{request_id} eq $request_id) {
                return $response->{response};
            }
            hear_line($line);
        }
    }
    die 'the input closed before the answer';
}

sub run_command {
    my ($command) = @_;
    my $input = { command => $command };
    my $call = use_tool('Bash', $input);
    if ($reads_input) {
        my $permission = ask_permission('Bash', $input);
        if ($permission->{behavior} ne 'allow') {
            remember({ denied => $permission->{message} });
            answer_tool($call, $permission->{message});
            return;
        }
    }
    my $output = `$command`;
    remember({ ran => $command });
    answer_tool($call, $output);
}

sub ask_question {
    my ($order) = @_;
    my @options = map { { label => $_ } } @{ $order->{choices} };
    my $question = {
        question => $order->{question}, options => \@options,
    };
    my $permission =
        ask_permission('AskUserQuestion', { questions => [$question] });
    my $answers = $permission->{updatedInput}{answers};
    my $answer = $answers->{ $order->{question} };
    remember({ answer => $answer });
    say_text("Understood: $answer");
}

sub make_parent_folder {
    my @parts = split m{/}, $_[0];
    pop @parts;
    my $folder = '.';
    for my $part (@parts) {
        $folder .= "/$part";
        mkdir $folder unless -d $folder;
    }
}

sub write_file {
    my ($order) = @_;
    my ($path, $text) = ($order->{path}, $order->{text});
    my $input = { file_path => $path, content => $text };
    my $call = use_tool('Write', $input);
    make_parent_folder($path);
    write_text($path, '>', $text);
    answer_tool($call, 'written');
}

sub edit_file {
    my ($order) = @_;
    my ($path, $old, $new) = @{$order}{qw(path old new)};
    my $input = {
        file_path => $path, old_string => $old, new_string => $new,
    };
    my $call = use_tool('Edit', $input);
    return unless -f $path;
    open(my $file, '<', $path) or die "cannot read $path: $!";
    my $text = join '', <$file>;
    close($file);
    $text =~ s/\Q$old\E/$new/;
    write_text($path, '>', $text);
    answer_tool($call, 'edited');
}

my %actions = (
    run_command => sub { run_command($_[0]{command}) },
    begin_command => sub { use_tool('Bash', { command => $_[0]{command} }) },
    ask_question => \&ask_question,
    write_file => \&write_file,
    edit_file => \&edit_file,
    print_line => sub { print "$_[0]{line}\n" },
    say => sub { say_text($_[0]{text}) },
    finish => sub { end_turn(); $is_finished = 1 },
);

sub take_order {
    my $order_path = "$work/order";
    return unless -f $order_path;
    open(my $file, '<', $order_path) or die "cannot read the order: $!";
    my $order = decode_json(join '', <$file>);
    close($file);
    unlink $order_path;
    $actions{ $order->{order} }->($order);
}

my $start = "$work/starts/$$";
write_text("$start.program", '>', "$program\n");
write_text("$start.prompt", '>', "$prompt\n");
write_text("$start.arguments", '>', join("\n", @arguments) . "\n");
write_text("$start.status", '>', '');
write_text("$start.unfinished", '>', `pwd`);
rename("$start.unfinished", "$start.folder")
    or die "cannot name $start.folder: $!";
if ($session ne '' && unlink "$work/lost") {
    print STDERR "No conversation found with session ID: $session\n";
    exit 1;
}
emit($announcements{$program}->("$key-$$"));
if ($session ne '') {
    utf8::decode($prompt);
    hear_message($prompt);
    if (!$reads_input) {
        end_turn();
        $is_finished = 1;
    }
}

my $was_input_open = $is_input_open;
until ($is_finished || ($was_input_open && !$is_input_open)) {
    push @unhandled_lines, read_input_lines();
    while (my $line = shift @unhandled_lines) {
        hear_line($line);
    }
    take_order();
}
while ($is_input_open) {
    read_input_lines();
}
