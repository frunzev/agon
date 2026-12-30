import 'feature_model.dart';

List<Scenario> selectTaggedScenarios(Feature feature, String tag) {
  final List<Scenario> taggedScenarios = <Scenario>[];
  for (final Rule rule in feature.rules) {
    for (final Scenario scenario in rule.scenarios) {
      if (scenario.tags.contains(tag)) {
        taggedScenarios.add(scenario);
      }
    }
  }
  return taggedScenarios;
}
