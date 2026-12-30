import 'dart:io';
import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';
import 'feature_parsing.dart';
import 'feature_rendering.dart';
import 'random_features.dart';
import 'requirement_files.dart';

const String _repositoryFromApp = '../../..';
const int _mostFeatures = 4;
const String _featureSuffix = '.feature';

String _readText(String path) {
  return File('$_repositoryFromApp/$path').readAsStringSync();
}

void _writeEmptyFile(Directory repository, String path) {
  File('${repository.path}/$path').createSync(recursive: true);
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
    for (final String path in findRequirementFiles(_repositoryFromApp)) {
      final Object loaded = describeWithoutLines(
        loadRequirementFeature(readFileName(path)),
      );

      final Object expected = describeWithoutLines(
        parseFeature(_readText(path), fileLabel: path),
      );
      expect(loaded, expected);
    }
  });

  test('test_requirements_folder_property_points_at_the_repository_'
      'requirements', () {
    for (final String path in findRequirementFiles(_repositoryFromApp)) {
      expect(_readText(path), startsWith('Feature:'));
    }
  });

  test('test_find_requirement_files_property_finds_them_wherever_they_'
      'lie', () {
    final Random random = seededRandom(802);
    for (int i = 0; i < propertyIterations; i += 1) {
      final Directory repository = Directory.systemTemp.createTempSync(
        'requirement_files_',
      );
      addTearDown(() => repository.deleteSync(recursive: true));
      final Set<String> expected = <String>{
        for (int file = random.nextInt(_mostFeatures); file > 0; file -= 1)
          'requirements/${randomWord(random)}$_featureSuffix',
      };
      for (int file = random.nextInt(_mostFeatures); file > 0; file -= 1) {
        final String feature = randomWord(random);
        final String folder =
            'src/modules/${randomWord(random)}/features/$feature';
        expected.add('$folder/$feature$_featureSuffix');
        _writeEmptyFile(repository, '$folder/${feature}_old$_featureSuffix');
      }
      for (final String path in expected) {
        _writeEmptyFile(repository, path);
      }
      _writeEmptyFile(repository, 'requirements/notes.txt');
      _writeEmptyFile(repository, 'src/modules/without_features/api.rs');

      expect(findRequirementFiles(repository.path), unorderedEquals(expected));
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
