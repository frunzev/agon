import 'dart:io';

import 'feature_model.dart';
import 'feature_parsing.dart';

const String _requirementsFromApp = '../../requirements';
const String _requirementsLabel = 'requirements';
const String _featureSuffix = '.feature';

List<String> readRequirementFileNames() {
  final List<String> fileNames = <String>[];
  for (final FileSystemEntity entity in Directory(
    _requirementsFromApp,
  ).listSync()) {
    final String fileName = entity.uri.pathSegments.last;
    if (fileName.endsWith(_featureSuffix)) {
      fileNames.add(fileName);
    }
  }
  return fileNames..sort();
}

Feature loadRequirementFeature(String fileName) {
  final String text = File('$_requirementsFromApp/$fileName')
      .readAsStringSync();
  return parseFeature(text, fileLabel: '$_requirementsLabel/$fileName');
}
