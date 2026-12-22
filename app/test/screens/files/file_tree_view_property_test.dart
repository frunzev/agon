import 'dart:math';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/screens/files/file_tree_controller.dart';
import 'package:agent_orchestration/screens/files/file_tree_view.dart';
import 'package:agent_orchestration/theme/app_colors.dart';

import '../../support/random_inputs.dart';
import '../../support/widget_harness.dart';
import 'file_property_inputs.dart';
import 'file_tree_view_inputs.dart';
import 'support/browsed_file_trees.dart';

void main() {
  testWidgets('test_file_tree_view_build_property_follows_the_controller', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(100481);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final PumpedFileTree pumped = await pumpRandomFileTree(tester, random);
      final List<String> folders = listVisibleFolderPaths(
        pumped.tree,
        <String>{},
      );
      if (folders.isEmpty) {
        pumped.controller.dispose();
        continue;
      }
      final String folder = pickOne(random, folders);

      await pumped.controller.toggleFolder(folder);
      await tester.pump();

      expect(
        readShownTreePaths(tester),
        listVisiblePathsByModel(pumped.tree, <String>{folder}),
      );
      pumped.controller.dispose();
    }
  });

  testWidgets('test_file_tree_view_build_property_rows_fit_every_width', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(100482);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final BrowsedFileTree browsed = await pumpRandomlyBrowsedFileTree(
        tester,
        random,
      );

      expect(tester.takeException(), isNull);
      final double width = tester.view.physicalSize.width;
      for (final Element row in find.byType(FileTreeRow).evaluate()) {
        final Rect area = tester.getRect(find.byWidget(row.widget));
        expect(area.left, greaterThanOrEqualTo(0));
        expect(area.right, lessThanOrEqualTo(width + 0.5));
      }
      browsed.controller.dispose();
    }
  });

  testWidgets('test_file_tree_view_build_property_unloaded_root_shows_no_'
      'rows', (WidgetTester tester) async {
    final Random random = seededRandom(100483);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final FolderTree tree = randomFolderTree(random);
      final FileTreeController controller = FileTreeController(
        fileRepository: ScriptedFolderRepository(folders: tree),
        location: sampleBranchLocation,
      );
      await pumpScrollableAtWidth(
        tester,
        width: randomWidth(random, least: narrowestWidth, most: widestWidth),
        child: FileTreeView(
          controller: controller,
          currentPath: null,
          onOpenFile: ignoreOpenedFile,
        ),
      );
      final int rowsBefore = find.byType(FileTreeRow).evaluate().length;

      await controller.revealFolders(const <String>[treeRootFolder]);
      await tester.pump();

      expect(rowsBefore, 0);
      expect(tester.takeException(), isNull);
      expect(
        readShownTreePaths(tester),
        listVisiblePathsByModel(tree, <String>{}),
      );
      controller.dispose();
    }
  });

  testWidgets('test_build_tree_property_one_row_per_visible_line', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(100484);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final BrowsedFileTree browsed = await pumpRandomlyBrowsedFileTree(
        tester,
        random,
      );

      final List<String> shown = readShownTreePaths(tester);

      final List<String> visible = listVisiblePathsByModel(
        browsed.tree,
        browsed.openFolders,
      );
      expect(shown.length, visible.length);
      expect(shown.toSet(), hasLength(shown.length));
      browsed.controller.dispose();
    }
  });

  testWidgets('test_build_tree_property_a_problem_sits_above_the_rows', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(100485);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final RefusedFolderTree? refused =
          await pumpTreeAfterTappingRefusedFolder(tester, random);
      if (refused == null) {
        continue;
      }
      final Finder problemText = find.text(
        describeListingRefusal(refused.folder),
      );
      await tester.ensureVisible(problemText);
      await tester.pump();

      final Rect problem = tester.getRect(problemText);
      final Rect firstRow = tester.getRect(find.byType(FileTreeRow).first);
      expect(problem.bottom, lessThanOrEqualTo(firstRow.top));
      refused.controller.dispose();
    }
  });

  testWidgets('test_build_tree_property_tree_starts_with_a_top_line', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(100486);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final PumpedFileTree pumped = await pumpRandomFileTree(tester, random);

      final Container outer = tester.widget(
        find
            .descendant(
              of: find.byType(FileTreeView),
              matching: find.byType(Container),
            )
            .first,
      );
      final BoxDecoration decoration = outer.decoration! as BoxDecoration;
      final Border border = decoration.border! as Border;
      expect(border.top.color, AppColors.line);
      expect(border.top.width, greaterThan(0));
      expect(border.bottom, BorderSide.none);
      pumped.controller.dispose();
    }
  });
}
