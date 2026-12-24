import 'dart:math';

import 'package:agent_orchestration/bridge/codecs/device_values.dart';
import 'package:agent_orchestration/data/clock.dart';
import 'package:agent_orchestration/data/fakes/fake_agent_login_repository.dart';
import 'package:agent_orchestration/data/fakes/fake_agon_repository.dart';
import 'package:agent_orchestration/data/models/agent_choice.dart';
import 'package:agent_orchestration/data/models/agent_login.dart';
import 'package:agent_orchestration/data/models/agent_place.dart';
import 'package:agent_orchestration/data/models/agon_action.dart';
import 'package:agent_orchestration/data/models/agon_chat.dart';
import 'package:agent_orchestration/data/repository/people_facing_refusal.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../bridge/support/random_agent_choice_json.dart';
import '../../bridge/support/random_catalog_json.dart';
import '../../support/random_inputs.dart';

String? _answerNothing(String message) => null;

Future<Object?> _findNothing(AgonAction action) async => null;

FakeAgonRepository _buildAgon() {
  return FakeAgonRepository(
    clock: const SystemClock(),
    answer: _answerNothing,
    lookUp: _findNothing,
  );
}

void main() {
  test('test_send_message_property_an_agon_chat_keeps_its_runner', () async {
    final Random random = seededRandom(91091);
    for (int i = 0; i < propertyIterations; i += 1) {
      final FakeAgonRepository agon = _buildAgon();
      final AgentChoice first = randomAgentChoice(random);
      final AgentChoice next = randomChoiceOf(random, first.agent);
      final RunnerTarget runner = decodeRunnerTarget(
        randomRunnerTargetJson(random),
      );

      await agon.sendMessage('first', choice: first, runnerOfNewChat: runner);
      await agon.sendMessage('second', choice: next);

      final AgonChat chat = agon.chat!;
      expect(chat.choice, next);
      expect(chat.runsOn, runner);
      expect(chat.messages, hasLength(2));
    }
  });

  test('test_send_message_property_an_open_chat_keeps_its_agent', () async {
    final Random random = seededRandom(91092);
    for (int i = 0; i < propertyIterations; i += 1) {
      final FakeAgonRepository agon = _buildAgon();
      final AgentChoice first = randomAgentChoice(random);
      final AgentChoice other = randomAgentChoice(random);
      await agon.sendMessage('first', choice: first);

      final Future<void> sending = agon.sendMessage('second', choice: other);

      if (other.agent == first.agent) {
        await sending;
        expect(agon.chat!.choice, other);
      } else {
        await expectLater(sending, throwsA(isA<PeopleFacingRefusal>()));
        expect(agon.chat!.choice, first);
      }
    }
  });

  test('test_stop_property_ends_only_a_turn_that_works', () async {
    final Random random = seededRandom(91094);
    for (int i = 0; i < propertyIterations; i += 1) {
      final FakeAgonRepository agon = _buildAgon();
      await expectLater(agon.stop(), throwsA(isA<PeopleFacingRefusal>()));
      final AgentChoice choice = randomAgentChoice(random);
      final String message = 'ask ${randomText(random)}';
      await agon.sendMessage(message, choice: choice);

      await agon.stop();

      expect(agon.chat!.turn, AgonTurn.stopped);
      expect(agon.chat!.messages.single.text, message);
      expect(agon.chat!.choice, choice);
      await expectLater(agon.stop(), throwsA(isA<PeopleFacingRefusal>()));
    }
  });

  test('test_open_terminal_property_every_agent_logs_in_here', () async {
    for (final AgentKind agent in AgentKind.values) {
      final FakeAgentLoginRepository logins = FakeAgentLoginRepository(
        status: null,
      );

      await logins.openTerminal(agent, AgentPlace.localProcess);

      expect(logins.findTerminal()!.agent, agent);
      expect(logins.findTerminal()!.state, LoginTerminalState.running);
    }
  });

  test('test_open_terminal_property_only_claude_logs_in_for_docker', () async {
    for (final AgentKind agent in AgentKind.values) {
      final FakeAgentLoginRepository logins = FakeAgentLoginRepository(
        status: null,
      );

      final Future<void> opening = logins.openTerminal(
        agent,
        AgentPlace.container,
      );

      if (agent == AgentKind.claudeCode) {
        await opening;
        expect(logins.findTerminal()!.place, AgentPlace.container);
      } else {
        await expectLater(opening, throwsA(isA<PeopleFacingRefusal>()));
        expect(logins.findTerminal(), isNull);
      }
    }
  });
}
