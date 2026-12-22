import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/models/agent_login.dart';
import 'package:agent_orchestration/data/models/runner.dart';

import '../../support/random_inputs.dart';
import 'support/agent_login_inputs.dart';
import 'support/agent_login_steps.dart';
import 'support/maybe_open_terminals.dart';

const String _typePrefix = 'test_fake_agent_login_repository';
const int _longestTyping = 6;

void main() {
  test(
    '${_typePrefix}_close_terminal_property_removes_any_terminal',
    () async {
      final Random random = seededRandom(63508);

      for (int i = 0; i < propertyIterations; i += 1) {
        final FakeAgentLoginRepository repository =
            await buildLoginMaybeInTerminal(random);
        final AgentLoginStatus? statusBefore = repository.findStatus();

        await repository.closeTerminal();

        expect(repository.findTerminal(), isNull);
        expectSameLoginStatus(repository.findStatus(), statusBefore);
      }
    },
  );

  test('${_typePrefix}_close_terminal_property_is_idempotent', () async {
    final Random random = seededRandom(63509);

    for (int i = 0; i < propertyIterations; i += 1) {
      final CountedRepository counted = buildCountedRepository(
        randomAgentLoginStatus(random),
      );
      final int closings = 1 + random.nextInt(_longestTyping);

      for (int closing = 0; closing < closings; closing += 1) {
        await counted.repository.closeTerminal();
      }

      expect(counted.repository.findTerminal(), isNull);
      expect(counted.notifications.count, closings);
    }
  });

  test('${_typePrefix}_close_terminal_property_allows_a_new_login', () async {
    final Random random = seededRandom(63510);

    for (int i = 0; i < propertyIterations; i += 1) {
      final FakeAgentLoginRepository repository = FakeAgentLoginRepository(
        status: randomAgentLoginStatus(random),
      );
      await repository.openTerminal(pickOne(random, AgentPlace.values));
      await repository.closeTerminal();
      final AgentPlace place = pickOne(random, AgentPlace.values);

      await repository.openTerminal(place);

      expect(repository.findTerminal()?.place, place);
      expect(repository.findTerminal()?.state, LoginTerminalState.running);
    }
  });
}
