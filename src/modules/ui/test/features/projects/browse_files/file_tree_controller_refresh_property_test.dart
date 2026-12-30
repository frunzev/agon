import 'dart:math';

import 'package:agent_orchestration/features/projects/browse_files/file_tree_controller.dart';
import 'package:agent_orchestration/features/projects/browse_files/repository_file_paths.dart';
import 'package:agent_orchestration/shared/data/models/repository_files.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../shared/data/fakes/support/notification_counter.dart';
import '../../../support/random_inputs.dart';
import 'file_property_inputs.dart';
import 'file_tree_view_inputs.dart';
import 'support/changed_folder_trees.dart';
import 'support/scripted_folder_tree_rigs.dart';

const int _togglesPerTree = 12;
const int _actionsPerRound = 25;

Future<void> _browseRandomly(Random random, FolderTreeRig rig) async {
  await rig.controller.revealFolders(const <String>[treeRootFolder]);
  for (int i = 0; i < _togglesPerTree; i += 1) {
    await rig.controller.toggleFolder(pickOne(random, rig.tree.keys.toList()));
  }
}

Set<String> _listOpenFolders(FolderTreeRig rig) {
  return <String>{
    for (final String folder in rig.tree.keys)
      if (rig.controller.isExpanded(folder)) folder,
  };
}

List<String> _listShownPaths(FileTreeController controller, String folder) {
  final List<String> paths = <String>[];
  for (final RepositoryEntry entry in controller.entriesOf(folder)!) {
    final String path = joinRepositoryPath(folder, entry.name);
    paths.add(path);
    final bool isOpenFolder =
        entry.kind == RepositoryEntryKind.folder &&
        controller.isExpanded(path);
    if (isOpenFolder) {
      paths.addAll(_listShownPaths(controller, path));
    }
  }
  return paths;
}

void _expectShowsTheDevice(FolderTreeRig rig, Set<String> openFolders) {
  expect(
    _listShownPaths(rig.controller, treeRootFolder),
    listVisiblePathsByModel(rig.tree, openFolders),
  );
}

void main() {
  test('test_refresh_open_folders_property_old_tree_stays_shown', () async {
    final Random random = seededRandom(99701);

    for (final FolderTreeRig rig in generateAnsweringTrees(random)) {
      await _browseRandomly(random, rig);
      final List<String> shownBefore = _listShownPaths(
        rig.controller,
        treeRootFolder,
      );
      final NotificationCounter counter = NotificationCounter();
      rig.controller.addListener(counter.record);
      rig.repository.isHoldingAnswers = true;
      changeFolderTreeRandomly(random, rig.tree);
      final Future<void> refresh = rig.controller.refreshOpenFolders();
      await pumpEventQueue();

      expect(_listShownPaths(rig.controller, treeRootFolder), shownBefore);
      expect(counter.count, 0);
      await releaseEveryAnswer(random, rig.repository);
      await refresh;
      rig.controller.dispose();
    }
  });

  test('test_refresh_open_folders_property_open_folders_stay_open', () async {
    final Random random = seededRandom(99702);

    for (final FolderTreeRig rig in generateAnsweringTrees(random)) {
      await _browseRandomly(random, rig);
      final Set<String> openFolders = _listOpenFolders(rig);
      changeFolderTreeRandomly(random, rig.tree);
      rig.repository.askedFolders.clear();
      await rig.controller.refreshOpenFolders();

      _expectShowsTheDevice(rig, openFolders);
      expect(rig.tree.keys, containsAll(rig.repository.askedFolders));
      expect(rig.controller.problem, isNull);
      rig.controller.dispose();
    }
  });

  test('test_refresh_open_folders_property_closed_ones_ask_later', () async {
    final Random random = seededRandom(99703);

    for (final FolderTreeRig rig in generateAnsweringTrees(random)) {
      await _browseRandomly(random, rig);
      changeFolderTreeRandomly(random, rig.tree);
      await rig.controller.refreshOpenFolders();
      await _browseRandomly(random, rig);

      _expectShowsTheDevice(rig, _listOpenFolders(rig));
      rig.controller.dispose();
    }
  });

  test('test_refresh_open_folders_property_refusal_keeps_the_tree', () async {
    final Random random = seededRandom(99704);

    for (final FolderTreeRig rig in generateAnsweringTrees(random)) {
      await _browseRandomly(random, rig);
      final List<String> shownBefore = _listShownPaths(
        rig.controller,
        treeRootFolder,
      );
      rig.repository.askedFolders.clear();
      rig.repository.refusedFolders.addAll(rig.tree.keys);
      await rig.controller.refreshOpenFolders();

      expect(_listShownPaths(rig.controller, treeRootFolder), shownBefore);
      expect(rig.controller.problem, describeListingRefusal(treeRootFolder));
      expect(rig.repository.askedFolders, <String>[treeRootFolder]);
      rig.controller.dispose();
    }
  });

  test('test_refresh_open_folders_property_any_order_of_answers', () async {
    final Random random = seededRandom(99705);

    for (final FolderTreeRig rig in generateHoldingTrees(random)) {
      final List<Future<void>> actions = <Future<void>>[
        rig.controller.revealFolders(const <String>[treeRootFolder]),
      ];
      for (int i = 0; i < _actionsPerRound; i += 1) {
        switch (random.nextInt(4)) {
          case 0:
            actions.add(rig.controller.refreshOpenFolders());
          case 1:
            changeFolderTreeRandomly(random, rig.tree);
          default:
            final String folder = pickOne(random, rig.tree.keys.toList());
            actions.add(rig.controller.toggleFolder(folder));
        }
        if (random.nextBool() && rig.repository.heldAnswers.isNotEmpty) {
          rig.repository.releaseOneAnswer(random);
        }
        await pumpEventQueue();
      }
      actions.add(rig.controller.refreshOpenFolders());
      await releaseEveryAnswer(random, rig.repository);
      await Future.wait(actions);

      _expectShowsTheDevice(rig, _listOpenFolders(rig));
      rig.controller.dispose();
    }
  });

  test('test_open_folders_property_the_next_tree_opens_the_same', () async {
    final Random random = seededRandom(99707);

    for (final FolderTreeRig rig in generateAnsweringTrees(random)) {
      await _browseRandomly(random, rig);
      final List<String> openFolders = rig.controller.openFolders;
      changeFolderTreeRandomly(random, rig.tree);
      final FileTreeController nextTree = FileTreeController(
        fileRepository: rig.repository,
        location: sampleBranchLocation,
        openFolders: openFolders,
      );
      await nextTree.revealFolders(const <String>[treeRootFolder]);

      expect(
        _listShownPaths(nextTree, treeRootFolder),
        listVisiblePathsByModel(rig.tree, openFolders.toSet()),
      );
      expect(nextTree.problem, isNull);
      nextTree.dispose();
      rig.controller.dispose();
    }
  });

  test('test_refresh_open_folders_property_stops_after_dispose', () async {
    final Random random = seededRandom(99706);

    for (final FolderTreeRig rig in generateAnsweringTrees(random)) {
      await _browseRandomly(random, rig);
      rig.repository.isHoldingAnswers = true;
      final Future<void> refresh = rig.controller.refreshOpenFolders();
      final int askedBeforeClosing = rig.repository.askedFolders.length;
      rig.controller.dispose();
      await releaseEveryAnswer(random, rig.repository);
      await refresh;

      expect(rig.repository.askedFolders, hasLength(askedBeforeClosing));
    }
  });
}
