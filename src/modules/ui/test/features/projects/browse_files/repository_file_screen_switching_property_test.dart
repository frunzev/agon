import 'dart:math';

import 'package:agent_orchestration/features/projects/browse_files/file_content_view.dart';
import 'package:agent_orchestration/features/projects/browse_files/file_tree_view.dart';
import 'package:agent_orchestration/features/projects/browse_files/files_page_parts.dart';
import 'package:agent_orchestration/shared/data/models/repository_files.dart';
import 'package:agent_orchestration/shared/theme/layout_size.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/fakes.dart';
import '../../../support/random_inputs.dart';
import 'file_property_inputs.dart';
import 'file_tree_view_inputs.dart';
import 'files_screen_pumps.dart';
import 'files_screen_repositories.dart';
import 'repository_file_screen_steps.dart';
import 'support/followed_file_pages.dart';

const int _quickSwitchCount = 3;
const double _lowHeight = 200;
const Size _lowScreenSize = Size(LayoutSize.largeMinimumWidth, _lowHeight);

List<(String, FolderState)> _readTreeLines(WidgetTester tester) {
  return <(String, FolderState)>[
    for (final ShownTreeRow row in readShownTreeRows(tester))
      (row.path, row.folderState),
  ];
}

ScrollPosition _findPagePosition(WidgetTester tester) {
  final ScrollableState page = tester.state(find.byType(Scrollable).first);
  return page.position;
}

void main() {
  testWidgets('test_repository_file_screen_did_update_widget_property_'
      'tree_stays', (WidgetTester tester) async {
    final Random random = seededRandom(743001);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final FollowedFilePage page = await openFollowedFilePage(
        tester,
        random,
        size: randomLargeScreenSize(random),
      );
      await openRandomFolders(tester, random);
      await settleFilesScreen(tester);
      final List<(String, FolderState)> linesBefore = _readTreeLines(tester);
      page.files.heldOperations.addAll(FileOperation.values);
      final String path = await openOtherRandomFile(tester, random, page);

      final FileTreeView tree = tester.widget(find.byType(FileTreeView));
      expect(tree.currentPath, path);
      expect(_readTreeLines(tester), linesBefore);

      page.files.releaseHeldAnswers();
      await settleFilesScreen(tester);
      expect(_readTreeLines(tester), linesBefore);
    }
  });

  testWidgets('test_repository_file_screen_did_update_widget_property_'
      'gone_files_leave', (WidgetTester tester) async {
    final Random random = seededRandom(743002);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final FollowedFilePage page = await openFollowedFilePage(
        tester,
        random,
        size: randomLargeScreenSize(random),
      );
      await openRandomFolders(tester, random);
      final List<FakeRepositoryFile> keptFiles = <FakeRepositoryFile>[
        for (final FakeRepositoryFile file in page.scenario.files)
          if (random.nextBool()) file,
      ];
      page.files.answers = FakeFileRepository(
        sources: const <String, RepositoryFileSource>{},
        files: keptFiles,
      );
      openFileFromTree(tester, page.navigation, randomFilePath(random));
      await settleFilesScreen(tester);

      for (final String shownPath in readShownTreePaths(tester)) {
        final bool isKept = keptFiles.any(
          (FakeRepositoryFile file) =>
              file.path == shownPath || file.path.startsWith('$shownPath/'),
        );
        expect(isKept, isTrue, reason: shownPath);
      }
      final Finder treeProblem = find.descendant(
        of: find.byType(FileTreeView),
        matching: find.byType(FilesProblem),
      );
      expect(treeProblem, findsNothing);
    }
  });

  testWidgets('test_repository_file_screen_read_file_property_last_one_wins', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(743003);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final FollowedFilePage page = await openFollowedFilePage(
        tester,
        random,
        size: randomLargeScreenSize(random),
      );
      page.files.heldOperations.add(FileOperation.read);
      for (int step = 0; step < _quickSwitchCount; step += 1) {
        await openOtherRandomFile(tester, random, page);
      }
      final String lastPath = await openOtherRandomFile(tester, random, page);
      page.files.heldAnswers.shuffle(random);
      page.files.releaseHeldAnswers();
      await settleFilesScreen(tester);

      final FakeRepositoryFile? lastFile = predictReadFile(
        page.scenario,
        lastPath,
      );
      final Iterable<FileContentView> shownFiles = tester.widgetList(
        find.byType(FileContentView),
      );
      expect(
        <String>[
          for (final FileContentView shown in shownFiles) shown.file.path,
        ],
        <String>[if (lastFile != null) lastFile.path],
      );
    }
  });

  testWidgets('test_repository_file_screen_build_property_new_file_starts_'
      'at_the_top', (WidgetTester tester) async {
    final Random random = seededRandom(743004);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final FollowedFilePage page = await openFollowedFilePage(
        tester,
        random,
        size: _lowScreenSize,
      );
      final ScrollPosition position = _findPagePosition(tester);
      expect(position.maxScrollExtent, isPositive);
      position.jumpTo(position.maxScrollExtent);
      await tester.pump();
      openFileFromTree(tester, page.navigation, randomFilePath(random));
      await settleFilesScreen(tester);

      expect(_findPagePosition(tester).pixels, 0);
    }
  });
}
