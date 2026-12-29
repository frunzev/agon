import 'bound_features.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/requirement_files.dart';
import 'gherkin/tag_selection.dart';

List<Scenario> selectUiScenarios(String fileName) {
  return <Scenario>[
    ...selectTaggedScenarios(loadRequirementFeature(fileName), uiTag),
    for (final (String runnerFile, String file, String ruleName) in boundRules)
      if (runnerFile == fileName)
        for (final Rule rule in loadRequirementFeature(file).rules)
          if (rule.name == ruleName)
            for (final Scenario scenario in rule.scenarios)
              if (scenario.tags.contains(uiTag)) scenario,
  ];
}
