import 'dart:math';

import 'package:agent_orchestration/features/projects/review_requirements/requirement_text.dart';
import 'package:agent_orchestration/shared/data/models/requirement_review.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/random_inputs.dart';
import 'bound_features.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/literal_variation.dart';
import 'gherkin/scenario_running.dart';
import 'random_runner_literals.dart';
import 'requirements_page_ui_steps.dart';
import 'requirements_page_ui_world.dart';
import 'ui_scenarios.dart';

const String _firstTitle = 'A failed task runs again';
const String _secondTitle = 'A phone joins with a code';
const String _importance = 'High';
const String _feature = 'pairing.feature';

Future<void> _runRequirementsPageScenario(
  WidgetTester tester,
  Scenario scenario,
) {
  return runScenario<RequirementsPageUiWorld>(
    scenario: scenario,
    steps: requirementsPageSteps,
    world: RequirementsPageUiWorld(tester: tester),
  );
}

void main() {
  final List<Scenario> scenarios = selectUiScenarios(
    requirementsPageFeatureFile,
  );
  for (final Scenario scenario in scenarios) {
    testWidgets(scenario.name, (WidgetTester tester) async {
      await _runRequirementsPageScenario(tester, scenario);
    });
  }

  testWidgets('test_requirements_board_property_works_for_any_literals', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1833001);
    for (final Scenario scenario in scenarios) {
      final List<String> titles = randomDistinctTexts(
        random,
        count: 2,
        generateText: randomTaskTitle,
      );
      final RequirementImportance importance = pickOne(
        random,
        RequirementImportance.values,
      );
      final Scenario variedScenario = varyScenarioLiterals(
        scenario,
        <String, String>{
          _firstTitle: titles.first,
          _secondTitle: titles.last,
          _importance: labelImportance(importance),
          _feature: '${randomRunnerName(random)}.feature',
        },
      );

      await _runRequirementsPageScenario(tester, variedScenario);
    }
  });
}
