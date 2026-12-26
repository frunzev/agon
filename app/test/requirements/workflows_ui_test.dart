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

const String _signingRequestScenario = 'The request says what the change adds';
const String _timeLimitScenario = 'A new time limit shows in hours';
const String _newSiteScenario =
    'A new site shows as a site the step can reach';
const String _signedVersionScenario =
    'The change says which version runs until it is signed';
const int _largestHourCount = 99;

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

Map<String, String> _replaceTimeLimits(Random random) {
  final int before = 1 + random.nextInt(_largestHourCount);
  final int after = _largestHourCount + 1 + random.nextInt(_largestHourCount);
  return <String, String>{
    '2h': '${before}h',
    '6h': '${after}h',
    '2 h, now 6 h': '$before h, now $after h',
  };
}

Map<String, String> _replaceSites(Random random) {
  final String site = 'site-${random.nextInt(1000)}.co';
  return <String, String>{
    'huggingface.co': site,
    'Can now reach huggingface.co': 'Can now reach $site',
  };
}

Map<String, String> _replaceRequestedSite(Random random) {
  final String site = 'site-${random.nextInt(1000)}.co';
  return <String, String>{
    'huggingface.co': site,
    'Adds huggingface.co to its network allowlist':
        'Adds $site to its network allowlist',
  };
}

Map<String, String> _replaceWorkflowName(Random random) {
  return <String, String>{'Release': randomTaskTitle(random)};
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

  testWidgets('test_new_time_limit_property_shows_both_times', (
    WidgetTester tester,
  ) async {
    await _runVariedScenarios(
      tester,
      scenarioName: _timeLimitScenario,
      random: seededRandom(150104),
      replaceLiterals: _replaceTimeLimits,
    );
  });

  testWidgets('test_new_site_property_shows_as_reachable', (
    WidgetTester tester,
  ) async {
    await _runVariedScenarios(
      tester,
      scenarioName: _newSiteScenario,
      random: seededRandom(150105),
      replaceLiterals: _replaceSites,
    );
  });

  testWidgets('test_signed_version_property_any_workflow_keeps_running', (
    WidgetTester tester,
  ) async {
    await _runVariedScenarios(
      tester,
      scenarioName: _signedVersionScenario,
      random: seededRandom(150106),
      replaceLiterals: _replaceWorkflowName,
    );
  });

  testWidgets('test_signing_request_property_names_any_added_site', (
    WidgetTester tester,
  ) async {
    await _runVariedScenarios(
      tester,
      scenarioName: _signingRequestScenario,
      random: seededRandom(150107),
      replaceLiterals: _replaceRequestedSite,
    );
  });
}
