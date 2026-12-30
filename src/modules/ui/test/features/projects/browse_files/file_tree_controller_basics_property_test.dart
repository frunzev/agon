import 'dart:math';

import 'package:agent_orchestration/features/projects/browse_files/file_tree_controller.dart';
import 'package:agent_orchestration/shared/data/repository/app_server_refusal.dart';
import 'package:agent_orchestration/shared/presentation/problem_text.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../shared/bridge/support/hostile_texts.dart';
import '../../../shared/data/fakes/support/notification_counter.dart';
import '../../../support/random_inputs.dart';
import 'file_property_inputs.dart';
import 'support/scripted_folder_tree_rigs.dart';

void main() {
  test('test_file_tree_controller_new_property_keeps_its_collaborators', () {
    final Random random = seededRandom(99501);

    for (int i = 0; i < propertyIterations; i += 1) {
      final ScriptedFolderRepository repository = ScriptedFolderRepository(
        folders: randomFolderTree(random),
      );
      final FileTreeController controller = openFileTreeController(repository);

      expect(controller.fileRepository, same(repository));
      expect(controller.location, same(sampleBranchLocation));
      controller.dispose();
    }
  });

  test('test_file_tree_controller_new_property_starts_with_nothing', () {
    final Random random = seededRandom(99502);

    for (final FolderTreeRig rig in generateAnsweringTrees(random)) {
      expect(rig.controller.problem, isNull);
      for (final String folder in <String>[
        ...rig.tree.keys,
        randomHostileText(random),
      ]) {
        expect(rig.controller.isExpanded(folder), isFalse);
        expect(rig.controller.entriesOf(folder), isNull);
      }
      rig.controller.dispose();
    }
  });

  test('test_file_tree_controller_new_property_asks_nothing_yet', () {
    final Random random = seededRandom(99503);

    for (int i = 0; i < propertyIterations; i += 1) {
      final ScriptedFolderRepository repository = ScriptedFolderRepository(
        folders: randomFolderTree(random),
      );
      openFileTreeController(repository).dispose();

      expect(repository.askedFolders, isEmpty);
    }
  });

  test('test_problem_property_is_the_people_facing_message', () async {
    final Random random = seededRandom(99505);

    for (int i = 0; i < propertyIterations; i += 1) {
      final ScriptedFolderRepository repository = ScriptedFolderRepository(
        folders: randomFolderTree(random),
      );
      final AppServerRefusal refusal = AppServerRefusal(
        status: 400 + random.nextInt(200),
        reason: 'refused ${randomHostileText(random)}',
      );
      repository.problemToThrow = refusal;
      final FileTreeController controller = openFileTreeController(repository);
      await controller.toggleFolder('');

      expect(controller.problem, describeProblemForPeople(refusal));
      expect(controller.problem, refusal.message);
      controller.dispose();
    }
  });

  test('test_problem_property_clears_after_a_successful_retry', () async {
    final Random random = seededRandom(99506);

    for (int i = 0; i < propertyIterations; i += 1) {
      final ScriptedFolderRepository repository = ScriptedFolderRepository(
        folders: randomFolderTree(random),
      );
      final FileTreeController controller = openFileTreeController(repository);
      repository.refusedFolders.add('');
      await controller.revealFolders(const <String>['']);
      expect(controller.problem, describeListingRefusal(''));
      repository.refusedFolders.clear();
      await controller.revealFolders(const <String>['']);

      expect(controller.problem, isNull);
      expect(controller.entriesOf(''), repository.folders['']);
      controller.dispose();
    }
  });

  test('test_toggle_folder_property_twice_restores_a_loaded_folder', () async {
    final Random random = seededRandom(99511);

    for (final FolderTreeRig rig in generateAnsweringTrees(random)) {
      final String folder = await openThenCloseRandomFolder(random, rig);
      await openThenCloseFolder(rig.controller, folder);

      expect(rig.controller.isExpanded(folder), isFalse);
      expect(rig.controller.entriesOf(folder), rig.tree[folder]);
      expect(rig.repository.askedFolders, <String>[folder]);
      rig.controller.dispose();
    }
  });

  test(
    'test_toggle_folder_property_failed_folder_reopens_on_one_tap',
    () async {
      final Random random = seededRandom(99512);

      for (final FolderTreeRig rig in generateAnsweringTrees(random)) {
        final String folder = pickOne(random, rig.tree.keys.toList());
        rig.repository.refusedFolders.add(folder);
        await rig.controller.toggleFolder(folder);
        expect(rig.controller.isExpanded(folder), isFalse);
        rig.repository.refusedFolders.clear();
        await rig.controller.toggleFolder(folder);

        expect(rig.controller.isExpanded(folder), isTrue);
        expect(rig.controller.entriesOf(folder), rig.tree[folder]);
        rig.controller.dispose();
      }
    },
  );

  test('test_expand_folder_property_marks_open_before_the_answer', () async {
    final Random random = seededRandom(99514);

    for (final FolderTreeRig rig in generateHoldingTrees(random)) {
      final NotificationCounter counter = NotificationCounter();
      rig.controller.addListener(counter.record);
      final String folder = pickOne(random, rig.tree.keys.toList());
      final Future<void> toggle = rig.controller.toggleFolder(folder);

      expect(rig.controller.isExpanded(folder), isTrue);
      expect(rig.controller.entriesOf(folder), isNull);
      expect(counter.count, 1);
      rig.repository.releaseOneAnswer(random);
      await toggle;
      expect(rig.controller.entriesOf(folder), rig.tree[folder]);
      rig.controller.dispose();
    }
  });

  test('test_expand_folder_property_loaded_folder_opens_unasked', () async {
    final Random random = seededRandom(99515);

    for (final FolderTreeRig rig in generateAnsweringTrees(random)) {
      final String folder = pickOne(random, rig.tree.keys.toList());
      await rig.controller.revealFolders(<String>[folder]);
      await rig.controller.toggleFolder(folder);
      final NotificationCounter counter = NotificationCounter();
      rig.controller.addListener(counter.record);
      await rig.controller.toggleFolder(folder);

      expect(rig.controller.isExpanded(folder), isTrue);
      expect(counter.count, 1);
      expect(rig.repository.askedFolders, <String>[folder]);
      rig.controller.dispose();
    }
  });

  test('test_expand_folder_property_parallel_opens_share_a_request', () async {
    final Random random = seededRandom(99516);

    for (final FolderTreeRig rig in generateHoldingTrees(random)) {
      final String folder = pickOne(random, rig.tree.keys.toList());
      final Future<void> first = rig.controller.toggleFolder(folder);
      final Future<void> second = rig.controller.revealFolders(<String>[
        folder,
      ]);
      await pumpEventQueue();
      rig.repository.releaseOneAnswer(random);
      await Future.wait(<Future<void>>[first, second]);

      expect(rig.repository.askedFolders, <String>[folder]);
      expect(rig.repository.heldAnswers, isEmpty);
      expect(rig.controller.entriesOf(folder), rig.tree[folder]);
      rig.controller.dispose();
    }
  });

  test('test_entries_of_property_unknown_folders_have_none', () async {
    final Random random = seededRandom(99517);

    for (final FolderTreeRig rig in generateAnsweringTrees(random)) {
      await rig.controller.revealFolders(rig.tree.keys.toList());
      final String unknown = 'gone/${randomHostileText(random)}';

      expect(rig.controller.entriesOf(unknown), isNull);
      expect(rig.controller.isExpanded(unknown), isFalse);
      rig.controller.dispose();
    }
  });

  test('test_is_expanded_property_closing_keeps_loaded_entries', () async {
    final Random random = seededRandom(99518);

    for (final FolderTreeRig rig in generateAnsweringTrees(random)) {
      final String folder = await openThenCloseRandomFolder(random, rig);

      expect(rig.controller.isExpanded(folder), isFalse);
      expect(rig.controller.entriesOf(folder), rig.tree[folder]);
      rig.controller.dispose();
    }
  });
}
