import 'feature_model.dart';
import 'literal_replacement.dart';

final class EmptyLiteral implements Exception {
  const EmptyLiteral();

  @override
  String toString() => 'a literal to vary cannot be empty';
}

Scenario varyScenarioLiterals(
  Scenario scenario,
  Map<String, String> replacements,
) {
  if (replacements.containsKey('')) {
    throw const EmptyLiteral();
  }
  return replaceScenarioLiterals(scenario, replacements);
}
