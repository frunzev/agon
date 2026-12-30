import 'dart:math';

import 'package:agent_orchestration/shared/data/rules/local_folder_address.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import 'support/random_local_folders.dart';

const int _largestSeparatorCount = 4;
final RegExp _folderSeparator = RegExp(r'[\\/]');

void main() {
  test('test_describe_folder_name_property_has_no_separator', () {
    final Random random = seededRandom(87201);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<String> parts = randomFolderParts(random);
      final String path =
          '${randomFolderRoot(random)}${joinFolderParts(random, parts)}';

      final String folderName = describeFolderName(path);

      expect(folderName, parts.last);
      expect(folderName.contains(_folderSeparator), isFalse);
    }
  });

  test('test_describe_folder_name_property_a_bare_root_names_itself', () {
    final Random random = seededRandom(87203);

    for (int i = 0; i < propertyIterations; i += 1) {
      final int separatorCount = random.nextInt(_largestSeparatorCount + 1);
      final String bareRoot = <String>[
        for (int j = 0; j < separatorCount; j += 1)
          pickOne(random, <String>['/', r'\']),
      ].join();

      expect(describeFolderName(bareRoot), bareRoot);
    }
  });

  test('test_describe_folder_name_property_ignores_trailing_separators', () {
    final Random random = seededRandom(87202);

    for (int i = 0; i < propertyIterations; i += 1) {
      final String path = randomNormalFolderPath(random);
      final String separators = pickOne(random, <String>['/', r'\', r'//\']);

      final String folderName = describeFolderName('$path$separators');

      expect(folderName, describeFolderName(path));
    }
  });
}
