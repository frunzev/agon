import 'dart:io';
import 'dart:math';

import 'package:agent_orchestration/shared/data/models/project.dart';
import 'package:agent_orchestration/shared/data/node_backed.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import 'support/recording_folder_nodes.dart';

const List<String> _folderNames = <String>['billing', 'app', 'site-2'];

void main() {
  test('test_create_local_folder_property_asks_the_node_once', () async {
    final Random random = seededRandom(9211);

    for (int i = 0; i < propertyIterations; i += 1) {
      final String parent =
          '${Directory.systemTemp.path}/${randomWordPhrase(random)}';
      final String name = pickOne(random, _folderNames);
      final String address = 'local:3f2a9c:$parent/$name';
      final RecordingFolderNode folderNode = RecordingFolderNode(
        address: address,
        defaultBranch: 'main',
        hasStartedGit: true,
      );
      final NodeBackedDeviceRepository repository = folderNode
          .buildDeviceRepository();

      final CheckedFolder created = await repository.createLocalFolder(
        parent: parent,
        name: name,
      );

      expect(folderNode.sentCommands, <Object?>[
        <String, Object?>{
          'command': 'create_local_folder',
          'parent': parent,
          'name': name,
        },
      ]);
      expect(created.repository.address, address);
      expect(created.repository.defaultBranch, 'main');
      expect(created.hasStartedGit, isTrue);
    }
  });
}
