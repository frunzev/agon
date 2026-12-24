import 'package:flutter_test/flutter_test.dart';

import 'bound_features.dart';
import 'built_scenarios.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/scenario_running.dart';
import 'task_window_diff_steps.dart';
import 'task_window_log_steps.dart';
import 'task_window_page_steps.dart';
import 'task_window_ui_world.dart';
import 'task_window_work_steps.dart';

void main() {
  for (final Scenario scenario in selectBuiltUiScenarios(
    taskWindowFeatureFile,
  )) {
    testWidgets(scenario.name, (WidgetTester tester) async {
      await runScenario<TaskWindowUiWorld>(
        scenario: scenario,
        steps: const <TaskWindowUiStep>[
          ...taskWindowPageSteps,
          ...taskWindowLogSteps,
          ...taskWindowDiffSteps,
          ...taskWindowWorkSteps,
        ],
        world: TaskWindowUiWorld(tester: tester),
      );
    });
  }
}
