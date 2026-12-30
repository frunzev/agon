import 'dart:math';

import 'package:agent_orchestration/features/tasks/run_task/changed_files_panel.dart';
import 'package:agent_orchestration/features/tasks/run_task/file_change_view.dart';
import 'package:agent_orchestration/shared/data/models/tool_activity.dart';
import 'package:agent_orchestration/shared/presentation/count_text.dart';
import 'package:agent_orchestration/shared/widgets/clickable.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../shared/data/rules/support/random_file_patches.dart';
import '../../../support/fresh_app_pumps.dart';
import '../../../support/random_inputs.dart';

const int _largestFileCount = 4;
const int _largestChangeCount = 3;
const String _repositoryFolder = 'api';

List<FileDiff> _randomDiffsOf(Random random, String path) {
  final int count = 1 + random.nextInt(_largestChangeCount);
  return <FileDiff>[
    for (int i = 0; i < count; i += 1) randomFileDiff(random, path: path),
  ];
}

List<String> _randomPaths(Random random) {
  final int count = random.nextInt(_largestFileCount);
  return <String>[
    for (int index = 0; index < count; index += 1) 'lib/file_$index.dart',
  ];
}

Future<void> _tapFile(WidgetTester tester, String path) async {
  final Finder row = find.widgetWithText(Clickable, path).first;
  await tester.ensureVisible(row);
  await tester.pump();
  await tester.tap(row);
  await tester.pump();
}

void main() {
  testWidgets('test_changed_files_panel_property_unfolds_each_file', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(88431);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final List<String> paths = _randomPaths(random);
      final Map<String, List<FileDiff>> diffsByPath = <String, List<FileDiff>>{
        for (final String path in paths)
          path: _randomDiffsOf(random, '$_repositoryFolder/$path'),
      };
      final List<String> openedPaths = <String>[];
      int closeCount = 0;
      await pumpInFreshAppAtRandomWidth(
        tester,
        random: random,
        child: ChangedFilesPanel(
          run: buildRunWithDiffs(random, <FileDiff>[
            for (final List<FileDiff> diffs in diffsByPath.values) ...diffs,
          ]),
          onFileOpened: openedPaths.add,
          onClosed: () => closeCount += 1,
        ),
      );
      expect(
        find.text(
          describeCount(
            paths.length,
            singular: 'changed file',
            plural: 'changed files',
          ),
        ),
        findsOneWidget,
      );
      expect(find.byType(FileChangeView), findsNothing);

      for (final String path in paths) {
        await _tapFile(tester, path);
        final List<FileDiff> diffs = diffsByPath[path]!;
        final List<FileChangeView> views = tester
            .widgetList<FileChangeView>(find.byType(FileChangeView))
            .toList();
        expect(views, hasLength(diffs.length));
        for (int index = 0; index < views.length; index += 1) {
          final bool isDeleted = diffs[index].kind == FileDiffKind.deleted;
          final VoidCallback? openFile = views[index].onFileOpened;
          expect(openFile == null, isDeleted);
          openedPaths.clear();
          openFile?.call();
          expect(openedPaths, <String>[
            if (!isDeleted) '$_repositoryFolder/$path',
          ]);
        }

        await _tapFile(tester, path);
        expect(find.byType(FileChangeView), findsNothing);
      }

      await tester.tap(find.byTooltip(closeChangesLabel));
      expect(closeCount, 1);
      expect(tester.takeException(), isNull);
    }
  });
}
