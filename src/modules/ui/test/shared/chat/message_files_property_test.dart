import 'dart:math';

import 'package:agent_orchestration/shared/chat/message_files.dart';
import 'package:agent_orchestration/shared/data/models/attached_file.dart';
import 'package:agent_orchestration/shared/data/repository/people_facing_refusal.dart';
import 'package:file_selector_platform_interface/file_selector_platform_interface.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/attached_file_samples.dart';
import '../../support/random_inputs.dart';

const int _mostPaths = 5;
const String _refusedName = 'refused';
const List<String> _pathOpenings = <String>['file', _refusedName];

Future<AttachedFile> _attach(String path) async {
  if (path.startsWith(_refusedName)) {
    throw PeopleFacingRefusal('$path cannot be sent');
  }
  return AttachedFile(id: path, name: path);
}

List<String> _choosePaths(Random random) {
  final List<String> paths = <String>[
    for (int i = 0; i < random.nextInt(_mostPaths); i += 1)
      '${pickOne(random, _pathOpenings)}-$i',
  ];
  FileSelectorPlatform.instance = ScriptedFileSelector(paths);
  return paths;
}

void main() {
  test('test_choose_files_property_keeps_the_accepted_ones', () async {
    final Random random = seededRandom(91021);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<String> paths = _choosePaths(random);
      final MessageFiles files = MessageFiles(attachFile: _attach);

      await files.chooseFiles();

      expect(files.files.map((AttachedFile file) => file.id), <String>[
        for (final String path in paths)
          if (!path.startsWith(_refusedName)) path,
      ]);
      expect(
        files.problem != null,
        paths.any((String path) => path.startsWith(_refusedName)),
      );
      expect(files.isAdding, isFalse);
    }
  });

  test('test_forget_property_drops_only_the_named_files', () async {
    final Random random = seededRandom(91022);

    for (int i = 0; i < propertyIterations; i += 1) {
      _choosePaths(random);
      final MessageFiles files = MessageFiles(attachFile: _attach);
      await files.chooseFiles();
      final List<AttachedFile> before = files.files;
      final List<AttachedFile> dropped = <AttachedFile>[
        for (final AttachedFile file in before)
          if (random.nextBool()) file,
      ];

      files.forget(dropped);

      expect(files.files, <AttachedFile>[
        for (final AttachedFile file in before)
          if (!dropped.contains(file)) file,
      ]);
      expect(files.problem, isNull);
    }
  });

  test('test_dispose_property_a_late_file_is_harmless', () async {
    final MessageFiles files = MessageFiles(attachFile: _attach);
    FileSelectorPlatform.instance = ScriptedFileSelector(<String>['late']);

    final Future<void> choosing = files.chooseFiles();
    files.dispose();

    await expectLater(choosing, completes);
  });
}
