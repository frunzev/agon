import 'package:flutter_test/flutter_test.dart';

import 'bound_features.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/requirement_files.dart';
import 'gherkin/tag_selection.dart';

List<String> _listUnboundScenarios(String fileName) {
  final List<String> unboundScenarios = <String>[];
  if (boundFeatureTags.contains((fileName, uiTag))) {
    return unboundScenarios;
  }
  final Feature feature = loadRequirementFeature(fileName);
  for (final Scenario scenario in selectTaggedScenarios(feature, uiTag)) {
    unboundScenarios.add('$fileName: ${scenario.name}');
  }
  return unboundScenarios;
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
      if (!notYetBoundFeatures.contains(fileName)) {
        unboundScenarios.addAll(_listUnboundScenarios(fileName));
      }
    }

    expect(unboundScenarios, isEmpty, reason: 'no binding runs these');
  });

  test('every scenario listed as not yet built exists', () {
    for (final (String fileName, String name) in notYetBuiltScenarios) {
      final Iterable<String> uiScenarios = selectTaggedScenarios(
        loadRequirementFeature(fileName),
        uiTag,
      ).map((Scenario scenario) => scenario.name);

      expect(boundFeatureTags, contains((fileName, uiTag)));
      expect(uiScenarios, contains(name), reason: fileName);
    }
  });

  test('no bound feature is listed as not yet bound', () {
    for (final (String fileName, String tag) in boundFeatureTags) {
      expect(
        notYetBoundFeatures.contains(fileName),
        isFalse,
        reason: '$fileName runs $tag yet is listed as not yet bound',
      );
    }
  });
}
