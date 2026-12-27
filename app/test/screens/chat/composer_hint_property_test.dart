import 'dart:math';

import 'package:agent_orchestration/screens/chat/composer_hint.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';

void main() {
  test('test_describe_idle_agent_hint_property_names_the_agent', () {
    final Random random = seededRandom(6601);

    for (int i = 0; i < propertyIterations; i += 1) {
      final String agentName = randomWordPhrase(random);

      expect(describeIdleAgentHint(agentName), contains(agentName));
    }
  });

  test('test_describe_working_agent_hint_property_differs_from_idle', () {
    final Random random = seededRandom(6602);

    for (int i = 0; i < propertyIterations; i += 1) {
      final String agentName = randomWordPhrase(random);

      final String workingHint = describeWorkingAgentHint(agentName);

      expect(workingHint, contains(agentName));
      expect(workingHint, isNot(describeIdleAgentHint(agentName)));
    }
  });
}
