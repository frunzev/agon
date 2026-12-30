import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/run_chat_values.dart';
import 'package:agent_orchestration/shared/data/models/agent_choice.dart';
import 'package:agent_orchestration/shared/data/rules/turn_choice.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../bridge/support/random_agent_choice_json.dart';
import '../../bridge/support/random_run_json.dart';

const int _messageCount = 8;

ChatMessage _choose(ChatAuthor author, AgentChoice? choice) {
  return ChatMessage(
    at: DateTime.utc(2026),
    author: author,
    text: 'go on',
    isError: false,
    waitingToSend: false,
    choice: choice,
  );
}

void main() {
  test('test_find_turn_choice_property_never_changes_the_agent', () {
    final Random random = seededRandom(91051);
    for (int i = 0; i < propertyIterations; i += 1) {
      final AgentChoice stepChoice = randomAgentChoice(random);
      final List<ChatMessage> messages = <ChatMessage>[
        for (int sent = 0; sent < _messageCount; sent += 1)
          decodeChatMessage(randomChatMessageJson(random)),
      ];

      final AgentChoice turnChoice = findTurnChoice(
        stepChoice: stepChoice,
        messages: messages,
      );

      expect(turnChoice.agent, stepChoice.agent);
    }
  });

  test('test_find_turn_choice_property_your_latest_choice_wins', () {
    final Random random = seededRandom(91052);
    for (int i = 0; i < propertyIterations; i += 1) {
      final AgentChoice stepChoice = randomAgentChoice(random);
      final AgentChoice latest = randomChoiceOf(random, stepChoice.agent);
      final AgentChoice ofAgent = randomChoiceOf(random, stepChoice.agent);

      final AgentChoice turnChoice = findTurnChoice(
        stepChoice: stepChoice,
        messages: <ChatMessage>[
          _choose(ChatAuthor.you, randomChoiceOf(random, stepChoice.agent)),
          _choose(ChatAuthor.you, latest),
          _choose(ChatAuthor.you, null),
          _choose(ChatAuthor.agent, ofAgent),
        ],
      );

      expect(turnChoice, latest);
    }
  });
}
