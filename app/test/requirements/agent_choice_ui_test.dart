import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import '../support/random_inputs.dart';
import 'agent_choice_line_steps.dart';
import 'agent_choice_ui_steps.dart';
import 'bound_features.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/scenario_running.dart';
import 'main_agent_ui_world.dart';
import 'ui_scenarios.dart';

const int _shortestWideName = 200;
const int _wideNameSpan = 400;

void main() {
  for (final Scenario scenario in selectUiScenarios(agentChoiceFeatureFile)) {
    testWidgets(scenario.name, (WidgetTester tester) async {
      await runScenario<MainAgentUiWorld>(
        scenario: scenario,
        steps: listAgentChoiceSteps(),
        world: MainAgentUiWorld(tester: tester),
      );
    });
  }

  testWidgets('test_message_box_property_last_choice_is_always_reachable', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1510501);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final MainAgentUiWorld world = MainAgentUiWorld(tester: tester);
      final int nameLength = _shortestWideName + random.nextInt(_wideNameSpan);

      await openBoxWithModelNamed(world, 'M' * nameLength);
      expect(measureHiddenChoices(tester), isPositive);
      await scrollToLastChoice(tester);

      expect(measureHiddenChoices(tester), lessThanOrEqualTo(0));
    }
  });
}
