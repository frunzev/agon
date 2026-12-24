import 'package:flutter_test/flutter_test.dart';

import 'agent_choice_ui_steps.dart';
import 'bound_features.dart';
import 'built_scenarios.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/scenario_running.dart';
import 'main_agent_ui_world.dart';

void main() {
  for (final Scenario scenario in selectBuiltUiScenarios(
    agentChoiceFeatureFile,
  )) {
    testWidgets(scenario.name, (WidgetTester tester) async {
      await runScenario<MainAgentUiWorld>(
        scenario: scenario,
        steps: listAgentChoiceSteps(),
        world: MainAgentUiWorld(tester: tester),
      );
    });
  }
}
