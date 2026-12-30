import 'dart:math';

import 'package:agent_orchestration/shared/theme/app_palettes.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';
import 'markdown_view_inputs.dart';

const double _tolerance = 0.5;

void main() {
  testWidgets('test_inline_code_property_stands_in_a_rounded_box', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(270401);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final String code = '${randomPlainWord(random)}c';

      await pumpMarkdown(tester, random, 'x `$code` y');

      final Finder words = find.text(code);
      final Finder box = find
          .ancestor(of: words, matching: find.byType(DecoratedBox))
          .first;
      final DecoratedBox shown = tester.widget(box);
      expect(
        shown.decoration,
        BoxDecoration(
          color: lightAppColors.raised,
          borderRadius: BorderRadius.circular(AppRadii.control),
        ),
      );
      final Rect wordsArea = tester.getRect(words);
      final Rect boxArea = tester.getRect(box);
      expect(
        wordsArea.left - boxArea.left,
        closeTo(AppSpacing.space1, _tolerance),
      );
      expect(
        boxArea.right - wordsArea.right,
        closeTo(AppSpacing.space1, _tolerance),
      );
    }
  });

  testWidgets('test_inline_code_property_a_line_stays_as_high_as_others', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(270402);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final String word = randomPlainWord(random).substring(0, 1);

      await pumpMarkdown(tester, random, '`$word` y\n\nx z');

      final Size codeLine = tester.getSize(findMarkdownTexts().first);
      final Size plainLine = tester.getSize(findShownMarkdownText('x z'));
      expect(codeLine.height, plainLine.height);
    }
  });
}
