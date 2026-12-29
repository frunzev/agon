import 'dart:math';

import 'gherkin/feature_model.dart';
import 'gherkin/literal_variation.dart';
import 'random_runner_literals.dart';

const String _laptopLiteral = 'laptop';
const int _variedRunnerCount = 2;

Scenario varyLaptopAndOtherRunner(
  Random random,
  Scenario scenario, {
  required String otherRunnerLiteral,
}) {
  final List<String> names = randomDistinctTexts(
    random,
    count: _variedRunnerCount,
    generateText: randomRunnerName,
  );
  return varyScenarioLiterals(scenario, <String, String>{
    _laptopLiteral: names.first,
    otherRunnerLiteral: names.last,
  });
}
