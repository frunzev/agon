import 'dart:io';
import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';
import 'feature_parsing.dart';
import 'feature_rendering.dart';
import 'random_features.dart';
import 'requirement_files.dart';

const String _requirementsFromApp = '../../requirements';
const String _featureSuffix = '.feature';

String _readFeatureText(String fileName) {
  return File('$_requirementsFromApp/$fileName').readAsStringSync();
}

void main() {
  test('test_read_requirement_file_names_property_lists_sorted_feature_'
      'files', () {
    final List<String> fileNames = readRequirementFileNames();

    expect(fileNames, isNotEmpty);
    expect(fileNames, orderedEquals(<String>[...fileNames]..sort()));
    for (final String fileName in fileNames) {
      expect(fileName, endsWith(_featureSuffix));
      expect(fileName.contains('/'), isFalse);
    }
  });

  test('test_load_requirement_feature_property_agrees_with_parsing_the_'
      'file', () {
    for (final String fileName in readRequirementFileNames()) {
      final String text = _readFeatureText(fileName);

      final Object loaded = describeWithoutLines(
        loadRequirementFeature(fileName),
      );

      final Object expected = describeWithoutLines(
        parseFeature(text, fileLabel: 'requirements/$fileName'),
      );
      expect(loaded, expected);
    }
  });

  test('test_requirements_folder_property_points_at_the_repository_'
      'requirements', () {
    for (final String fileName in readRequirementFileNames()) {
      expect(_readFeatureText(fileName), startsWith('Feature:'));
    }
  });

  test('test_load_requirement_feature_property_a_missing_file_is_'
      'unreadable', () {
    final Random random = seededRandom(801);
    for (int i = 0; i < propertyIterations; i += 1) {
      final String fileName = '${randomWord(random)}-missing$_featureSuffix';

      expect(
        () => loadRequirementFeature(fileName),
        throwsA(isA<FileSystemException>()),
      );
    }
  });
}
