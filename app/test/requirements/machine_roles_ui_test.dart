import 'dart:math';

import 'package:flutter/foundation.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/random_inputs.dart';
import 'bound_features.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/literal_variation.dart';
import 'gherkin/requirement_files.dart';
import 'gherkin/scenario_running.dart';
import 'gherkin/tag_selection.dart';
import 'machine_roles_ui_steps.dart';
import 'machine_roles_ui_world.dart';
import 'random_runner_literals.dart';

const String _machineLiteral = 'home-pc';
const String _screenScenario = "Only a client machine shows the app's screens";
const String _roleChangeScenario =
    'The user picks the new role in the list of devices';
const List<String> _screenRowValues = <String>[
  'Client, shows tasks and approvals',
  'Both, shows tasks and approvals',
  'Runner, shows only its runner status',
];

Future<void> _runMachineRolesUiScenario(
  WidgetTester tester,
  Scenario scenario,
) async {
  try {
    await runScenario<MachineRolesUiWorld>(
      scenario: scenario,
      steps: listMachineRolesUiSteps(),
      world: MachineRolesUiWorld(tester: tester),
    );
  } finally {
    debugDefaultTargetPlatformOverride = null;
  }
}

void main() {
  final Feature feature = loadRequirementFeature(machineRolesFeatureFile);
  for (final Scenario scenario in selectTaggedScenarios(feature, uiTag)) {
    testWidgets(scenario.name, (WidgetTester tester) async {
      await _runMachineRolesUiScenario(tester, scenario);
    });
  }

  testWidgets('test_role_screens_property_follow_the_paired_role', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(150101);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final String rowValues = pickOne(random, _screenRowValues);
      final Scenario scenario = findMachineRolesUiScenario(
        '$_screenScenario ($rowValues)',
      );
      final Scenario variedScenario = varyScenarioLiterals(
        scenario,
        <String, String>{_machineLiteral: randomRunnerName(random)},
      );
      await _runMachineRolesUiScenario(tester, variedScenario);
    }
  });

  testWidgets('test_change_role_property_lists_any_device_with_its_new_role', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(150102);
    final Scenario scenario = findMachineRolesUiScenario(_roleChangeScenario);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final Scenario variedScenario = varyScenarioLiterals(
        scenario,
        <String, String>{_machineLiteral: randomRunnerName(random)},
      );
      await _runMachineRolesUiScenario(tester, variedScenario);
    }
  });
}
