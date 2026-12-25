import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import '../support/random_inputs.dart';
import 'bound_features.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/scenario_running.dart';
import 'random_runner_literals.dart';
import 'tasks_beside_agon_steps.dart';
import 'tasks_ui_steps.dart';
import 'tasks_ui_world.dart';
import 'ui_scenarios.dart';

void main() {
  for (final Scenario scenario in selectUiScenarios(tasksFeatureFile)) {
    testWidgets(scenario.name, (WidgetTester tester) async {
      await runScenario<TasksUiWorld>(
        scenario: scenario,
        steps: listTasksSteps(),
        world: TasksUiWorld(tester: tester),
      );
    });
  }

  testWidgets('test_task_row_property_short_titles_fit_beside_agon', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1510601);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final TasksUiWorld world = TasksUiWorld(tester: tester);
      final String title = randomTaskTitle(random);
      world.addTask(title, 'waits for an approval');
      await keepAgonAtRight(world);

      await world.openTasks();

      expect(countTitleLines(world, title), 1);
    }
  });
}
