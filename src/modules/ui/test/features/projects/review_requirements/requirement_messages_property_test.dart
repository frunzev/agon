import 'dart:math';

import 'package:agent_orchestration/features/projects/review_requirements/requirement_messages.dart';
import 'package:agent_orchestration/features/projects/review_requirements/requirement_scenarios.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import 'support/random_requirements.dart';

void main() {
  test('test_build_messages_property_name_the_scenario_and_its_file', () {
    final Random random = seededRandom(731401);

    for (int i = 0; i < propertyIterations; i += 1) {
      final RequirementScenario scenario = randomScenario(random, number: i);
      final List<String> messages = <String>[
        buildAskAgonMessage(scenario),
        buildDeleteRequestMessage(scenario),
      ];

      for (final String message in messages) {
        expect(message, contains('"${scenario.name}"'));
        expect(message, contains(' ${scenario.path}'));
      }
      expect(messages.toSet().length, messages.length);
    }
  });
}
