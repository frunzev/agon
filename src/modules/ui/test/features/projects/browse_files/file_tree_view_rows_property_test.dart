import 'dart:math';

import 'package:agent_orchestration/features/projects/browse_files/file_tree_controller.dart';
import 'package:agent_orchestration/features/projects/browse_files/file_tree_view.dart';
import 'package:agent_orchestration/shared/data/models/repository_files.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_row_data.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../shared/bridge/support/hostile_texts.dart';
import '../../../support/random_inputs.dart';
import 'file_property_inputs.dart';
import 'file_tree_view_inputs.dart';
import 'support/browsed_file_trees.dart';

List<ShownTreeRow> _filterRows(
  WidgetTester tester, {
  required bool Function(ShownTreeRow row) keeps,
}) {
  return <ShownTreeRow>[
    for (final ShownTreeRow row in readShownTreeRows(tester))
      if (keeps(row)) row,
  ];
}

bool _isFolderRow(ShownTreeRow row) {
  return row.folderState != FolderState.notAFolder;
}

bool _isFileRow(ShownTreeRow row) => !_isFolderRow(row);

void main() {
  testWidgets('test_build_row_property_tapping_a_file_opens_exactly_its_'
      'path', (WidgetTester tester) async {
    final Random random = seededRandom(100491);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final FileOpeningTree opening = await pumpRandomFileOpeningTree(
        tester,
        random,
      );
      await openRandomFolders(tester, random);
      final List<ShownTreeRow> files = _filterRows(tester, keeps: _isFileRow);
      if (files.isEmpty) {
        opening.controller.dispose();
        continue;
      }
      final List<String> before = readShownTreePaths(tester);
      final String path = pickOne(random, files).path;

      await tapTreeRow(tester, path);

      expect(opening.openedFiles, <String>[path]);
      expect(readShownTreePaths(tester), before);
      opening.controller.dispose();
    }
  });

  testWidgets('test_build_row_property_only_the_current_path_is_'
      'emphasized', (WidgetTester tester) async {
    final Random random = seededRandom(100492);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final FolderTree tree = randomFolderTree(random);
      final List<VisibleTreeLine> rootLines = listVisibleLinesByModel(
        tree,
        <String>{},
      );
      final String? currentPath = switch (random.nextInt(3)) {
        0 => null,
        1 => randomHostileText(random),
        _ => rootLines.isEmpty ? null : pickOne(random, rootLines).path,
      };

      final FileTreeController controller = await pumpRevealedFileTree(
        tester,
        random,
        repository: ScriptedFolderRepository(folders: tree),
        currentPath: currentPath,
        onOpenFile: ignoreOpenedFile,
      );
      await openRandomFolders(tester, random);

      for (final ShownTreeRow row in readShownTreeRows(tester)) {
        final bool isCurrent = row.emphasis == RowEmphasis.current;
        expect(isCurrent, row.path == currentPath, reason: row.path);
      }
      controller.dispose();
    }
  });

  testWidgets('test_build_row_property_tapping_folders_never_opens_a_'
      'file', (WidgetTester tester) async {
    final Random random = seededRandom(100493);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final FileOpeningTree opening = await pumpRandomFileOpeningTree(
        tester,
        random,
      );

      final Set<String> openFolders = await openRandomFolders(tester, random);

      expect(opening.openedFiles, isEmpty);
      for (final String folder in openFolders) {
        expect(opening.controller.isExpanded(folder), isTrue);
      }
      opening.controller.dispose();
    }
  });

  testWidgets('test_describe_folder_state_property_matches_the_open_'
      'folders', (WidgetTester tester) async {
    final Random random = seededRandom(100494);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final BrowsedFileTree browsed = await pumpRandomlyBrowsedFileTree(
        tester,
        random,
      );

      for (final ShownTreeRow row in _filterRows(
        tester,
        keeps: _isFolderRow,
      )) {
        final FolderState expected = browsed.openFolders.contains(row.path)
            ? FolderState.expanded
            : FolderState.collapsed;
        expect(row.folderState, expected, reason: row.path);
      }
      browsed.controller.dispose();
    }
  });

  testWidgets('test_describe_folder_state_property_tapping_flips_only_that_'
      'folder', (WidgetTester tester) async {
    final Random random = seededRandom(100495);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final BrowsedFileTree browsed = await pumpRandomlyBrowsedFileTree(
        tester,
        random,
      );
      final List<ShownTreeRow> folders = _filterRows(
        tester,
        keeps: _isFolderRow,
      );
      if (folders.isEmpty) {
        browsed.controller.dispose();
        continue;
      }
      final Map<String, FolderState> before = <String, FolderState>{
        for (final ShownTreeRow row in readShownTreeRows(tester))
          row.path: row.folderState,
      };
      final String tapped = pickOne(random, folders).path;

      await tapTreeRow(tester, tapped);

      for (final ShownTreeRow row in readShownTreeRows(tester)) {
        final FolderState? earlier = before[row.path];
        if (earlier == null) {
          continue;
        }
        if (row.path == tapped) {
          expect(row.folderState, isNot(earlier));
        } else {
          expect(row.folderState, earlier, reason: row.path);
        }
      }
      browsed.controller.dispose();
    }
  });

  testWidgets('test_describe_folder_state_property_files_and_links_are_'
      'never_folders', (WidgetTester tester) async {
    final Random random = seededRandom(100496);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final BrowsedTreeLines tree = await pumpRandomlyBrowsedTreeLines(
        tester,
        random,
      );

      for (int index = 0; index < tree.modelLines.length; index += 1) {
        final RepositoryEntry entry = tree.modelLines[index].entry;
        final ShownTreeRow row = tree.shownRows[index];
        final bool isFolder = entry.kind == RepositoryEntryKind.folder;
        expect(_isFolderRow(row), isFolder, reason: row.path);
      }
      tree.controller.dispose();
    }
  });
}
