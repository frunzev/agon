import 'dart:math';

import 'package:agent_orchestration/features/tasks/run_task/file_change_text.dart';
import 'package:agent_orchestration/features/tasks/run_task/file_change_view.dart';
import 'package:agent_orchestration/features/tasks/run_task/shown_file_change.dart';
import 'package:agent_orchestration/shared/data/models/diff_line.dart';
import 'package:agent_orchestration/shared/data/models/tool_activity.dart';
import 'package:agent_orchestration/shared/data/rules/document_line_diff.dart';
import 'package:agent_orchestration/shared/theme/app_colors.dart';
import 'package:agent_orchestration/shared/theme/app_palettes.dart';
import 'package:agent_orchestration/shared/widgets/code_snippet.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../shared/chat/support/long_tool_texts.dart';
import '../../../support/random_inputs.dart';
import 'support/tool_view_scenes.dart';

Finder _findLineReading(String lineText) {
  return find.byWidgetPredicate(
    (Widget widget) =>
        widget is RichText && widget.text.toPlainText() == lineText,
  );
}

FileChangeView _viewChange(FileChange change) {
  return FileChangeView(
    change: ShownFileChange.fromEdit(change),
    shownPath: change.path,
    onFileOpened: null,
  );
}

Color? _findRowTint(WidgetTester tester, String lineText) {
  final Finder tint = find.ancestor(
    of: _findLineReading(lineText),
    matching: find.byType(ColoredBox),
  );
  return tester.widget<ColoredBox>(tint.first).color;
}

void main() {
  testWidgets(
    'test_file_change_view_build_property_shows_every_changed_line',
    (WidgetTester tester) async {
      final Random random = seededRandom(81004);

      for (int i = 0; i < widgetPropertyIterations; i += 1) {
        final FileChange change = FileChange(
          path: randomLongPath(random),
          oldText: randomTallText(random),
          newText: randomTallText(random),
        );

        final double width = await pumpAtRandomWidth(
          tester,
          random,
          _viewChange(change),
        );

        final String shown = readShownText(tester);
        expect(shown, contains(change.path));
        for (final DiffLine line in compareDocumentLines(
          change.oldText,
          change.newText,
        )) {
          if (line.change != DiffLineChange.unchanged) {
            expect(shown, contains(line.text));
          }
        }
        expect(
          tester.getSize(find.byType(FileChangeView)).width,
          lessThanOrEqualTo(width),
        );
        expect(tester.takeException(), isNull);
      }
    },
  );

  testWidgets('test_file_change_view_build_property_tints_follow_the_change', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(81005);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final String kept = 'kept ${randomTextWithoutSpaces(random)}';
      final String removed = 'gone ${randomLongCommand(random)}';
      final String added = 'new ${randomLongPath(random)}';
      final FileChange change = FileChange(
        path: 'lib/${randomTextWithoutSpaces(random)}.dart',
        oldText: '$kept\n$removed',
        newText: '$kept\n$added',
      );

      await pumpAtRandomWidth(tester, random, _viewChange(change));

      expect(_findRowTint(tester, kept), AppColors.transparent);
      expect(_findRowTint(tester, removed), lightAppColors.dangerTint);
      expect(_findRowTint(tester, added), lightAppColors.addedTint);
    }
  });

  testWidgets('test_file_change_view_build_property_new_file_is_all_added', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(81006);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final List<String> lines = <String>[
        for (int index = 0; index <= random.nextInt(6); index += 1)
          'line $index ${randomLongToolText(random)}',
      ];
      final FileChange change = FileChange(
        path: randomLongPath(random),
        oldText: '',
        newText: lines.join('\n'),
      );

      await pumpAtRandomWidth(tester, random, _viewChange(change));

      for (final String line in lines) {
        expect(_findRowTint(tester, line), lightAppColors.addedTint);
      }
    }
  });

  testWidgets(
    'test_file_change_view_build_property_no_lines_is_one_sentence',
    (WidgetTester tester) async {
      final Random random = seededRandom(81007);

      for (int i = 0; i < widgetPropertyIterations; i += 1) {
        final ShownFileChange change = ShownFileChange.fromDiff(
          FileDiff(
            path: randomLongPath(random),
            kind: pickOne(random, FileDiffKind.values),
            patch: '',
          ),
        );

        await pumpAtRandomWidth(
          tester,
          random,
          FileChangeView(
            change: change,
            shownPath: change.path,
            onFileOpened: null,
          ),
        );

        final String description = describeFileChange(
          change: change,
          shownPath: change.path,
        );
        expect(find.text(description), findsOneWidget);
        expect(find.byType(CodeSnippet), findsNothing);
        expect(tester.takeException(), isNull);
      }
    },
  );
}
