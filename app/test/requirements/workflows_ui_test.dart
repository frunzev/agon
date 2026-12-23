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
import 'workflows_ui_steps.dart';
import 'workflows_ui_world.dart';

const String _runningWorkflowScenario =
    "A running workflow shows each agent's runner";
const int _namesPerRunningWorkflow = 4;

typedef LiteralReplacements = Map<String, String> Function(Random random);

Future<void> _runWorkflowsUiScenario(WidgetTester tester, Scenario scenario) {
  return runScenario<WorkflowsUiWorld>(
    scenario: scenario,
    steps: listWorkflowsUiSteps(),
    world: WorkflowsUiWorld(tester: tester),
  );
}

Future<void> _runVariedScenarios(
  WidgetTester tester, {
  required String scenarioName,
  required Random random,
  required LiteralReplacements replaceLiterals,
}) async {
  final Scenario scenario = findWorkflowsUiScenario(scenarioName);
  for (int i = 0; i < widgetPropertyIterations; i += 1) {
    final Scenario variedScenario = varyScenarioLiterals(
      scenario,
      replaceLiterals(random),
    );
    await _runWorkflowsUiScenario(tester, variedScenario);
  }
}

Map<String, String> _replaceRunningWorkflowNames(Random random) {
  final List<String> names = randomDistinctTexts(
    random,
    count: _namesPerRunningWorkflow,
    generateText: randomRunnerName,
  );
  return <String, String>{
    'planner': names[0],
    'office-pc': names[1],
    'ios-builder': names[2],
    'mac-mini': names[3],
    'Release': randomTaskTitle(random),
  };
}

void main() {
  final Feature feature = loadRequirementFeature(workflowsFeatureFile);
  for (final Scenario scenario in selectTaggedScenarios(feature, uiTag)) {
    testWidgets(scenario.name, (WidgetTester tester) async {
      await _runWorkflowsUiScenario(tester, scenario);
    });
  }

  testWidgets('test_running_workflow_property_shows_each_agent_runner', (
    WidgetTester tester,
  ) async {
    await _runVariedScenarios(
      tester,
      scenarioName: _runningWorkflowScenario,
      random: seededRandom(150103),
      replaceLiterals: _replaceRunningWorkflowNames,
    );
  });
}
