import 'dart:io';

import 'feature_model.dart';
import 'feature_parsing.dart';

const String _repositoryFromApp = '../../..';
const String _requirementsFolder = 'requirements';
const String _modulesFolder = 'src/modules';
const String _featuresFolder = 'features';
const String _featureSuffix = '.feature';

List<String> readRequirementFileNames() {
  return <String>[
    for (final String path in findRequirementFiles(_repositoryFromApp))
      readFileName(path),
  ]..sort();
}

Feature loadRequirementFeature(String fileName) {
  final String path = findRequirementFiles(_repositoryFromApp).firstWhere(
    (String found) => readFileName(found) == fileName,
    orElse: () => '$_requirementsFolder/$fileName',
  );
  final String text = File('$_repositoryFromApp/$path').readAsStringSync();
  return parseFeature(text, fileLabel: path);
}

List<String> findRequirementFiles(String repository) {
  final List<String> paths = <String>[
    for (final String name in _listNames('$repository/$_requirementsFolder'))
      if (name.endsWith(_featureSuffix)) '$_requirementsFolder/$name',
  ];
  for (final String module in _listNames('$repository/$_modulesFolder')) {
    final String features = '$_modulesFolder/$module/$_featuresFolder';
    if (!Directory('$repository/$features').existsSync()) {
      continue;
    }
    for (final String feature in _listNames('$repository/$features')) {
      final String path = '$features/$feature/$feature$_featureSuffix';
      if (File('$repository/$path').existsSync()) {
        paths.add(path);
      }
    }
  }
  return paths;
}

String readFileName(String path) => path.split('/').last;

List<String> _listNames(String folder) {
  return <String>[
    for (final FileSystemEntity entity in Directory(folder).listSync())
      entity.path.split(Platform.pathSeparator).last,
  ];
}
