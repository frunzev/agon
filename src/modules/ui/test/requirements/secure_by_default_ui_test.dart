import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import '../support/random_inputs.dart';
import 'bound_features.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/requirement_files.dart';
import 'gherkin/scenario_running.dart';
import 'gherkin/tag_selection.dart';
import 'secure_by_default_ui_steps.dart';
import 'secure_by_default_ui_world.dart';
import 'two_runner_scenarios.dart';

const String _pairingScenario =
    'Pairing asks for no keys, certificates or passwords';

Future<void> _runSecureByDefaultUiScenario(
  WidgetTester tester,
  Scenario scenario,
) {
  return runScenario<SecureByDefaultUiWorld>(
    scenario: scenario,
    steps: listSecureByDefaultUiSteps(),
    world: SecureByDefaultUiWorld(tester: tester),
  );
}

void main() {
  final Feature feature = loadRequirementFeature(secureByDefaultFeatureFile);
  for (final Scenario scenario in selectTaggedScenarios(feature, uiTag)) {
    testWidgets(scenario.name, (WidgetTester tester) async {
      await _runSecureByDefaultUiScenario(tester, scenario);
    });
  }

  testWidgets('test_pairing_scenario_property_no_machine_is_asked_a_secret', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(170101);
    final Scenario scenario = findSecureByDefaultUiScenario(_pairingScenario);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final Scenario variedScenario = varyLaptopAndOtherRunner(
        random,
        scenario,
        otherRunnerLiteral: 'office-pc',
      );
      await _runSecureByDefaultUiScenario(tester, variedScenario);
    }
  });
}
