import 'dart:math';

import 'package:agent_orchestration/features/agents/connect_agent/agent_login_text.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../shared/bridge/support/hostile_texts.dart';
import '../../../support/random_inputs.dart';

void main() {
  test('test_agent_login_description_constructor_property_keeps_every_'
      'field', () {
    final Random random = seededRandom(91501);

    for (int i = 0; i < propertyIterations; i += 1) {
      final String statusText = randomHostileText(random);
      final String detail = randomHostileText(random);
      final bool isReady = random.nextBool();

      final AgentLoginDescription description = AgentLoginDescription(
        statusText: statusText,
        detail: detail,
        isReady: isReady,
      );

      expect(description.statusText, statusText);
      expect(description.detail, detail);
      expect(description.isReady, isReady);
    }
  });
}
