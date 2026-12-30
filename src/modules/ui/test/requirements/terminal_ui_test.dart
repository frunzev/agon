import 'package:flutter_test/flutter_test.dart';

import 'bound_features.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/scenario_running.dart';
import 'task_terminal_ui_steps.dart';
import 'terminal_typing_ui_steps.dart';
import 'terminal_ui_steps.dart';
import 'terminal_ui_world.dart';
import 'ui_scenarios.dart';

void main() {
  for (final Scenario scenario in selectUiScenarios(terminalFeatureFile)) {
    testWidgets(scenario.name, (WidgetTester tester) async {
      await runScenario<TerminalUiWorld>(
        scenario: scenario,
        steps: const <TerminalUiStep>[
          ...runnerTerminalSteps,
          ...terminalTypingSteps,
          ...taskTerminalSteps,
        ],
        world: TerminalUiWorld(tester: tester),
      );
    });
  }
}
