import 'package:flutter_test/flutter_test.dart';

import 'bound_features.dart';
import 'built_scenarios.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/scenario_running.dart';
import 'tasks_ui_steps.dart';
import 'tasks_ui_world.dart';

void main() {
  for (final Scenario scenario in selectBuiltUiScenarios(tasksFeatureFile)) {
    testWidgets(scenario.name, (WidgetTester tester) async {
      await runScenario<TasksUiWorld>(
        scenario: scenario,
        steps: listTasksSteps(),
        world: TasksUiWorld(tester: tester),
      );
    });
  }
}
