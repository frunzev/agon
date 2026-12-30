import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import 'file_tree_view_inputs.dart';
import 'support/browsed_file_trees.dart';

void main() {
  testWidgets('test_collect_lines_property_rows_follow_open_folders_depth_'
      'first', (WidgetTester tester) async {
    final Random random = seededRandom(100487);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final BrowsedFileTree browsed = await pumpRandomlyBrowsedFileTree(
        tester,
        random,
      );

      expect(
        readShownTreePaths(tester),
        listVisiblePathsByModel(browsed.tree, browsed.openFolders),
      );
      browsed.controller.dispose();
    }
  });

  testWidgets('test_collect_lines_property_closing_and_reopening_restores_'
      'the_subtree', (WidgetTester tester) async {
    final Random random = seededRandom(100488);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final BrowsedFileTree browsed = await pumpRandomlyBrowsedFileTree(
        tester,
        random,
      );
      final Set<String> openFolders = browsed.openFolders;
      final List<String> shownOpen = <String>[
        for (final String path in readShownTreePaths(tester))
          if (openFolders.contains(path)) path,
      ];
      if (shownOpen.isEmpty) {
        browsed.controller.dispose();
        continue;
      }
      final String folder = pickOne(random, shownOpen);
      final List<String> before = readShownTreePaths(tester);

      await tapTreeRow(tester, folder);
      final List<String> closed = readShownTreePaths(tester);
      await tapTreeRow(tester, folder);

      expect(
        closed.where((String path) => path.startsWith('$folder/')),
        isEmpty,
      );
      expect(
        closed,
        listVisiblePathsByModel(
          browsed.tree,
          openFolders.difference({folder}),
        ),
      );
      expect(readShownTreePaths(tester), before);
      browsed.controller.dispose();
    }
  });

  testWidgets('test_collect_lines_property_refused_folder_shows_no_'
      'children', (WidgetTester tester) async {
    final Random random = seededRandom(100489);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final RefusedFolderTree? refused =
          await pumpTreeAfterTappingRefusedFolder(tester, random);
      if (refused == null) {
        continue;
      }

      expect(
        readShownTreePaths(tester),
        listVisiblePathsByModel(refused.tree, <String>{}),
      );
      expect(tester.takeException(), isNull);
      refused.controller.dispose();
    }
  });
}
