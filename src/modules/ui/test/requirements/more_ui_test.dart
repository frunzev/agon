import 'dart:math';

import 'package:agent_orchestration/shared/data/models/workspace.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:flutter_test/flutter_test.dart';

import '../features/main_window/settings/support/settings_screen_harness.dart';
import '../support/app_harness.dart';
import '../support/random_inputs.dart';
import '../support/screens/random_page_windows.dart';
import 'bound_features.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/scenario_running.dart';
import 'main_agent_ui_world.dart';
import 'more_ui_steps.dart';
import 'ui_scenarios.dart';

const String _switchEntry = 'Switch workspace';

void main() {
  for (final Scenario scenario in selectUiScenarios(moreFeatureFile)) {
    testWidgets(scenario.name, (WidgetTester tester) async {
      await runScenario<MainAgentUiWorld>(
        scenario: scenario,
        steps: moreSteps,
        world: MainAgentUiWorld(tester: tester),
      );
    });
  }

  testWidgets('test_more_screen_property_names_every_chosen_workspace', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1833301);
    final MainAgentUiWorld world = MainAgentUiWorld(tester: tester);
    world.windowSize = phoneSize;
    final List<Workspace> workspaces = await createRandomWorkspaces(
      random,
      world.dependencies,
    );
    await world.openApp(const SectionRoute(AppSection.tasks));

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final String chosenName = pickOne(random, workspaces).name;
      await openFromMore(world, _switchEntry);
      await chooseListedWorkspace(world, chosenName);

      await checkMoreNames(world, chosenName);
    }
  });

  testWidgets('test_open_section_property_no_window_shows_an_audit_log', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1833302);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final MainAgentUiWorld world = MainAgentUiWorld(tester: tester);
      world.windowSize = randomPageWindowSize(random);

      await world.openApp(SectionRoute(pickOne(random, AppSection.values)));

      expectNoAuditLog();
    }
  });
}
