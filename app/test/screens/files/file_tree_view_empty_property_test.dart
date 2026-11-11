import 'dart:math';

import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/models/repository_files.dart';
import 'package:agent_orchestration/screens/files/empty_folder_note.dart';
import 'package:agent_orchestration/screens/files/file_tree_controller.dart';

import '../../support/random_inputs.dart';
import 'file_property_inputs.dart';
import 'file_tree_view_inputs.dart';

List<String> _listOpenEmptyFolders(FolderTree tree, Set<String> openFolders) {
  final List<String> emptyFolders = <String>[];
  for (final String folder in listVisibleFolderPaths(tree, openFolders)) {
    final bool isOpen = openFolders.contains(folder);
    if (isOpen && tree[folder]!.isEmpty) {
      emptyFolders.add(folder);
    }
  }
  return emptyFolders;
}

List<String> _readShownEmptyNoteFolders(WidgetTester tester) {
  final List<String> folders = <String>[];
  for (final Element element in find.byType(EmptyFolderNote).evaluate()) {
    final EmptyFolderNote note = element.widget as EmptyFolderNote;
    folders.add(note.folder);
  }
  return folders;
}

void main() {
  testWidgets(
    'test_collect_lines_property_empty_branch_says_it_has_no_files',
    (WidgetTester tester) async {
      final Random random = seededRandom(100701);

      for (int i = 0; i < widgetPropertyIterations; i += 1) {
        final FolderTree tree = random.nextBool()
            ? <String, List<RepositoryEntry>>{
                treeRootFolder: const <RepositoryEntry>[],
              }
            : randomFolderTree(random);
        final FileTreeController controller = await pumpRevealedFileTree(
          tester,
          random,
          repository: ScriptedFolderRepository(folders: tree),
          currentPath: null,
          onOpenFile: ignoreOpenedFile,
        );

        final bool isBranchEmpty = tree[treeRootFolder]!.isEmpty;
        expect(
          find.text(emptyBranchText),
          isBranchEmpty ? findsOneWidget : findsNothing,
        );
        expect(find.text(emptyFolderText), findsNothing);
        controller.dispose();
      }
    },
  );

  testWidgets('test_collect_lines_property_each_open_empty_folder_says_so', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(100702);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final FolderTree tree = randomFolderTree(random);
      final FileTreeController controller = await pumpRevealedFileTree(
        tester,
        random,
        repository: ScriptedFolderRepository(folders: tree),
        currentPath: null,
        onOpenFile: ignoreOpenedFile,
      );

      final Set<String> openFolders = await openRandomFolders(tester, random);

      final List<String> expectedFolders = _listOpenEmptyFolders(
        tree,
        openFolders,
      );
      if (tree[treeRootFolder]!.isEmpty) {
        expectedFolders.insert(0, treeRootFolder);
      }
      expect(_readShownEmptyNoteFolders(tester), expectedFolders);
      controller.dispose();
    }
  });

  testWidgets('test_collect_lines_property_empty_note_sits_under_its_folder', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(100703);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final FolderTree tree = randomFolderTree(random);
      final FileTreeController controller = await pumpRevealedFileTree(
        tester,
        random,
        repository: ScriptedFolderRepository(folders: tree),
        currentPath: null,
        onOpenFile: ignoreOpenedFile,
      );
      final Set<String> openFolders = await openRandomFolders(tester, random);

      final List<ShownTreeRow> rows = readShownTreeRows(tester);
      for (final String folder in _listOpenEmptyFolders(tree, openFolders)) {
        final Finder note = find.byWidgetPredicate(
          (Widget widget) =>
              widget is EmptyFolderNote && widget.folder == folder,
        );
        final Rect noteRect = tester.getRect(note);
        final Rect folderRect = tester.getRect(
          find.byKey(ValueKey<String>(folder)),
        );
        final int folderIndex = rows.indexWhere(
          (ShownTreeRow row) => row.path == folder,
        );
        final EmptyFolderNote shownNote = tester.widget<EmptyFolderNote>(note);

        expect(noteRect.top, greaterThanOrEqualTo(folderRect.bottom));
        expect(shownNote.depth, rows[folderIndex].depth + 1);
        if (folderIndex + 1 < rows.length) {
          final Rect nextRect = tester.getRect(
            find.byKey(ValueKey<String>(rows[folderIndex + 1].path)),
          );
          expect(noteRect.bottom, lessThanOrEqualTo(nextRect.top));
        }
      }
      controller.dispose();
    }
  });
}
