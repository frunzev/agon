import 'dart:math';

import 'package:agent_orchestration/features/projects/browse_files/empty_folder_note.dart';
import 'package:agent_orchestration/features/projects/browse_files/file_tree_controller.dart';
import 'package:agent_orchestration/shared/data/models/repository_files.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import 'file_property_inputs.dart';
import 'file_tree_view_inputs.dart';
import 'support/browsed_file_trees.dart';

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
    final ValueKey<String> noteKey = element.widget.key! as ValueKey<String>;
    final int folderLength =
        noteKey.value.length - emptyFolderNoteKeySuffix.length;
    folders.add(noteKey.value.substring(0, folderLength));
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
        final FileTreeController controller = await pumpFileTreeOfFolders(
          tester,
          random,
          tree: tree,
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
      final BrowsedFileTree browsed = await pumpRandomlyBrowsedFileTree(
        tester,
        random,
      );

      final List<String> expectedFolders = _listOpenEmptyFolders(
        browsed.tree,
        browsed.openFolders,
      );
      if (browsed.tree[treeRootFolder]!.isEmpty) {
        expectedFolders.insert(0, treeRootFolder);
      }
      expect(_readShownEmptyNoteFolders(tester), expectedFolders);
      browsed.controller.dispose();
    }
  });

  testWidgets('test_collect_lines_property_empty_note_sits_under_its_folder', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(100703);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final BrowsedFileTree browsed = await pumpRandomlyBrowsedFileTree(
        tester,
        random,
      );

      final List<ShownTreeRow> rows = readShownTreeRows(tester);
      final List<String> emptyFolders = _listOpenEmptyFolders(
        browsed.tree,
        browsed.openFolders,
      );
      for (final String folder in emptyFolders) {
        final Finder note = find.byKey(
          ValueKey<String>('$folder$emptyFolderNoteKeySuffix'),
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
      browsed.controller.dispose();
    }
  });
}
