import 'dart:math';

import 'package:agent_orchestration/features/tasks/use_terminal/terminal_session.dart';
import 'package:agent_orchestration/shared/data/models/runner_terminal.dart';
import 'package:agent_orchestration/shared/data/repository/terminal_repository.dart';
import 'package:agent_orchestration/shared/parts/submit_refusal.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/fakes.dart';
import '../../../support/random_inputs.dart';
import '../../../support/random_terminals.dart';
import '../../../support/recording_terminals.dart';
import '../../../support/watched_terminals.dart';

const int _mostTypedParts = 6;

WatchedTerminals _buildTerminals() {
  return WatchedTerminals(
    FakeTerminalRepository(
      homeLines: const <String>[''],
      taskLines: const <String>[''],
    ),
  );
}

RecordingTerminals _buildEndedTerminals(Random random) {
  return RecordingTerminals(
    shown: randomRunnerTerminal(random, isOpen: false),
  );
}

TerminalSession _startSession(Random random, TerminalRepository repository) {
  return TerminalSession(
    repository: repository,
    place: randomTerminalPlace(random),
  )..fitTo(randomTerminalSize(random));
}

void main() {
  test('test_type_property_everything_typed_arrives_once_in_order', () async {
    final Random random = seededRandom(66101);

    for (int i = 0; i < propertyIterations; i += 1) {
      final WatchedTerminals terminals = _buildTerminals();
      final TerminalSession session = _startSession(random, terminals);
      final StringBuffer expected = StringBuffer();
      for (int j = 0; j < random.nextInt(_mostTypedParts); j += 1) {
        final String part = randomText(random);
        expected.write(part);
        session.type(part);
        if (random.nextBool()) {
          await pumpEventQueue(times: random.nextInt(_mostTypedParts));
        }
      }
      await pumpEventQueue();

      expect(terminals.openTerminals.single.typedKeys, '$expected');
      session.dispose();
      await pumpEventQueue();
    }
  });

  test('test_type_property_a_long_paste_travels_in_bounded_parts', () async {
    final Random random = seededRandom(66102);
    final RecordingTerminals terminals = RecordingTerminals(
      shown: randomRunnerTerminal(random, isOpen: true),
    );
    final String paste =
        '\u{1f600}${randomText(random)}' * mostCharactersPerMessage;
    final TerminalSession session = _startSession(random, terminals);

    session.type(paste);
    session.dispose();
    await pumpEventQueue();

    expect(terminals.typed.join(), paste);
    for (final String part in terminals.typed) {
      expect(part.runes.length, lessThanOrEqualTo(mostCharactersPerMessage));
    }
  });

  test('test_type_property_an_ended_terminal_gets_nothing', () async {
    final Random random = seededRandom(66103);

    for (int i = 0; i < propertyIterations; i += 1) {
      final RecordingTerminals terminals = _buildEndedTerminals(random);
      final TerminalSession session = _startSession(random, terminals);
      await pumpEventQueue();
      session.type(randomText(random));
      await pumpEventQueue();

      expect(terminals.typed, isEmpty);
      expect(session.terminal, same(terminals.shown));
      session.dispose();
    }
  });

  test('test_fit_to_property_the_shell_gets_each_new_size_once', () async {
    final Random random = seededRandom(66104);

    for (int i = 0; i < propertyIterations; i += 1) {
      final RecordingTerminals terminals = _buildEndedTerminals(random);
      final TerminalPlace place = randomTerminalPlace(random);
      final TerminalSession session = TerminalSession(
        repository: terminals,
        place: place,
      );
      final TerminalSize first = randomTerminalSize(random);
      final TerminalSize last = randomTerminalSize(random);
      session
        ..fitTo(first)
        ..fitTo(first);
      await pumpEventQueue();
      session
        ..fitTo(last)
        ..fitTo(last);
      await pumpEventQueue();

      expect(terminals.places, <TerminalPlace>[place]);
      expect(terminals.sizes, <TerminalSize>[first, last]);
      session.dispose();
    }
  });

  test('test_fit_to_property_returning_to_the_sent_size_sends_none', () async {
    final Random random = seededRandom(66107);

    for (int i = 0; i < propertyIterations; i += 1) {
      final RecordingTerminals terminals = _buildEndedTerminals(random);
      final TerminalSession session = TerminalSession(
        repository: terminals,
        place: randomTerminalPlace(random),
      );
      final TerminalSize sentSize = randomTerminalSize(random);
      session.fitTo(sentSize);
      await pumpEventQueue();

      session
        ..fitTo(randomTerminalSize(random))
        ..fitTo(sentSize);
      await pumpEventQueue();

      expect(terminals.sizes, <TerminalSize>[sentSize]);
      session.dispose();
    }
  });

  test('test_dispose_property_an_opened_shell_is_always_closed', () async {
    final Random random = seededRandom(66105);

    for (int i = 0; i < propertyIterations; i += 1) {
      final WatchedTerminals terminals = _buildTerminals();
      final TerminalSession session = _startSession(random, terminals);
      await pumpEventQueue(times: random.nextInt(_mostTypedParts));
      session.dispose();
      await pumpEventQueue();

      expect(terminals.openTerminals, isEmpty);
    }
  });

  test('test_refusal_property_a_refused_terminal_says_why', () async {
    final Random random = seededRandom(66106);

    for (int i = 0; i < propertyIterations; i += 1) {
      final String reason = 'Because ${randomText(random)}';
      final TerminalSession session = _startSession(
        random,
        RefusingTerminals(reason: reason),
      );
      await pumpEventQueue();

      expect(session.refusal!.explanation, contains(reason));
      expect(session.terminal, isNull);
      session.dispose();
    }
  });

  test('test_refusal_property_a_refused_terminal_is_never_used', () async {
    final Random random = seededRandom(66108);

    for (int i = 0; i < propertyIterations; i += 1) {
      final TerminalSession session = _startSession(
        random,
        RefusingTerminals(reason: 'Because ${randomText(random)}'),
      );
      await pumpEventQueue();
      final SubmitRefusal? refusal = session.refusal;

      session
        ..fitTo(randomTerminalSize(random))
        ..type('a${randomText(random)}');
      await pumpEventQueue();

      expect(refusal, isNotNull);
      expect(session.refusal, same(refusal));
      session.dispose();
    }
  });
}
