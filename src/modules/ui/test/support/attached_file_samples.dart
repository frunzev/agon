import 'dart:math';

import 'package:agent_orchestration/shared/data/models/attached_file.dart';
import 'package:file_selector_platform_interface/file_selector_platform_interface.dart';

import 'random_inputs.dart';

const String _idOpening = '00000000-0000-4000-8000-';
const int _idEndingLength = 12;
const int _hexadecimal = 16;
const int _mostFiles = 4;

String buildAttachedFileId(int number) {
  final String ending = number.toRadixString(_hexadecimal);
  return '$_idOpening${ending.padLeft(_idEndingLength, '0')}';
}

List<AttachedFile> randomAttachedFiles(Random random) {
  final int count = random.nextInt(_mostFiles);
  return <AttachedFile>[
    for (int i = 0; i < count; i += 1)
      AttachedFile(
        id: buildAttachedFileId(random.nextInt(1 << 30)),
        name: '${pickOne(random, _names)} ($i).png',
      ),
  ];
}

const List<String> _names = <String>[
  'login',
  'screen shot',
  'a (agon-file:b)',
];

final class ScriptedFileSelector extends FileSelectorPlatform {
  ScriptedFileSelector(this.chosenPaths);

  final List<String> chosenPaths;

  @override
  Future<List<XFile>> openFiles({
    List<XTypeGroup>? acceptedTypeGroups,
    String? initialDirectory,
    String? confirmButtonText,
  }) async {
    return <XFile>[for (final String path in chosenPaths) XFile(path)];
  }
}
