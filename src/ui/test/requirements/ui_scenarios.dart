import 'bound_features.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/requirement_files.dart';
import 'gherkin/tag_selection.dart';

List<Scenario> selectUiScenarios(String fileName) {
  return <Scenario>[
    ...selectTaggedScenarios(loadRequirementFeature(fileName), uiTag),
    for (final MovedRule moved in movedRules)
      if (moved.runnerFile == fileName)
        ...selectTaggedScenarios(_loadMovedRule(moved), uiTag),
  ];
}

Feature _loadMovedRule(MovedRule moved) {
  final Feature feature = loadRequirementFeature(moved.file);
  return Feature(
    name: feature.name,
    rules: <Rule>[
      for (final Rule rule in feature.rules)
        if (rule.name == moved.rule) rule,
    ],
  );
}
