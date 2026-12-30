import 'dart:math';

import 'package:agent_orchestration/shared/data/models/project.dart';
import 'package:agent_orchestration/shared/data/node_backed.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../../support/sample_folder_paths.dart';
import '../../bridge/support/scripted_node_transport.dart';
import 'support/recording_folder_nodes.dart';
import 'support/simulated_node_replies.dart';

const List<String> _branches = <String>['main', 'master', 'dev-2'];
const List<String> _problems = <String>[
  'the folder /x is not a git repository',
  'the folder /y does not exist or this app cannot open it',
];

void main() {
  test('test_check_local_folder_property_asks_the_node_once', () async {
    final Random random = seededRandom(9201);

    for (int i = 0; i < propertyIterations; i += 1) {
      final String path = buildTemporaryFolderPath(randomWordPhrase(random));
      final String address = 'local:3f2a9c:$path';
      final String branch = pickOne(random, _branches);
      final bool hasStartedGit = random.nextBool();
      final RecordingFolderNode folderNode = RecordingFolderNode(
        address: address,
        defaultBranch: branch,
        hasStartedGit: hasStartedGit,
      );
      final NodeBackedDeviceRepository repository = folderNode
          .buildDeviceRepository();

      final CheckedFolder checked = await repository.checkLocalFolder(path);

      expect(folderNode.sentCommands, <Object?>[
        <String, Object?>{'command': 'check_local_folder', 'path': path},
      ]);
      expect(checked.repository.address, address);
      expect(checked.repository.defaultBranch, branch);
      expect(checked.hasStartedGit, hasStartedGit);
    }
  });

  test(
    'test_check_local_folder_property_passes_on_the_node_problem',
    () async {
      for (final String problem in _problems) {
        final NodeBackedDeviceRepository repository =
            NodeBackedDeviceRepository(
              channel: buildSimulatedChannel(
                (String inputJson) => encodeErrorReply(problem),
              ),
            );

        await expectLater(
          repository.checkLocalFolder('/x'),
          throwsA(
            isA<StateError>().having(
              (StateError error) => error.message,
              'message',
              problem,
            ),
          ),
        );
      }
    },
  );
}
