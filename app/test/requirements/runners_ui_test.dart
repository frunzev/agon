import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import '../support/random_inputs.dart';
import 'bound_features.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/literal_variation.dart';
import 'gherkin/requirement_files.dart';
import 'gherkin/scenario_running.dart';
import 'gherkin/tag_selection.dart';
import 'random_runner_literals.dart';
import 'runners_ui_steps.dart';
import 'runners_ui_world.dart';

const String _listingScenario = 'The app lists every paired runner';
const String _runningTasksScenario =
    'The app shows every running task with its runner';
const String _deadRunnerScenario =
    'The app shows the dead runner and where work went on';

Future<void> _runRunnersUiScenario(WidgetTester tester, Scenario scenario) {
  return runScenario<RunnersUiWorld>(
    scenario: scenario,
    steps: listRunnersUiSteps(),
    world: RunnersUiWorld(tester: tester),
  );
}

Future<void> _runVariedScenarios(
  WidgetTester tester, {
  required String scenarioName,
  required Random random,
}) async {
  final Scenario scenario = findRunnersUiScenario(scenarioName);
  for (int i = 0; i < widgetPropertyIterations; i += 1) {
    final Scenario variedScenario = varyScenarioLiterals(
      scenario,
      randomRunnerLiteralReplacements(random),
    );
    await _runRunnersUiScenario(tester, variedScenario);
  }
}

void main() {
  final Feature feature = loadRequirementFeature(runnersFeatureFile);
  for (final Scenario scenario in selectTaggedScenarios(feature, uiTag)) {
    testWidgets(scenario.name, (WidgetTester tester) async {
      await _runRunnersUiScenario(tester, scenario);
    });
  }

  testWidgets('test_listing_paired_runners_property_lists_every_runner', (
    WidgetTester tester,
  ) async {
    await _runVariedScenarios(
      tester,
      scenarioName: _listingScenario,
      random: seededRandom(140101),
    );
  });

  testWidgets('test_running_tasks_property_show_their_runner', (
    WidgetTester tester,
  ) async {
    await _runVariedScenarios(
      tester,
      scenarioName: _runningTasksScenario,
      random: seededRandom(140102),
    );
  });

  testWidgets('test_dead_runner_property_shows_where_work_went_on', (
    WidgetTester tester,
  ) async {
    await _runVariedScenarios(
      tester,
      scenarioName: _deadRunnerScenario,
      random: seededRandom(140103),
    );
  });
}
