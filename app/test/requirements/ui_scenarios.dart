import 'bound_features.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/requirement_files.dart';
import 'gherkin/tag_selection.dart';

List<Scenario> selectUiScenarios(String fileName) {
  return selectTaggedScenarios(loadRequirementFeature(fileName), uiTag);
}
