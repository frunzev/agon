import 'bound_features.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/requirement_files.dart';
import 'gherkin/tag_selection.dart';

List<Scenario> selectBuiltUiScenarios(String fileName) {
  final Feature feature = loadRequirementFeature(fileName);
  return <Scenario>[
    for (final Scenario scenario in selectTaggedScenarios(feature, uiTag))
      if (!notYetBuiltScenarios.contains((fileName, scenario.name))) scenario,
  ];
}
