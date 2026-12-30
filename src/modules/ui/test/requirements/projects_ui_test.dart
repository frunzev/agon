import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import '../support/random_inputs.dart';
import '../support/screens/random_page_windows.dart';
import 'bound_features.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/scenario_running.dart';
import 'page_ui_steps.dart';
import 'project_icon_ui_steps.dart';
import 'projects_ui_steps.dart';
import 'projects_ui_world.dart';
import 'ui_scenarios.dart';

void main() {
  for (final Scenario scenario in selectUiScenarios(addProjectFeatureFile)) {
    testWidgets(scenario.name, (WidgetTester tester) async {
      await runScenario<ProjectsUiWorld>(
        scenario: scenario,
        steps: listProjectsSteps(),
        world: ProjectsUiWorld(tester: tester),
      );
    });
  }

  testWidgets('test_project_page_property_icons_open_its_own_pages', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1820261);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final ProjectsUiWorld world = ProjectsUiWorld(tester: tester);
      world.app.windowSize = randomPageWindowSize(random);
      final String projectName = 'project-${random.nextInt(1000)}';

      await world.openProject(projectName);
      expectIconOnly(world, 'Browse files');
      expectIconOnly(world, 'Requirements');

      await pressOn(tester, findPressable('Browse files'));
      await expectFilesOpen(world, projectName);

      await world.openProject(projectName);
      await pressOn(tester, findPressable('Requirements'));
      await expectRequirementsOpen(world, projectName);
    }
  });
}
