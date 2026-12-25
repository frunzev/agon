import 'package:flutter_test/flutter_test.dart';

import 'bound_features.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/scenario_running.dart';
import 'project_files_list_ui_steps.dart';
import 'project_files_task_ui_steps.dart';
import 'project_files_ui_steps.dart';
import 'project_files_ui_world.dart';
import 'ui_scenarios.dart';

void main() {
  for (final Scenario scenario in selectUiScenarios(projectFilesFeatureFile)) {
    testWidgets(scenario.name, (WidgetTester tester) async {
      await runScenario<ProjectFilesUiWorld>(
        scenario: scenario,
        steps: const <ProjectFilesUiStep>[
          ...projectFilesSteps,
          ...projectFilesListSteps,
          ...projectFilesTaskSteps,
        ],
        world: ProjectFilesUiWorld(tester: tester),
      );
    });
  }
}
