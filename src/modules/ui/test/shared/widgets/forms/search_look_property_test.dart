import 'dart:math';

import 'package:agent_orchestration/features/projects/review_requirements/search_field.dart';
import 'package:agent_orchestration/features/tasks/start_task/agon_task_search_bar.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:agent_orchestration/shared/widgets/app_icon_button.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../../support/random_width_pages.dart';
import '../../../support/widget_harness.dart';

const double _wordsInset = 37;
const double _tolerance = 1;
const String _words = 'release';

void main() {
  testWidgets('test_search_field_property_the_words_start_as_on_the_page', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(270361);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final double width = await pumpAtRandomWidth(
        tester,
        random,
        child: SearchField(
          initialText: '',
          hintText: _words,
          onChanged: (String _) {},
        ),
      );

      final double inset =
          tester.getRect(find.text(_words)).left -
          tester.getRect(find.byType(SearchField)).left;
      expect(inset, closeTo(_wordsInset, _tolerance), reason: 'width $width');
    }
  });

  testWidgets('test_agon_task_search_bar_property_looks_like_a_search_field', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(270362);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final double width = await pumpAtRandomWidth(
        tester,
        random,
        child: AgonTaskSearchBar(words: _words, onClosed: () {}),
      );
      await tester.pump(const Duration(seconds: 5));

      final Finder box = find.byWidgetPredicate(
        (Widget widget) =>
            widget is Container &&
            widget.decoration is BoxDecoration &&
            (widget.decoration! as BoxDecoration).border != null,
      );
      final Rect field = tester.getRect(box.first);
      final Rect words = tester.getRect(find.textContaining(_words).first);
      final BoxDecoration decoration =
          tester.widget<Container>(box.first).decoration! as BoxDecoration;
      final double fieldHeight =
          AppSizes.controlHeightFor(densityMeantByWidth(width)) +
          AppSpacing.space1;
      final String reason = 'width $width';
      expect(field.height, fieldHeight, reason: reason);
      expect(
        tester.getSize(find.byType(AppIconButton)).height,
        fieldHeight,
        reason: reason,
      );
      expect(
        words.left - field.left,
        closeTo(_wordsInset, _tolerance),
        reason: reason,
      );
      expect(decoration.color, tester.element(box.first).colors.fieldFill);
    }
  });
}
