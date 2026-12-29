import 'package:flutter_test/flutter_test.dart';

import 'bound_features.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/requirement_files.dart';

bool _isRunByABinding(String fileName, Rule rule) {
  return boundFeatureTags.contains((fileName, uiTag)) ||
      movedRules.any(
        (MovedRule moved) =>
            moved.file == fileName &&
            moved.rule == rule.name &&
            boundFeatureTags.contains((moved.runnerFile, uiTag)),
      );
}

List<String> _listUnboundScenarios(String fileName) {
  return <String>[
    for (final Rule rule in loadRequirementFeature(fileName).rules)
      if (!_isRunByABinding(fileName, rule))
        for (final Scenario scenario in rule.scenarios)
          if (scenario.tags.contains(uiTag)) '$fileName: ${scenario.name}',
  ];
}

void main() {
  test('every requirement feature file parses', () {
    final List<String> fileNames = readRequirementFileNames();

    expect(fileNames, isNotEmpty);
    for (final String fileName in fileNames) {
      expect(() => loadRequirementFeature(fileName), returnsNormally);
    }
  });

  test('every @ui scenario is run by a binding', () {
    final List<String> unboundScenarios = <String>[];
    for (final String fileName in readRequirementFileNames()) {
      unboundScenarios.addAll(_listUnboundScenarios(fileName));
    }

    expect(unboundScenarios, isEmpty, reason: 'no binding runs these');
  });
}
