import 'bound_features.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/requirement_files.dart';

List<Scenario> _selectUi(Rule rule) {
  return <Scenario>[
    for (final Scenario scenario in rule.scenarios)
      if (scenario.tags.contains(uiTag)) scenario,
  ];
}

List<Scenario> selectUiScenarios(String fileName) {
  return <Scenario>[
    for (final Rule rule in loadRequirementFeature(fileName).rules)
      if (!isRunElsewhere(fileName, rule.name)) ..._selectUi(rule),
    for (final (String runnerFile, String file, String ruleName) in boundRules)
      if (runnerFile == fileName)
        for (final Rule rule in loadRequirementFeature(file).rules)
          if (rule.name == ruleName) ..._selectUi(rule),
  ];
}
