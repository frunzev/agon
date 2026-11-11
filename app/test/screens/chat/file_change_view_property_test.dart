import 'dart:math';

import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/models/tool_activity.dart';
import 'package:agent_orchestration/screens/chat/file_change_view.dart';
import 'package:agent_orchestration/theme/app_colors.dart';

import '../../support/random_inputs.dart';
import 'support/long_tool_texts.dart';
import 'support/tool_view_scenes.dart';

Finder _findLineReading(String lineText) {
  return find.byWidgetPredicate(
    (Widget widget) =>
        widget is RichText && widget.text.toPlainText() == lineText,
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
  testWidgets('test_file_change_view_build_property_marks_every_line', (
    WidgetTester tester,
  ) async {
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
        FileChangeView(change: change),
      );

      final String shown = readShownText(tester);
      expect(shown, contains(change.path));
      for (final String line in change.oldText.split('\n')) {
        expect(shown, contains(line));
      }
      for (final String line in change.newText.split('\n')) {
        expect(shown, contains(line));
      }
      expectNothingIsCutOff(tester);
      expectEveryTextInside(tester, width);
    }
  });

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

      await pumpAtRandomWidth(tester, random, FileChangeView(change: change));

      expect(_findRowTint(tester, kept), AppColors.transparent);
      expect(_findRowTint(tester, removed), AppColors.dangerTint);
      expect(_findRowTint(tester, added), AppColors.actionTint);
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

      await pumpAtRandomWidth(tester, random, FileChangeView(change: change));

      for (final String line in lines) {
        expect(_findRowTint(tester, line), AppColors.actionTint);
      }
    }
  });
}
