import 'dart:math';

import 'package:agent_orchestration/features/projects/browse_files/file_tree_controller.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../../support/random_inputs.dart';
import '../file_property_inputs.dart';

typedef FolderTreeRig = ({
  FolderTree tree,
  ScriptedFolderRepository repository,
  FileTreeController controller,
});

FileTreeController openFileTreeController(
  ScriptedFolderRepository repository,
) {
  return FileTreeController(
    fileRepository: repository,
    location: sampleBranchLocation,
  );
}

FolderTreeRig _openAnsweringTree(Random random) {
  final FolderTree tree = randomFolderTree(random);
  final ScriptedFolderRepository repository = ScriptedFolderRepository(
    folders: tree,
  );
  final FileTreeController controller = openFileTreeController(repository);
  return (tree: tree, repository: repository, controller: controller);
}

Iterable<FolderTreeRig> generateAnsweringTrees(Random random) sync* {
  for (int i = 0; i < propertyIterations; i += 1) {
    yield _openAnsweringTree(random);
  }
}

Iterable<FolderTreeRig> generateHoldingTrees(Random random) sync* {
  for (int i = 0; i < propertyIterations; i += 1) {
    final FolderTreeRig rig = _openAnsweringTree(random);
    rig.repository.isHoldingAnswers = true;
    yield rig;
  }
}

Future<void> releaseEveryAnswer(
  Random random,
  ScriptedFolderRepository repository,
) async {
  while (repository.heldAnswers.isNotEmpty) {
    repository.releaseOneAnswer(random);
    await pumpEventQueue();
  }
}

Future<void> openThenCloseFolder(
  FileTreeController controller,
  String folder,
) async {
  await controller.toggleFolder(folder);
  await controller.toggleFolder(folder);
}

Future<String> openThenCloseRandomFolder(
  Random random,
  FolderTreeRig rig,
) async {
  final String folder = pickOne(random, rig.tree.keys.toList());
  await openThenCloseFolder(rig.controller, folder);
  return folder;
}
