import 'dart:math';

import 'package:agent_orchestration/shared/theme/app_colors.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:agent_orchestration/shared/widgets/change_counts.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';
import '../../support/widget_harness.dart';

const int _largestCount = 5000;

int _randomCount(Random random) {
  return random.nextBool() ? 0 : 1 + random.nextInt(_largestCount);
}

void _expectCount(WidgetTester tester, String text, Color color) {
  final Text shown = tester.widget<Text>(find.text(text));
  expect(shown.style?.color, color);
}

void main() {
  testWidgets('test_change_counts_property_shows_only_counts_above_zero', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(88371);

    for (int i = 0; i < widgetPropertyIterations * 2; i += 1) {
      final int addedCount = _randomCount(random);
      final int removedCount = _randomCount(random);
      await pumpScrollableAtWidth(
        tester,
        width: randomWidth(random, least: narrowestWidth, most: widestWidth),
        child: ChangeCounts(
          addedCount: addedCount,
          removedCount: removedCount,
        ),
      );
      final Finder counts = find.byType(ChangeCounts);
      final AppColors colors = tester.element(counts).colors;

      expect(
        find.descendant(of: counts, matching: find.byType(Text)),
        findsNWidgets(addedCount.sign + removedCount.sign),
      );
      if (addedCount > 0) {
        _expectCount(tester, '+$addedCount', colors.added);
      }
      if (removedCount > 0) {
        _expectCount(tester, '−$removedCount', colors.danger);
      }
    }
  });
}
