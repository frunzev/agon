import 'dart:math';

import 'package:agent_orchestration/shared/data/models/agent_choice.dart';
import 'package:agent_orchestration/shared/data/models/agent_kind.dart';
import 'package:agent_orchestration/shared/data/models/agon_chat.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../shared/bridge/support/random_agent_choice_json.dart';
import '../../../support/random_inputs.dart';
import 'support/agon_session_rig.dart';

const int _sessionIterations = 8;

Future<void> _sendWithChoice(
  WidgetTester tester,
  AgonSessionRig rig,
  Random random,
  AgentChoice choice,
) async {
  await rig.session.sendUserMessage(
    randomText(random),
    navigation: rig.navigation,
    choice: choice,
  );
  await tester.pump();
}

void main() {
  testWidgets('test_send_user_message_property_same_agent_keeps_the_chat', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(91081);
    for (int i = 0; i < _sessionIterations; i += 1) {
      final AgonSessionRig rig = AgonSessionRig();
      final AgentChoice first = randomAgentChoice(random);
      final AgentChoice next = randomChoiceOf(random, first.agent);

      await _sendWithChoice(tester, rig, random, first);
      await _sendWithChoice(tester, rig, random, next);

      final AgonChat chat = rig.dependencies.agonRepository.chat!;
      expect(chat.answers, hasLength(2));
      expect(chat.choice, next);
    }
  });

  testWidgets('test_send_user_message_property_another_agent_starts_anew', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(91082);
    for (int i = 0; i < _sessionIterations; i += 1) {
      final AgonSessionRig rig = AgonSessionRig();
      final AgentChoice first = randomAgentChoice(random);
      final List<AgentKind> otherAgents = <AgentKind>[
        for (final AgentKind agent in AgentKind.values)
          if (agent != first.agent) agent,
      ];
      final AgentChoice next = randomChoiceOf(
        random,
        pickOne(random, otherAgents),
      );
      if (random.nextBool()) {
        rig.agon.keepWorking();
      }

      await _sendWithChoice(tester, rig, random, first);
      await _sendWithChoice(tester, rig, random, next);

      final AgonChat chat = rig.dependencies.agonRepository.chat!;
      expect(chat.messages, hasLength(2));
      expect(chat.choice, next);
    }
  });
}
