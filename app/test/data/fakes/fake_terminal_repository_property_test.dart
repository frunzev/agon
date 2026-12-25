import 'dart:math';

import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/runner_terminal.dart';
import 'package:agent_orchestration/data/repository/people_facing_refusal.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';
import '../../support/random_terminals.dart';

FakeTerminalRepository _buildTerminals() {
  return FakeTerminalRepository(
    homeLines: const <String>['home'],
    taskLines: const <String>['task'],
  );
}

void main() {
  test('test_open_property_each_terminal_is_its_own', () async {
    final Random random = seededRandom(66801);
    final FakeTerminalRepository terminals = _buildTerminals();
    final Set<TerminalId> openedIds = <TerminalId>{};

    for (int i = 0; i < propertyIterations; i += 1) {
      final TerminalPlace place = randomTerminalPlace(random);
      final TerminalId terminalId = await terminals.open(
        place: place,
        size: randomTerminalSize(random),
      );
      openedIds.add(terminalId);

      final RunnerTerminal shown = await terminals.readNewerThan(
        terminalId: terminalId,
        seenVersion: 0,
      );
      final String expected = place.runId == null ? 'home' : 'task';
      expect(shown.lines, <String>[expected]);
    }
    expect(openedIds, hasLength(propertyIterations));
  });

  test('test_read_newer_than_property_waits_for_the_next_change', () async {
    final Random random = seededRandom(66802);

    for (int i = 0; i < propertyIterations; i += 1) {
      final FakeTerminalRepository terminals = _buildTerminals();
      final TerminalId terminalId = await terminals.open(
        place: randomTerminalPlace(random),
        size: randomTerminalSize(random),
      );
      final RunnerTerminal first = await terminals.readNewerThan(
        terminalId: terminalId,
        seenVersion: 0,
      );
      final Future<RunnerTerminal> next = terminals.readNewerThan(
        terminalId: terminalId,
        seenVersion: first.version,
      );
      final String keys = randomText(random);
      await terminals.type(terminalId: terminalId, keys: keys);

      expect((await next).version, greaterThan(first.version));
      expect((await next).lines.join(), '${first.lines.join()}$keys');
    }
  });

  test('test_close_property_a_closed_terminal_refuses_everything', () async {
    final Random random = seededRandom(66803);

    for (int i = 0; i < propertyIterations; i += 1) {
      final FakeTerminalRepository terminals = _buildTerminals();
      final TerminalSize size = randomTerminalSize(random);
      final TerminalId terminalId = await terminals.open(
        place: randomTerminalPlace(random),
        size: size,
      );
      await terminals.close(terminalId);

      await expectLater(
        terminals.type(terminalId: terminalId, keys: randomText(random)),
        throwsA(isA<PeopleFacingRefusal>()),
      );
      await expectLater(
        terminals.resize(terminalId: terminalId, size: size),
        throwsA(isA<PeopleFacingRefusal>()),
      );
    }
  });
}
