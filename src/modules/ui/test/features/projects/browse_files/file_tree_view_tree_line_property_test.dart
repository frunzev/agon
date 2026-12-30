import 'dart:math';

import 'package:agent_orchestration/features/projects/browse_files/repository_file_paths.dart';
import 'package:agent_orchestration/shared/data/models/repository_files.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import 'file_tree_view_inputs.dart';
import 'parent_folder_paths.dart';
import 'support/browsed_file_trees.dart';

const String _pathSeparator = '/';

void main() {
  testWidgets('test_tree_line_property_rows_keep_the_entry_name_and_size', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(100497);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final BrowsedTreeLines tree = await pumpRandomlyBrowsedTreeLines(
        tester,
        random,
      );

      expect(tree.shownRows, hasLength(tree.modelLines.length));
      for (int index = 0; index < tree.modelLines.length; index += 1) {
        final RepositoryEntry entry = tree.modelLines[index].entry;
        expect(tree.shownRows[index].name, entry.name);
        expect(tree.shownRows[index].size, entry.size);
      }
      tree.controller.dispose();
    }
  });

  testWidgets('test_tree_line_property_row_paths_join_folder_and_name', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(100498);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final BrowsedFileTree browsed = await pumpRandomlyBrowsedFileTree(
        tester,
        random,
      );

      for (final ShownTreeRow row in readShownTreeRows(tester)) {
        final String parent = parentFolderOf(row.path);
        expect(fileNameOf(row.path), row.name);
        expect(joinRepositoryPath(parent, row.name), row.path);
        final bool isRoot = parent == treeRootFolder;
        expect(isRoot || browsed.openFolders.contains(parent), isTrue);
      }
      browsed.controller.dispose();
    }
  });

  testWidgets('test_tree_line_property_depth_counts_the_folders_above', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(100499);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final BrowsedFileTree browsed = await pumpRandomlyBrowsedFileTree(
        tester,
        random,
      );

      for (final ShownTreeRow row in readShownTreeRows(tester)) {
        final int foldersAbove = row.path.split(_pathSeparator).length - 1;
        expect(row.depth, foldersAbove, reason: row.path);
      }
      browsed.controller.dispose();
    }
  });
}
