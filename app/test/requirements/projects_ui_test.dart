import 'package:flutter_test/flutter_test.dart';

import 'bound_features.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/scenario_running.dart';
import 'projects_ui_steps.dart';
import 'projects_ui_world.dart';
import 'ui_scenarios.dart';

void main() {
  for (final Scenario scenario in selectUiScenarios(projectsFeatureFile)) {
    testWidgets(scenario.name, (WidgetTester tester) async {
      await runScenario<ProjectsUiWorld>(
        scenario: scenario,
        steps: listProjectsSteps(),
        world: ProjectsUiWorld(tester: tester),
      );
    });
  }
}
